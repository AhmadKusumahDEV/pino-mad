//! Tipe domain inti Pino.
//!
//! Semua pitch memakai MIDI note number (`NoteId`); nama nada adalah fungsi turunan.

pub mod note;

pub use note::{natural_14, note_name, NoteId};
