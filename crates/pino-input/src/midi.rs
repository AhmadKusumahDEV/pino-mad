//! Parser pesan MIDI mentah menjadi event internal yang aman.
//!
//! Parser bekerja pada satu buffer dari callback MIDI, tanpa alokasi, tanpa
//! logging, dan tidak pernah panic untuk input apa pun. Pesan yang tidak
//! didukung dilewati dengan panjang yang benar sehingga pesan sesudahnya tetap
//! terbaca, termasuk ketika byte realtime muncul di antara atau di tengah
//! pesan. Running status berlaku di dalam satu buffer dan direset di awal
//! setiap buffer.

use std::sync::atomic::{AtomicU64, Ordering};

use pino_core::NoteId;

/// Counter diagnostik parser MIDI yang aman dibaca lintas thread tanpa lock.
///
/// Counter tidak pernah overflow-panic: penambahan dijepit di `u64::MAX`.
#[derive(Debug, Default)]
pub struct MidiDiagnostics {
    ignored: AtomicU64,
    corrupt: AtomicU64,
}

impl MidiDiagnostics {
    /// Counter kosong.
    pub const fn new() -> Self {
        Self {
            ignored: AtomicU64::new(0),
            corrupt: AtomicU64::new(0),
        }
    }

    /// Jumlah pesan valid yang tidak didukung dan dilewati: pesan channel
    /// selain note on/off dan CC64/CC123, system common, system realtime
    /// (tiap byte), dan SysEx utuh.
    pub fn ignored(&self) -> u64 {
        self.ignored.load(Ordering::Relaxed)
    }

    /// Jumlah byte atau pesan rusak: pesan terpotong, data tanpa status,
    /// status baru di tengah data, dan SysEx yang terpotong atau terputus.
    pub fn corrupt(&self) -> u64 {
        self.corrupt.load(Ordering::Relaxed)
    }

    fn count_ignored(&self) {
        bump(&self.ignored);
    }

    fn count_corrupt(&self) {
        bump(&self.corrupt);
    }
}

fn bump(counter: &AtomicU64) {
    let _ = counter.try_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
        Some(value.saturating_add(1))
    });
}

/// Event MIDI internal dengan channel 0–15.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MidiEvent {
    /// Note On dengan velocity mentah 1–127.
    NoteOn {
        channel: u8,
        note: NoteId,
        velocity: u8,
    },
    /// Note Off, termasuk Note On dengan velocity 0.
    NoteOff { channel: u8, note: NoteId },
    /// Sustain pedal (CC64); aktif bila nilai 64–127.
    Sustain { channel: u8, active: bool },
    /// All Notes Off (CC123) untuk satu channel.
    AllNotesOff { channel: u8 },
}

/// Iterator event hasil parsing satu buffer MIDI.
///
/// Tidak mengalokasikan memori: state hanya berupa indeks ke slice, running
/// status, dan referensi counter diagnostik.
pub struct MidiParser<'a> {
    bytes: &'a [u8],
    index: usize,
    running_status: Option<u8>,
    diagnostics: &'a MidiDiagnostics,
}

impl<'a> MidiParser<'a> {
    /// Membuat parser untuk satu buffer; running status selalu dimulai kosong.
    pub fn new(bytes: &'a [u8], diagnostics: &'a MidiDiagnostics) -> Self {
        Self {
            bytes,
            index: 0,
            running_status: None,
            diagnostics,
        }
    }

    fn channel_message(&mut self, status: u8) -> Option<MidiEvent> {
        let kind = status & 0xF0;
        let channel = status & 0x0F;
        let data_len = match kind {
            0xC0 | 0xD0 => 1,
            _ => 2,
        };
        let mut data = [0u8; 2];
        if !self.read_data(data_len, &mut data) {
            return None;
        }
        match kind {
            0x80 => self.note_off(channel, data[0]),
            0x90 if data[1] == 0 => self.note_off(channel, data[0]),
            0x90 => match NoteId::new(data[0]) {
                Some(note) => Some(MidiEvent::NoteOn {
                    channel,
                    note,
                    velocity: data[1],
                }),
                None => {
                    self.diagnostics.count_corrupt();
                    None
                }
            },
            0xB0 => match data[0] {
                64 => Some(MidiEvent::Sustain {
                    channel,
                    active: data[1] >= 64,
                }),
                123 => Some(MidiEvent::AllNotesOff { channel }),
                _ => {
                    self.diagnostics.count_ignored();
                    None
                }
            },
            _ => {
                self.diagnostics.count_ignored();
                None
            }
        }
    }

    fn note_off(&self, channel: u8, raw_note: u8) -> Option<MidiEvent> {
        match NoteId::new(raw_note) {
            Some(note) => Some(MidiEvent::NoteOff { channel, note }),
            None => {
                self.diagnostics.count_corrupt();
                None
            }
        }
    }

    /// Membaca `data_len` byte data (1 atau 2), melewati byte realtime yang
    /// boleh menyela. Mengembalikan `false` bila buffer habis atau status baru
    /// muncul sebelum data lengkap; posisi indeks sudah disesuaikan untuk
    /// sinkron ulang dan counter korup sudah dinaikkan.
    fn read_data(&mut self, data_len: usize, out: &mut [u8; 2]) -> bool {
        let mut filled = 0;
        while filled < data_len {
            let Some(&byte) = self.bytes.get(self.index) else {
                self.diagnostics.count_corrupt();
                return false;
            };
            if byte >= 0xF8 {
                self.diagnostics.count_ignored();
                self.index += 1;
                continue;
            }
            if byte >= 0x80 {
                self.diagnostics.count_corrupt();
                return false;
            }
            out[filled] = byte;
            filled += 1;
            self.index += 1;
        }
        true
    }

    fn skip_system_common(&mut self, status: u8) {
        let data_len = match status {
            0xF1 | 0xF3 => 1,
            0xF2 => 2,
            _ => 0,
        };
        if data_len == 0 {
            self.diagnostics.count_ignored();
            return;
        }
        let mut data = [0u8; 2];
        if self.read_data(data_len, &mut data) {
            self.diagnostics.count_ignored();
        }
    }

    fn skip_sysex(&mut self) {
        while let Some(&byte) = self.bytes.get(self.index) {
            match byte {
                0xF7 => {
                    self.index += 1;
                    self.diagnostics.count_ignored();
                    return;
                }
                0xF8..=0xFF => {
                    self.index += 1;
                    self.diagnostics.count_ignored();
                }
                0x80..=0xF6 => {
                    self.diagnostics.count_corrupt();
                    return;
                }
                _ => self.index += 1,
            }
        }
        self.diagnostics.count_corrupt();
    }
}

impl Iterator for MidiParser<'_> {
    type Item = MidiEvent;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let byte = *self.bytes.get(self.index)?;
            if byte < 0x80 {
                match self.running_status {
                    Some(status) => {
                        if let Some(event) = self.channel_message(status) {
                            return Some(event);
                        }
                    }
                    None => {
                        self.index += 1;
                        self.diagnostics.count_corrupt();
                    }
                }
                continue;
            }
            match byte {
                0xF8..=0xFF => {
                    self.index += 1;
                    self.diagnostics.count_ignored();
                }
                0xF0 => {
                    self.index += 1;
                    self.running_status = None;
                    self.skip_sysex();
                }
                0xF1..=0xF7 => {
                    self.index += 1;
                    self.running_status = None;
                    self.skip_system_common(byte);
                }
                _ => {
                    self.index += 1;
                    self.running_status = Some(byte);
                    if let Some(event) = self.channel_message(byte) {
                        return Some(event);
                    }
                }
            }
        }
    }
}
