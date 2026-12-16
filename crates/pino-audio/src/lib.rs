//! Engine audio Pino.
//!
//! Crate ini tidak bergantung pada egui, cpal, atau OS API. Saat ini berisi sample
//! bank dan pemuatnya (P1-002) serta voice pool (P1-003); envelope, gain, dan
//! mixer menyusul di P1-004.

pub mod engine;
pub mod sample;
pub mod voice;

pub use engine::{Engine, SOFT_LAYER_MAX_VELOCITY};
pub use sample::{
    load_wav, Sample, SampleBank, SampleError, SampleId, VelocityLayer, Zone, ENGINE_SAMPLE_RATE,
    MAX_SAMPLE_SECONDS, MIN_SAMPLE_SECONDS, OUTPUT_CHANNELS, SUPPORTED_SAMPLE_RATES,
    TARGET_PEAK_DBFS,
};
pub use voice::{Voice, VoiceState, MAX_VOICES, RELEASE_MS, STEAL_FADE_MS};
