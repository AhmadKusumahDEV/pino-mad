//! Antarmuka pengguna Pino berbasis egui.

pub mod app;
pub mod input;
pub mod keyboard;
pub mod strings;
pub mod theme;

pub use app::{
    AudioControl, AudioStatus, PinoApp, AUDIO_STATUS_POLL_MS, FOOTER_HEIGHT,
    PENDING_AUDIO_MAX_AGE_MS, SHUTDOWN_FADE_MS, TOP_BAR_HEIGHT,
};
pub use eframe::egui;
pub use input::{
    translate_egui_events, AudioMessage, InputController, InputEvent, KeyModifiers, PointerButton,
    ESCAPE_WINDOW_SECONDS, MAX_POINTERS, MOUSE_POINTER_ID,
};
pub use keyboard::{
    key_widget_id, keyboard_band_height, keyboard_keys_allowed, KeyLayout, KeyboardConfig,
    KeyboardLayout, KeyboardOutput, KeyboardWidget, KEYBOARD_HEIGHT_FRACTION, KEY_GAP,
    KEY_PRESS_OFFSET, MIN_KEYBOARD_HEIGHT, NATURAL_KEY_COUNT, SIDE_MARGIN,
};
pub use theme::Theme;
