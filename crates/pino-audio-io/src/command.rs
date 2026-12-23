//! Perintah audio kecil (`Copy`) dan antrean rtrb SPSC kapasitas tetap.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use rtrb::{Consumer, Producer, RingBuffer};

/// Kapasitas antrean perintah default.
pub const COMMAND_QUEUE_CAPACITY: usize = 256;
/// Slot yang dipesan untuk perintah kritis (note-off, all-notes-off) agar tidak dibuang
/// oleh perintah biasa.
pub const CRITICAL_RESERVE: usize = 32;

/// Perintah kecil dari UI/main thread ke audio callback.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AudioCommand {
    NoteOn { note: u8, velocity: u8 },
    NoteOff { note: u8 },
    SetMasterGainDb(f32),
    SetReverbMix(f32),
    AllNotesOff,
}

impl AudioCommand {
    /// `true` untuk perintah yang diprioritaskan saat antrean penuh.
    pub fn is_critical(self) -> bool {
        matches!(self, Self::NoteOff { .. } | Self::AllNotesOff)
    }
}

/// Sisi produser antrean perintah (dipakai UI/main thread).
pub struct CommandSender {
    producer: Producer<AudioCommand>,
    reserve: usize,
    dropped: Arc<AtomicU32>,
}

/// Sisi konsumer antrean perintah (dipakai callback audio).
pub struct CommandReceiver {
    consumer: Consumer<AudioCommand>,
}

impl CommandSender {
    /// Mengirim perintah. Jika antrean penuh, perintah biasa dibuang lebih dulu (menyisakan
    /// `reserve` slot untuk NoteOff/AllNotesOff); perintah kritis hanya dibuang bila antrean
    /// benar-benar penuh. Setiap pembuangan dicatat ke counter atomik.
    pub fn send(&mut self, command: AudioCommand) {
        let reserve = if command.is_critical() {
            0
        } else {
            self.reserve
        };
        if self.producer.slots() <= reserve {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            return;
        }
        if self.producer.push(command).is_err() {
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Jumlah perintah yang dibuang karena antrean penuh.
    pub fn dropped(&self) -> u32 {
        self.dropped.load(Ordering::Relaxed)
    }
}

impl CommandReceiver {
    /// Menguras antrean paling banyak `max` perintah, memanggil `apply` untuk tiap perintah.
    pub fn drain<F: FnMut(AudioCommand)>(&mut self, max: usize, mut apply: F) -> usize {
        let mut count = 0;
        while count < max {
            match self.consumer.pop() {
                Ok(command) => {
                    apply(command);
                    count += 1;
                }
                Err(_) => break,
            }
        }
        count
    }
}

/// Membuat pasangan sender/receiver dengan kapasitas default dan counter drop baru.
pub fn command_queue() -> (CommandSender, CommandReceiver) {
    command_queue_with(
        COMMAND_QUEUE_CAPACITY,
        CRITICAL_RESERVE,
        Arc::new(AtomicU32::new(0)),
    )
}

/// Membuat pasangan sender/receiver dengan kapasitas, reserve, dan counter yang ditentukan.
pub fn command_queue_with(
    capacity: usize,
    reserve: usize,
    dropped: Arc<AtomicU32>,
) -> (CommandSender, CommandReceiver) {
    let (producer, consumer) = RingBuffer::<AudioCommand>::new(capacity.max(1));
    (
        CommandSender {
            producer,
            reserve,
            dropped,
        },
        CommandReceiver { consumer },
    )
}
