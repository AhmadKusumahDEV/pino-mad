//! Engine audio Pino.
//!
//! Crate ini tidak bergantung pada egui, cpal, atau OS API. Saat ini berisi sample
//! bank dan pemuatnya (P1-002); voice, envelope, dan mixer menyusul di task P1
//! berikutnya.

pub mod sample;

pub use sample::{
    load_wav, Sample, SampleBank, SampleError, SampleId, VelocityLayer, Zone, ENGINE_SAMPLE_RATE,
    MAX_SAMPLE_SECONDS, MIN_SAMPLE_SECONDS, OUTPUT_CHANNELS, SUPPORTED_SAMPLE_RATES,
    TARGET_PEAK_DBFS,
};
