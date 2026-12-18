//! Engine audio Pino.
//!
//! Crate ini tidak bergantung pada egui, cpal, atau OS API. Saat ini berisi sample
//! bank dan pemuatnya (P1-002), voice pool (P1-003), serta envelope, gain, dan
//! mixer (P1-004).

pub mod engine;
pub mod envelope;
pub mod gain;
pub mod mixer;
pub mod reverb;
pub mod sample;
pub mod voice;

pub use engine::{Engine, SOFT_LAYER_MAX_VELOCITY};
pub use envelope::{Envelope, EnvelopeConfig, EnvelopeStage};
pub use gain::{
    db_to_gain, SmoothedGain, MASTER_GAIN_DEFAULT_DB, MASTER_GAIN_MAX_DB, MASTER_GAIN_MIN_DB,
    MASTER_SMOOTH_TAU_MS,
};
pub use mixer::{Mixer, SoftLimiter, LIMITER_DRIVE, VOICE_HEADROOM, VOICE_HEADROOM_DB};
pub use reverb::{
    Reverb, ReverbConfig, REVERB_DAMPING_MAX, REVERB_DAMPING_MIN, REVERB_DEFAULT_DAMPING,
    REVERB_DEFAULT_ROOM, REVERB_DEFAULT_WET, REVERB_ROOM_MAX, REVERB_ROOM_MIN,
    REVERB_SMOOTH_TAU_MS, REVERB_WET_MAX, REVERB_WET_MIN,
};

pub use sample::{
    load_wav, Sample, SampleBank, SampleError, SampleId, VelocityLayer, Zone, ENGINE_SAMPLE_RATE,
    MAX_SAMPLE_SECONDS, MIN_SAMPLE_SECONDS, OUTPUT_CHANNELS, SUPPORTED_SAMPLE_RATES,
    TARGET_PEAK_DBFS,
};
pub use voice::{Voice, VoiceState, MAX_VOICES, STEAL_FADE_MS};
