//! Reverb algoritmik Freeverb sederhana untuk MVP.
//!
//! Delapan comb filter dan empat allpass per kanal; semua delay line dialokasikan di
//! konstruktor berdasarkan sample rate. Tidak ada alokasi di `process`. Jalur dry
//! langsung tanpa latency; wet default 0,18 (FR-AUD-005, docs/06 §12).

/// Batas bawah wet (0 = bypass).
pub const REVERB_WET_MIN: f32 = 0.0;
/// Batas atas wet (1 = 100%).
pub const REVERB_WET_MAX: f32 = 1.0;
/// Wet default (docs/06 §12).
pub const REVERB_DEFAULT_WET: f32 = 0.18;
/// Room size minimum (docs/03 §8.7).
pub const REVERB_ROOM_MIN: f32 = 0.3;
/// Room size maksimum (docs/03 §8.7).
pub const REVERB_ROOM_MAX: f32 = 0.9;
/// Room size default (docs/06 §12).
pub const REVERB_DEFAULT_ROOM: f32 = 0.55;
/// Damping minimum (docs/03 §8.7).
pub const REVERB_DAMPING_MIN: f32 = 0.2;
/// Damping maksimum (docs/03 §8.7).
pub const REVERB_DAMPING_MAX: f32 = 0.8;
/// Damping default (docs/06 §12).
pub const REVERB_DEFAULT_DAMPING: f32 = 0.35;
/// Konstanta waktu smoothing parameter (ms); FR-AUD-005 meminta minimal 20 ms.
pub const REVERB_SMOOTH_TAU_MS: f32 = 30.0;

/// Pengurangan komponen dry mengikuti docs/03 §8.7: dry = 1 - 0,35 * wet.
const DRY_WET_REDUCTION: f32 = 0.35;
/// Gain input Freeverb standar (0,015).
const INPUT_GAIN: f32 = 0.015;
/// Lebar stereo tetap 1,0 (dua kanal reverb independen).
const STEREO_SPREAD: f32 = 23.0;
const ALLPASS_FEEDBACK: f32 = 0.5;
const COMB_TUNING: [usize; 8] = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
const ALLPASS_TUNING: [usize; 4] = [556, 441, 341, 225];
const SNAP_EPSILON: f32 = 1e-6;

/// Konfigurasi reverb yang dapat diatur (sesuai parameter FR/docs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReverbConfig {
    /// Wet 0..1.
    pub wet: f32,
    /// Room size 0,3..0,9.
    pub room_size: f32,
    /// Damping 0,2..0,8.
    pub damping: f32,
}

impl Default for ReverbConfig {
    fn default() -> Self {
        Self {
            wet: REVERB_DEFAULT_WET,
            room_size: REVERB_DEFAULT_ROOM,
            damping: REVERB_DEFAULT_DAMPING,
        }
    }
}

#[derive(Debug)]
struct Comb {
    buffer: Vec<f32>,
    index: usize,
    store: f32,
}

impl Comb {
    fn new(length: usize) -> Self {
        Self {
            buffer: vec![0.0; length.max(1)],
            index: 0,
            store: 0.0,
        }
    }

    fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.index = 0;
        self.store = 0.0;
    }

    #[inline]
    fn process(&mut self, input: f32, feedback: f32, damp1: f32, damp2: f32) -> f32 {
        let output = self.buffer[self.index];
        self.store = output * damp2 + self.store * damp1;
        self.buffer[self.index] = input + self.store * feedback;
        self.index += 1;
        if self.index >= self.buffer.len() {
            self.index = 0;
        }
        output
    }
}

#[derive(Debug)]
struct AllPass {
    buffer: Vec<f32>,
    index: usize,
}

impl AllPass {
    fn new(length: usize) -> Self {
        Self {
            buffer: vec![0.0; length.max(1)],
            index: 0,
        }
    }

    fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.index = 0;
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let buffered = self.buffer[self.index];
        let output = -input + buffered;
        self.buffer[self.index] = input + buffered * ALLPASS_FEEDBACK;
        self.index += 1;
        if self.index >= self.buffer.len() {
            self.index = 0;
        }
        output
    }
}

fn clamp_param(value: f32, min: f32, max: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        fallback
    }
}

/// Freeverb stereo in-place dengan parameter yang dihaluskan satu-pole.
pub struct Reverb {
    sample_rate: u32,
    combs_left: [Comb; 8],
    combs_right: [Comb; 8],
    allpass_left: [AllPass; 4],
    allpass_right: [AllPass; 4],
    wet_current: f32,
    wet_target: f32,
    room_current: f32,
    room_target: f32,
    damping_current: f32,
    damping_target: f32,
    coeff: f32,
}

impl Reverb {
    /// Membuat reverb dengan konfigurasi default (wet 0,18; room 0,55; damping 0,35).
    pub fn new(sample_rate: u32) -> Self {
        Self::with_config(sample_rate, ReverbConfig::default())
    }

    /// Membuat reverb dan mengalokasikan semua delay line untuk sample rate ini.
    pub fn with_config(sample_rate: u32, config: ReverbConfig) -> Self {
        let sample_rate = sample_rate.max(1);
        let scale = f64::from(sample_rate) / 44100.0;
        let spread = ((STEREO_SPREAD as f64 * scale).round() as usize).max(1);
        let comb_len = |tuning: usize, extra: usize| -> usize {
            let base = (tuning as f64 * scale).round() as usize;
            (base + extra).max(1)
        };
        let wet = clamp_param(
            config.wet,
            REVERB_WET_MIN,
            REVERB_WET_MAX,
            REVERB_DEFAULT_WET,
        );
        let room = clamp_param(
            config.room_size,
            REVERB_ROOM_MIN,
            REVERB_ROOM_MAX,
            REVERB_DEFAULT_ROOM,
        );
        let damping = clamp_param(
            config.damping,
            REVERB_DAMPING_MIN,
            REVERB_DAMPING_MAX,
            REVERB_DEFAULT_DAMPING,
        );
        let coeff = one_pole_coeff(sample_rate);
        Self {
            sample_rate,
            combs_left: std::array::from_fn(|i| Comb::new(comb_len(COMB_TUNING[i], 0))),
            combs_right: std::array::from_fn(|i| Comb::new(comb_len(COMB_TUNING[i], spread))),
            allpass_left: std::array::from_fn(|i| AllPass::new(comb_len(ALLPASS_TUNING[i], 0))),
            allpass_right: std::array::from_fn(|i| {
                AllPass::new(comb_len(ALLPASS_TUNING[i], spread))
            }),
            wet_current: wet,
            wet_target: wet,
            room_current: room,
            room_target: room,
            damping_current: damping,
            damping_target: damping,
            coeff,
        }
    }
}

fn one_pole_coeff(sample_rate: u32) -> f32 {
    let tau_seconds = f64::from(REVERB_SMOOTH_TAU_MS) / 1000.0;
    let rate = f64::from(sample_rate.max(1));
    (1.0 - (-1.0 / (tau_seconds * rate)).exp()) as f32
}

impl Reverb {
    /// Sample rate yang dipakai delay line.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Latensi tambahan reverb dalam sample: jalur dry langsung, jadi 0.
    pub fn latency_samples(&self) -> usize {
        0
    }

    /// Mengeset wet 0..1 (di luar rentang dijepit; non-finite diabaikan).
    pub fn set_wet(&mut self, wet: f32) {
        if wet.is_finite() {
            self.wet_target = wet.clamp(REVERB_WET_MIN, REVERB_WET_MAX);
        }
    }

    /// Target wet saat ini.
    pub fn wet(&self) -> f32 {
        self.wet_target
    }

    /// Nilai wet setelah smoothing.
    pub fn current_wet(&self) -> f32 {
        self.wet_current
    }

    /// Mengeset room size 0,3..0,9 (di luar rentang dijepit).
    pub fn set_room_size(&mut self, room_size: f32) {
        if room_size.is_finite() {
            self.room_target = room_size.clamp(REVERB_ROOM_MIN, REVERB_ROOM_MAX);
        }
    }

    /// Target room size.
    pub fn room_size(&self) -> f32 {
        self.room_target
    }

    /// Nilai room size setelah smoothing.
    pub fn current_room_size(&self) -> f32 {
        self.room_current
    }

    /// Mengeset damping 0,2..0,8 (di luar rentang dijepit).
    pub fn set_damping(&mut self, damping: f32) {
        if damping.is_finite() {
            self.damping_target = damping.clamp(REVERB_DAMPING_MIN, REVERB_DAMPING_MAX);
        }
    }

    /// Target damping.
    pub fn damping(&self) -> f32 {
        self.damping_target
    }

    /// Nilai damping setelah smoothing.
    pub fn current_damping(&self) -> f32 {
        self.damping_current
    }

    /// Mengosongkan state delay line dan mengembalikan parameter ke default.
    pub fn reset(&mut self) {
        for comb in &mut self.combs_left {
            comb.reset();
        }
        for comb in &mut self.combs_right {
            comb.reset();
        }
        for allpass in &mut self.allpass_left {
            allpass.reset();
        }
        for allpass in &mut self.allpass_right {
            allpass.reset();
        }
        self.wet_current = REVERB_DEFAULT_WET;
        self.wet_target = REVERB_DEFAULT_WET;
        self.room_current = REVERB_DEFAULT_ROOM;
        self.room_target = REVERB_DEFAULT_ROOM;
        self.damping_current = REVERB_DEFAULT_DAMPING;
        self.damping_target = REVERB_DEFAULT_DAMPING;
    }

    /// Memproses satu blok stereo interleaved in-place. Wet 0 = bypass exact.
    pub fn process(&mut self, buffer: &mut [f32]) {
        let (frames, _) = buffer.as_chunks_mut::<2>();
        for frame in frames {
            self.wet_current += (self.wet_target - self.wet_current) * self.coeff;
            if (self.wet_target - self.wet_current).abs() <= SNAP_EPSILON {
                self.wet_current = self.wet_target;
            }
            self.room_current += (self.room_target - self.room_current) * self.coeff;
            if (self.room_target - self.room_current).abs() <= SNAP_EPSILON {
                self.room_current = self.room_target;
            }
            self.damping_current += (self.damping_target - self.damping_current) * self.coeff;
            if (self.damping_target - self.damping_current).abs() <= SNAP_EPSILON {
                self.damping_current = self.damping_target;
            }

            let input = (frame[0] + frame[1]) * 0.5 * INPUT_GAIN;
            let feedback = 0.7 + 0.28 * self.room_current;
            let damp1 = 0.4 * self.damping_current;
            let damp2 = 1.0 - damp1;

            let mut sum_left = 0.0f32;
            for comb in &mut self.combs_left {
                sum_left += comb.process(input, feedback, damp1, damp2);
            }
            let mut out_left = sum_left;
            for allpass in &mut self.allpass_left {
                out_left = allpass.process(out_left);
            }

            let mut sum_right = 0.0f32;
            for comb in &mut self.combs_right {
                sum_right += comb.process(input, feedback, damp1, damp2);
            }
            let mut out_right = sum_right;
            for allpass in &mut self.allpass_right {
                out_right = allpass.process(out_right);
            }

            let wet = self.wet_current;
            let dry = 1.0 - DRY_WET_REDUCTION * wet;
            frame[0] = frame[0] * dry + out_left * wet;
            frame[1] = frame[1] * dry + out_right * wet;
        }
    }
}
