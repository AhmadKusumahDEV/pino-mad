//! Tipe domain inti Pino.
//!
//! Semua pitch memakai MIDI note number (`NoteId`); nama nada adalah fungsi turunan.

pub mod note;
pub mod settings;

pub use note::{natural_14, note_name, NoteId};
pub use settings::{
    AudioSettings, InputSettings, MixSettings, Settings, Theme, UiSettings, VelocityCurve,
    SETTINGS_SCHEMA_VERSION,
};
