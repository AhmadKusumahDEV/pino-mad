//! Gain master yang dihaluskan dengan filter satu-pole.
//!
//! Rentang resmi -60..0 dB; -60 dB atau lebih rendah berarti mute (target linear 0).

/// Batas bawah rentang master gain (dB); nilai ini berarti mute.
pub const MASTER_GAIN_MIN_DB: f32 = -60.0;
/// Batas atas rentang master gain (dB).
pub const MASTER_GAIN_MAX_DB: f32 = 0.0;
/// Master gain default (dB), docs/06 §8 dan FR-AUD-006.
pub const MASTER_GAIN_DEFAULT_DB: f32 = -6.0;
/// Konstanta waktu smoothing master gain (ms), FR-AUD-006 meminta 10–30 ms.
pub const MASTER_SMOOTH_TAU_MS: f32 = 20.0;

/// Ambang linear untuk men-snap nilai satu-pole ke target (termasuk mute tepat 0).
const SNAP_EPSILON: f32 = 1e-5;
/// Ambang untuk snap ke target non-nol; lebih besar dari presisi f32 di dekat 1.0.
const SNAP_TARGET_EPSILON: f32 = 1e-4;

/// Mengonversi dB ke gain linear. Nilai <= -60 dB atau tidak finite menjadi 0.0 (mute).
pub fn db_to_gain(db: f32) -> f32 {
    if !db.is_finite() {
        return 0.0;
    }
    let clamped = db.clamp(MASTER_GAIN_MIN_DB, MASTER_GAIN_MAX_DB);
    if clamped <= MASTER_GAIN_MIN_DB {
        0.0
    } else {
        10f32.powf(clamped / 20.0)
    }
}

/// Menjepit nilai dB ke rentang master resmi -60..0.
pub fn clamp_master_db(db: f32) -> f32 {
    if db.is_finite() {
        db.clamp(MASTER_GAIN_MIN_DB, MASTER_GAIN_MAX_DB)
    } else {
        MASTER_GAIN_MIN_DB
    }
}

/// Gain satu-pole yang bergerak menuju target secara halus.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmoothedGain {
    sample_rate: u32,
    current: f32,
    target: f32,
    target_db: f32,
    coeff: f32,
}

impl SmoothedGain {
    /// Membuat smoothed gain dengan target default -6 dB.
    pub fn new(sample_rate: u32) -> Self {
        let target_db = MASTER_GAIN_DEFAULT_DB;
        let target = db_to_gain(target_db);
        Self {
            sample_rate: sample_rate.max(1),
            current: target,
            target,
            target_db,
            coeff: coefficient(sample_rate.max(1)),
        }
    }

    /// Mengeset target gain dalam dB (dijepit ke -60..0; -60 = mute).
    pub fn set_db(&mut self, db: f32) {
        let clamped = clamp_master_db(db);
        self.target_db = clamped;
        self.target = db_to_gain(clamped);
    }

    /// Target gain dalam dB.
    pub fn db(&self) -> f32 {
        self.target_db
    }

    /// Target gain linear.
    pub fn target(&self) -> f32 {
        self.target
    }

    /// Gain linear saat ini.
    pub fn current(&self) -> f32 {
        self.current
    }

    /// Sample rate yang dipakai koefisien smoothing.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Mengembalikan ke kondisi default (-6 dB).
    pub fn reset(&mut self) {
        *self = Self::new(self.sample_rate);
    }

    /// Menghitung gain untuk satu sample dan memajukan filter.
    pub fn next_sample(&mut self) -> f32 {
        self.current += (self.target - self.current) * self.coeff;
        if self.target == 0.0 {
            if self.current <= SNAP_EPSILON {
                self.current = 0.0;
            }
        } else if (self.target - self.current).abs() <= SNAP_TARGET_EPSILON {
            self.current = self.target;
        }
        self.current
    }
}

fn coefficient(sample_rate: u32) -> f32 {
    let tau_seconds = f64::from(MASTER_SMOOTH_TAU_MS) / 1000.0;
    let rate = f64::from(sample_rate.max(1));
    (1.0 - (-1.0 / (tau_seconds * rate)).exp()) as f32
}
