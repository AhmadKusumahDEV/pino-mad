//! Mixer stereo: gain staging, master gain, dan soft limiter.
//!
//! Bus dry adalah buffer output pemanggil yang diisi `Engine` dari voice; mixer bekerja
//! in-place tanpa alokasi. Urutan: bus dry -> reverb -> master gain -> soft limiter.

use crate::gain::SmoothedGain;
use crate::reverb::Reverb;

/// Headroom maksimum voice menurut docs/06 §8 (-6 dB).
pub const VOICE_HEADROOM_DB: f32 = -6.0;
/// Nilai linear headroom voice (-6 dB), 10^(-6/20).
pub const VOICE_HEADROOM: f32 = 0.501_187_2;
/// Drive soft limiter `tanh(x * drive) / tanh(drive)`.
pub const LIMITER_DRIVE: f32 = 0.5;
/// Normalisasi tanh(0.5) agar x = 1 memetakan ke 1.
pub const LIMITER_NORM: f32 = 0.462_117_16;

/// Soft limiter yang menjamin output di [-1, 1].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoftLimiter {
    drive: f32,
    norm: f32,
}

impl SoftLimiter {
    /// Membuat limiter dengan drive tertentu (dinormalisasi ke tanh(drive)).
    pub fn new(drive: f32) -> Self {
        let drive = if drive.is_finite() && drive > 0.0 {
            drive
        } else {
            LIMITER_DRIVE
        };
        let norm = (drive as f64).tanh() as f32;
        let norm = if norm.is_finite() && norm > 0.0 {
            norm
        } else {
            LIMITER_NORM
        };
        Self { drive, norm }
    }

    /// Memproses satu sample. Input tidak finite dijadikan 0; output dijepit ke [-1, 1].
    pub fn process(&self, x: f32) -> f32 {
        if !x.is_finite() {
            return 0.0;
        }
        ((x * self.drive).tanh() / self.norm).clamp(-1.0, 1.0)
    }
}

impl Default for SoftLimiter {
    fn default() -> Self {
        Self::new(LIMITER_DRIVE)
    }
}

/// Mixer stereo: reverb, master gain satu-pole, dan soft limiter, in-place.
pub struct Mixer {
    master: SmoothedGain,
    limiter: SoftLimiter,
    reverb: Reverb,
    sample_rate: u32,
}

impl Mixer {
    /// Membuat mixer dengan reverb wet default 0,18 dan master gain default -6 dB.
    pub fn new(sample_rate: u32) -> Self {
        let sample_rate = sample_rate.max(1);
        Self {
            master: SmoothedGain::new(sample_rate),
            limiter: SoftLimiter::new(LIMITER_DRIVE),
            reverb: Reverb::new(sample_rate),
            sample_rate,
        }
    }

    /// Sample rate mixer.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Mengeset master gain dalam dB (-60..0; -60 = mute).
    pub fn set_master_gain_db(&mut self, db: f32) {
        self.master.set_db(db);
    }

    /// Master gain target dalam dB.
    pub fn master_gain_db(&self) -> f32 {
        self.master.db()
    }

    /// Mengeset reverb wet 0..1 (0 = bypass).
    pub fn set_reverb_mix(&mut self, mix: f32) {
        self.reverb.set_wet(mix);
    }

    /// Reverb wet target 0..1.
    pub fn reverb_mix(&self) -> f32 {
        self.reverb.wet()
    }

    /// Reverb internal yang dipakai mixer.
    pub fn reverb(&self) -> &Reverb {
        &self.reverb
    }

    /// Gain linear master saat ini.
    pub fn current_master_gain(&self) -> f32 {
        self.master.current()
    }

    /// Mengembalikan mixer dan reverb ke default.
    pub fn reset(&mut self) {
        self.master.reset();
        self.reverb.reset();
    }

    /// Memproses bus dry stereo interleaved in-place: reverb, master, limiter.
    pub fn process(&mut self, buffer: &mut [f32]) {
        self.reverb.process(buffer);
        let (frames, _) = buffer.as_chunks_mut::<2>();
        for frame in frames {
            let gain = self.master.next_sample();
            let left = self.limiter.process(frame[0] * gain);
            let right = self.limiter.process(frame[1] * gain);
            frame[0] = left;
            frame[1] = right;
        }
    }
}
