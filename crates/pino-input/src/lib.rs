//! Normalisasi input Pino: identitas sumber, state keyboard, dan kurva velocity.
//!
//! Crate ini hanya bergantung pada `pino-core`. Ia tidak mengetahui egui, cpal,
//! midir, atau engine audio; keluarannya adalah event kecil yang dapat dikirim
//! ke antrean audio oleh lapisan aplikasi.

pub mod keymap;
pub mod state;
pub mod velocity;

pub use keymap::{note_for, PhysicalKey};
pub use state::{AllNotesOff, KeyboardState, NoteEvent, SourceId};
pub use velocity::{
    VelocityConfig, VelocityCurve, DEFAULT_VELOCITY, MAX_MIDI_VELOCITY, MAX_VELOCITY,
    MIN_MIDI_VELOCITY, MIN_VELOCITY,
};
