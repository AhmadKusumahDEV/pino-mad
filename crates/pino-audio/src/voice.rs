//! Voice playback dan lifecycle.
//!
//! Voice tidak pernah mengalokasikan memori saat render. Pool berukuran tetap
//! dimiliki `Engine`; voice hanya membaca data dari `SampleBank`.

use pino_core::NoteId;

use crate::sample::{SampleBank, Zone};

/// Jumlah voice maksimum (FR-AUD-003).
pub const MAX_VOICES: usize = 32;

/// Durasi fade saat voice diambil alih, dalam milidetik (docs/03 §8.8).
pub const STEAL_FADE_MS: f32 = 5.0;

/// Durasi release sementara sampai envelope P1-004 menggantikannya, dalam milidetik.
pub const RELEASE_MS: f32 = 180.0;

/// Fase hidup sebuah voice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoiceState {
    /// Voice bebas dan siap dipakai.
    Idle,
    /// Voice memutar sample pada gain tetap.
    Playing,
    /// Voice memudar menuju nol setelah note-off.
    Releasing,
    /// Voice memudar 5 ms sebelum memulai nada baru.
    Stealing,
}

/// Permintaan nada yang menunggu fade-out selesai.
#[derive(Clone, Copy)]
struct PendingStart {
    note: NoteId,
    zone: Zone,
    gain: f32,
}

/// Satu voice pemutar sample.
pub struct Voice {
    state: VoiceState,
    note: Option<NoteId>,
    zone: Option<Zone>,
    pending: Option<PendingStart>,
    position: f64,
    step: f64,
    gain: f32,
    gain_delta: f32,
    age: u64,
}

impl Voice {
    /// Voice kosong.
    pub const fn new() -> Self {
        Self {
            state: VoiceState::Idle,
            note: None,
            zone: None,
            pending: None,
            position: 0.0,
            step: 1.0,
            gain: 0.0,
            gain_delta: 0.0,
            age: 0,
        }
    }

    /// Fase voice saat ini.
    pub const fn state(&self) -> VoiceState {
        self.state
    }

    /// Nada yang sedang diputar, termasuk nada baru saat masih fade-out.
    pub const fn note(&self) -> Option<NoteId> {
        self.note
    }

    /// Gain linear saat ini.
    pub const fn gain(&self) -> f32 {
        self.gain
    }

    /// Urutan alokasi; angka lebih kecil berarti lebih tua.
    pub const fn age(&self) -> u64 {
        self.age
    }

    /// `true` bila voice sedang dipakai.
    pub const fn is_active(&self) -> bool {
        !matches!(self.state, VoiceState::Idle)
    }

    /// Mengambil voice kosong untuk nada baru.
    pub(crate) fn start(&mut self, note: NoteId, zone: Zone, gain: f32, age: u64) {
        self.state = VoiceState::Playing;
        self.note = Some(note);
        self.zone = Some(zone);
        self.pending = None;
        self.position = 0.0;
        self.step = step_for(zone.semitones);
        self.gain = gain;
        self.gain_delta = 0.0;
        self.age = age;
    }

    /// Memindahkan voice aktif ke fase release (note-off).
    pub(crate) fn release(&mut self, sample_rate: u32) {
        if !matches!(self.state, VoiceState::Playing) {
            return;
        }
        let samples = duration_samples(sample_rate, RELEASE_MS);
        self.state = VoiceState::Releasing;
        self.gain_delta = -(self.gain / samples);
    }

    /// Mengambil alih voice: fade-out `STEAL_FADE_MS`, lalu mulai nada baru.
    pub(crate) fn steal(
        &mut self,
        note: NoteId,
        zone: Zone,
        gain: f32,
        sample_rate: u32,
        age: u64,
    ) {
        if !self.is_active() {
            self.start(note, zone, gain, age);
            return;
        }
        self.pending = Some(PendingStart { note, zone, gain });
        self.note = Some(note);
        self.age = age;
        self.state = VoiceState::Stealing;
        let samples = duration_samples(sample_rate, STEAL_FADE_MS);
        self.gain_delta = -(self.gain / samples);
    }

    /// Membatalkan nada baru bila note-off datang saat fade-out stealing.
    pub(crate) fn cancel_pending(&mut self, note: NoteId) {
        if matches!(self.state, VoiceState::Stealing) && self.note == Some(note) {
            self.pending = None;
        }
    }

    /// Mengembalikan voice ke pool.
    pub(crate) fn stop(&mut self) {
        *self = Self::new();
    }

    /// Mencampur voice ke buffer stereo interleaved. Tanpa alokasi.
    pub(crate) fn render(&mut self, bank: &SampleBank, output: &mut [f32]) {
        let (frames, _) = output.as_chunks_mut::<2>();
        for frame in frames {
            if matches!(self.state, VoiceState::Stealing) && self.gain <= 0.0 {
                self.begin_pending();
            }
            if !self.is_active() {
                return;
            }

            let Some(zone) = self.zone else {
                self.stop();
                return;
            };
            let Some(sample) = bank.sample(zone.sample) else {
                self.stop();
                return;
            };

            let index = self.position as usize;
            if index + 1 >= sample.frames() {
                self.stop();
                return;
            }

            let data = sample.data();
            let frac = (self.position - index as f64) as f32;
            let left = data[2 * index] + (data[2 * index + 2] - data[2 * index]) * frac;
            let right = data[2 * index + 1] + (data[2 * index + 3] - data[2 * index + 1]) * frac;
            frame[0] += left * self.gain;
            frame[1] += right * self.gain;

            self.position += self.step;
            if matches!(self.state, VoiceState::Releasing | VoiceState::Stealing) {
                self.gain = (self.gain + self.gain_delta).max(0.0);
                if self.gain <= 0.0 && matches!(self.state, VoiceState::Releasing) {
                    self.stop();
                    return;
                }
            }
        }
    }

    fn begin_pending(&mut self) {
        match self.pending.take() {
            Some(start) => self.start(start.note, start.zone, start.gain, self.age),
            None => self.stop(),
        }
    }
}

impl Default for Voice {
    fn default() -> Self {
        Self::new()
    }
}

fn step_for(semitones: i8) -> f64 {
    2f64.powf(f64::from(semitones) / 12.0)
}

fn duration_samples(sample_rate: u32, milliseconds: f32) -> f32 {
    let samples = f64::from(sample_rate) * f64::from(milliseconds) / 1000.0;
    samples.max(1.0) as f32
}
