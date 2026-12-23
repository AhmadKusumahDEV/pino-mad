//! Snapshot status host audio lock-free (hanya atomik).

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::Arc;

use pino_audio::Engine;

use crate::config::SampleFormatKind;

/// Status siklus hidup host audio.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineState {
    Stopped,
    Running,
    Error,
}

impl EngineState {
    pub(crate) fn to_u8(self) -> u8 {
        match self {
            Self::Stopped => 0,
            Self::Running => 1,
            Self::Error => 2,
        }
    }

    pub(crate) fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::Running,
            2 => Self::Error,
            _ => Self::Stopped,
        }
    }
}

/// Snapshot status yang dapat dibaca UI/main thread tanpa menunggu audio thread.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HostSnapshot {
    pub state: EngineState,
    pub sample_rate: u32,
    pub buffer_frames: u32,
    pub sample_format: SampleFormatKind,
    pub active_voices: u8,
    pub voice_drops: u32,
    pub dropped_events: u32,
    pub xruns: u32,
    pub error_callbacks: u32,
}

pub(crate) struct SharedState {
    pub state: AtomicU8,
    pub sample_rate: AtomicU32,
    pub buffer_frames: AtomicU32,
    pub sample_format: AtomicU8,
    pub active_voices: AtomicU32,
    pub voice_drops: AtomicU32,
    pub dropped_events: Arc<AtomicU32>,
    pub xruns: AtomicU32,
    pub error_callbacks: AtomicU32,
    pub failed: AtomicBool,
}

impl SharedState {
    pub(crate) fn new() -> Self {
        Self {
            state: AtomicU8::new(EngineState::Stopped.to_u8()),
            sample_rate: AtomicU32::new(0),
            buffer_frames: AtomicU32::new(0),
            sample_format: AtomicU8::new(SampleFormatKind::Other.to_u8()),
            active_voices: AtomicU32::new(0),
            voice_drops: AtomicU32::new(0),
            dropped_events: Arc::new(AtomicU32::new(0)),
            xruns: AtomicU32::new(0),
            error_callbacks: AtomicU32::new(0),
            failed: AtomicBool::new(false),
        }
    }

    pub(crate) fn snapshot(&self) -> HostSnapshot {
        HostSnapshot {
            state: EngineState::from_u8(self.state.load(Ordering::Acquire)),
            sample_rate: self.sample_rate.load(Ordering::Relaxed),
            buffer_frames: self.buffer_frames.load(Ordering::Relaxed),
            sample_format: SampleFormatKind::from_u8(self.sample_format.load(Ordering::Relaxed)),
            active_voices: self.active_voices.load(Ordering::Relaxed).min(255) as u8,
            voice_drops: self.voice_drops.load(Ordering::Relaxed),
            dropped_events: self.dropped_events.load(Ordering::Relaxed),
            xruns: self.xruns.load(Ordering::Relaxed),
            error_callbacks: self.error_callbacks.load(Ordering::Relaxed),
        }
    }

    pub(crate) fn update_engine(&self, engine: &Engine) {
        let voices = engine.active_voices().min(usize::from(u8::MAX)) as u32;
        self.active_voices.store(voices, Ordering::Relaxed);
        self.voice_drops
            .store(engine.voice_drops(), Ordering::Relaxed);
    }
}
