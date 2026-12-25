//! Kurva velocity FR-AUD-007 sebagai fungsi murni.
//!
//! Input mouse/touch dan keyboard komputer memakai velocity tetap yang sama,
//! default 0,72 (92/127), lalu dipetakan melalui kurva yang dipilih. Hasilnya
//! selalu velocity MIDI 1–127 untuk `Engine::note_on`.

/// Velocity tetap default untuk mouse/touch dan keyboard komputer.
pub const DEFAULT_VELOCITY: f32 = 0.72;
/// Batas bawah velocity yang dapat diatur pengguna.
pub const MIN_VELOCITY: f32 = 0.1;
/// Batas atas velocity yang dapat diatur pengguna.
pub const MAX_VELOCITY: f32 = 1.0;
/// Velocity MIDI terendah yang dikirim ke engine.
pub const MIN_MIDI_VELOCITY: u8 = 1;
/// Velocity MIDI tertinggi yang dikirim ke engine.
pub const MAX_MIDI_VELOCITY: u8 = 127;

/// Tiga kurva velocity sesuai FR-AUD-007.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum VelocityCurve {
    /// Memampatkan velocity rendah ke atas.
    Soft,
    /// Pemetaan langsung.
    #[default]
    Linear,
    /// Menekan velocity rendah.
    Hard,
}

impl VelocityCurve {
    /// Memetakan velocity ternormalisasi 0–1 ke 0–1.
    ///
    /// Nilai di luar rentang dijepit; nilai non-finite diperlakukan sebagai 0.
    /// Soft memakai `sqrt(x)` dan Hard memakai `x²`, keduanya monoton dan
    /// memetakan 0 → 0 serta 1 → 1.
    pub fn apply(self, normalized: f32) -> f32 {
        let x = if normalized.is_finite() {
            normalized.clamp(0.0, 1.0)
        } else {
            0.0
        };
        match self {
            Self::Soft => x.sqrt(),
            Self::Linear => x,
            Self::Hard => x * x,
        }
    }

    /// Memetakan velocity ternormalisasi ke velocity MIDI 1–127.
    ///
    /// `1 + round(x × 126)` membuat 0 menjadi 1 dan 1 menjadi 127, sehingga
    /// velocity tidak pernah menjadi note-on senyap (FR-MIDI-004).
    pub fn to_midi(self, normalized: f32) -> u8 {
        let scaled = 1.0 + self.apply(normalized) * 126.0;
        scaled.round().clamp(1.0, 127.0) as u8
    }

    /// Memetakan velocity MIDI mentah 1–127 melalui kurva.
    ///
    /// Nilai di luar rentang dijepit ke 1–127. Linear adalah identitas untuk
    /// seluruh rentang; Soft dan Hard menerapkan kurva pada posisi
    /// ternormalisasi `(raw - 1) / 126` lalu menskalakan kembali ke 1–127.
    /// Semua kurva monoton dan mempertahankan 127 → 127.
    pub fn map_midi(self, velocity: u8) -> u8 {
        let velocity = velocity.clamp(MIN_MIDI_VELOCITY, MAX_MIDI_VELOCITY);
        if self == Self::Linear {
            return velocity;
        }
        let span = f32::from(MAX_MIDI_VELOCITY - MIN_MIDI_VELOCITY);
        let normalized = f32::from(velocity - MIN_MIDI_VELOCITY) / span;
        let scaled = f32::from(MIN_MIDI_VELOCITY) + self.apply(normalized) * span;
        scaled
            .round()
            .clamp(f32::from(MIN_MIDI_VELOCITY), f32::from(MAX_MIDI_VELOCITY)) as u8
    }
}

/// Kurva dan velocity tetap untuk sumber tanpa tekanan (pointer, keyboard komputer).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VelocityConfig {
    curve: VelocityCurve,
    velocity: f32,
}

impl VelocityConfig {
    /// Membuat konfigurasi; velocity dijepit ke [`MIN_VELOCITY`]–[`MAX_VELOCITY`].
    pub fn new(curve: VelocityCurve, velocity: f32) -> Self {
        Self {
            curve,
            velocity: clamp_velocity(velocity),
        }
    }

    /// Kurva yang sedang dipakai.
    pub fn curve(&self) -> VelocityCurve {
        self.curve
    }

    /// Mengganti kurva.
    pub fn set_curve(&mut self, curve: VelocityCurve) {
        self.curve = curve;
    }

    /// Velocity ternormalisasi 0,1–1,0.
    pub fn velocity(&self) -> f32 {
        self.velocity
    }

    /// Mengganti velocity tetap; nilai di luar rentang dijepit dan nilai
    /// non-finite kembali ke default 0,72.
    pub fn set_velocity(&mut self, velocity: f32) {
        self.velocity = clamp_velocity(velocity);
    }

    /// Velocity MIDI 1–127 siap dikirim ke engine.
    pub fn midi_velocity(&self) -> u8 {
        self.curve.to_midi(self.velocity)
    }
}

impl Default for VelocityConfig {
    fn default() -> Self {
        Self {
            curve: VelocityCurve::default(),
            velocity: DEFAULT_VELOCITY,
        }
    }
}

fn clamp_velocity(velocity: f32) -> f32 {
    if velocity.is_finite() {
        velocity.clamp(MIN_VELOCITY, MAX_VELOCITY)
    } else {
        DEFAULT_VELOCITY
    }
}
