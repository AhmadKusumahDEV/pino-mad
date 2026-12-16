//! Envelope ADSR untuk voice.
//!
//! Tahap dihitung dari penghitung sampel, bukan akumulasi tambahan per sampel, sehingga
//! akhir setiap tahap tepat dan release selalu berakhir tepat di 0.

/// Konfigurasi envelope ADSR. Semua durasi dalam milidetik.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnvelopeConfig {
    pub attack_ms: f32,
    pub decay_ms: f32,
    pub sustain: f32,
    pub release_ms: f32,
}

impl Default for EnvelopeConfig {
    /// Default sample piano one-shot: tanpa attack/decay (gain awal 1, sustain 1) dan
    /// release 260 ms sesuai docs/06 §10.
    fn default() -> Self {
        Self {
            attack_ms: 0.0,
            decay_ms: 0.0,
            sustain: 1.0,
            release_ms: 260.0,
        }
    }
}

/// Tahap envelope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvelopeStage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

/// Envelope ADSR yang stabil secara numerik (tanpa akumulasi galat).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Envelope {
    config: EnvelopeConfig,
    stage: EnvelopeStage,
    sample_rate: u32,
    level: f32,
    stage_pos: u32,
    stage_len: u32,
    release_start: f32,
}

impl Envelope {
    /// Membuat envelope dengan konfigurasi yang dijepit ke nilai aman.
    pub fn new(config: EnvelopeConfig) -> Self {
        let attack_ms = sanitize_ms(config.attack_ms);
        let decay_ms = sanitize_ms(config.decay_ms);
        let release_ms = sanitize_ms(config.release_ms);
        let sustain = if config.sustain.is_finite() {
            config.sustain.clamp(0.0, 1.0)
        } else {
            1.0
        };
        Self {
            config: EnvelopeConfig {
                attack_ms,
                decay_ms,
                sustain,
                release_ms,
            },
            stage: EnvelopeStage::Idle,
            sample_rate: 48_000,
            level: 0.0,
            stage_pos: 0,
            stage_len: 0,
            release_start: 0.0,
        }
    }

    /// Konfigurasi envelope yang sedang dipakai.
    pub fn config(&self) -> EnvelopeConfig {
        self.config
    }

    /// Tahap envelope saat ini.
    pub fn stage(&self) -> EnvelopeStage {
        self.stage
    }

    /// Level gain saat ini (0.0–1.0).
    pub fn level(&self) -> f32 {
        self.level
    }

    /// `true` bila envelope masih berjalan.
    pub fn is_active(&self) -> bool {
        !matches!(self.stage, EnvelopeStage::Idle)
    }

    /// Mempersiapkan envelope untuk note-on.
    pub fn note_on(&mut self, sample_rate: u32) {
        self.sample_rate = sample_rate.max(1);
        self.stage_pos = 0;
        let attack = ms_to_samples(self.config.attack_ms, self.sample_rate);
        if attack == 0 {
            self.level = 1.0;
            self.enter_decay();
        } else {
            self.stage = EnvelopeStage::Attack;
            self.stage_len = attack;
            self.level = 0.0;
        }
    }

    /// Memulai fase release (note-off). Bila sudah release atau idle, tidak berbuat apa-apa.
    pub fn note_off(&mut self, sample_rate: u32) {
        if matches!(self.stage, EnvelopeStage::Idle | EnvelopeStage::Release) {
            return;
        }
        let release = ms_to_samples(self.config.release_ms, sample_rate.max(1));
        if release == 0 {
            self.level = 0.0;
            self.stage = EnvelopeStage::Idle;
            self.stage_pos = 0;
            self.stage_len = 0;
            return;
        }
        self.stage = EnvelopeStage::Release;
        self.stage_pos = 0;
        self.stage_len = release;
        self.release_start = self.level;
    }

    /// Mengembalikan envelope ke kondisi diam.
    pub fn reset(&mut self) {
        self.stage = EnvelopeStage::Idle;
        self.level = 0.0;
        self.stage_pos = 0;
        self.stage_len = 0;
        self.release_start = 0.0;
    }

    /// Menghitung level satu sample berikutnya dan memajukan tahap.
    pub fn next_sample(&mut self) -> f32 {
        match self.stage {
            EnvelopeStage::Idle => {
                self.level = 0.0;
                0.0
            }
            EnvelopeStage::Attack => {
                self.stage_pos = self.stage_pos.saturating_add(1);
                if self.stage_pos >= self.stage_len {
                    self.level = 1.0;
                    self.enter_decay();
                } else {
                    self.level = self.stage_pos as f32 / self.stage_len.max(1) as f32;
                }
                self.level
            }
            EnvelopeStage::Decay => {
                self.stage_pos = self.stage_pos.saturating_add(1);
                let target = self.config.sustain;
                if self.stage_pos >= self.stage_len {
                    self.level = target;
                    self.stage = EnvelopeStage::Sustain;
                    self.stage_pos = 0;
                    self.stage_len = 0;
                } else {
                    let t = self.stage_pos as f32 / self.stage_len.max(1) as f32;
                    self.level = 1.0 + (target - 1.0) * t;
                }
                self.level
            }
            EnvelopeStage::Sustain => {
                self.level = self.config.sustain;
                self.level
            }
            EnvelopeStage::Release => {
                self.stage_pos = self.stage_pos.saturating_add(1);
                if self.stage_pos >= self.stage_len {
                    self.level = 0.0;
                    self.stage = EnvelopeStage::Idle;
                    self.stage_pos = 0;
                    self.stage_len = 0;
                } else {
                    let t = self.stage_pos as f32 / self.stage_len.max(1) as f32;
                    self.level = self.release_start * (1.0 - t);
                }
                self.level
            }
        }
    }

    fn enter_decay(&mut self) {
        let decay = ms_to_samples(self.config.decay_ms, self.sample_rate);
        if decay == 0 {
            self.level = self.config.sustain;
            self.stage = EnvelopeStage::Sustain;
            self.stage_pos = 0;
            self.stage_len = 0;
        } else {
            self.stage = EnvelopeStage::Decay;
            self.stage_pos = 0;
            self.stage_len = decay;
        }
    }
}

fn sanitize_ms(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

fn ms_to_samples(milliseconds: f32, sample_rate: u32) -> u32 {
    let samples = f64::from(sanitize_ms(milliseconds)) * f64::from(sample_rate) / 1000.0;
    samples.round().clamp(0.0, f64::from(u32::MAX)) as u32
}
