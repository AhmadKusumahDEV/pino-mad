//! Normalisasi input Pino: identitas sumber, state keyboard, state sustain,
//! kurva velocity, dan parser MIDI.
//!
//! Crate ini hanya bergantung pada `pino-core`. Ia tidak mengetahui egui, cpal,
//! midir, atau engine audio; keluarannya adalah event kecil yang dapat dikirim
//! ke antrean audio oleh lapisan aplikasi.

pub mod keymap;
pub mod midi;
pub mod midi_device;
pub mod routing;
pub mod state;
pub mod sustain;
pub mod velocity;

pub use keymap::{note_for, PhysicalKey};
pub use midi::{MidiDiagnostics, MidiEvent, MidiParser};
pub use midi_device::{
    select_device, DeviceSelection, MidiPortInfo, ReconnectAction, ReconnectSchedule,
    RECONNECT_INTERVAL, RECONNECT_WINDOW,
};
pub use routing::{InputRouter, RoutedEvent, RoutedEvents, UI_SOURCE, UI_SUSTAIN_SOURCE};
pub use state::{AllNotesOff, KeyboardState, NoteEvent, SourceId};
pub use sustain::{SustainSource, SustainState, MAX_SUSTAIN_SOURCES};
pub use velocity::{
    VelocityConfig, VelocityCurve, DEFAULT_VELOCITY, MAX_MIDI_VELOCITY, MAX_VELOCITY,
    MIN_MIDI_VELOCITY, MIN_VELOCITY,
};
