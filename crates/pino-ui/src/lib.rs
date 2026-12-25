//! Antarmuka pengguna Pino berbasis egui.

pub mod app;
pub mod contracts;
pub mod input;
pub mod keyboard;
pub mod onboarding;
pub(crate) mod settings_controls;
pub(crate) mod settings_midi;
pub mod settings_panel;
pub mod status;
pub mod strings;
pub mod theme;

pub use app::{
    shell_layout, PinoApp, ShellLayout, AUDIO_STATUS_POLL_MS, FOOTER_HEIGHT,
    PENDING_AUDIO_MAX_AGE_MS, SHUTDOWN_FADE_MS, TOP_BAR_HEIGHT,
};
pub use contracts::{
    AudioControl, MidiSnapshot, MidiStatus, PressedNotes, SettingsControl, SoundPreferences,
    UiPreferences,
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
pub use onboarding::{
    escape_completes_onboarding, note_on_should_complete, onboarding_layout, show_onboarding_card,
    OnboardingLayout, OnboardingState, ONBOARDING_CARD_HEIGHT, ONBOARDING_MAX_WIDTH,
};
pub use pino_core::Theme as ThemePreference;
pub use status::{
    paint_help_button, paint_status_pill, select_top_element, show_error_banner,
    show_notice_banner, status_from_snapshot, AudioSnapshot, AudioStatus, SnapshotState,
    StatusIcon, StatusStabilizer, TopElement, FALLBACK_BUFFER_FRAMES, PRIMARY_BUFFER_FRAMES,
    STATUS_STABLE_MS, TARGET_SAMPLE_RATE,
};
pub use theme::{contrast_ratio, relative_luminance, Theme};
