//! Antarmuka pengguna Pino berbasis egui.

pub mod app;
pub mod keyboard;
pub mod strings;
pub mod theme;

pub use app::{AudioStatus, PinoApp, FOOTER_HEIGHT, TOP_BAR_HEIGHT};
pub use eframe::egui;
pub use keyboard::{
    keyboard_band_height, KeyLayout, KeyboardConfig, KeyboardEvent, KeyboardLayout, KeyboardOutput,
    KeyboardWidget, KEYBOARD_HEIGHT_FRACTION, KEY_GAP, KEY_PRESS_OFFSET, MIN_KEYBOARD_HEIGHT,
    NATURAL_KEY_COUNT, SIDE_MARGIN,
};
pub use theme::Theme;
