//! Kontrak kecil antara UI dengan penyimpanan pengaturan dan audio.

use pino_core::settings::{DEFAULT_COMPUTER_VELOCITY, DEFAULT_MASTER_DB, DEFAULT_REVERB};
use pino_core::{Theme as ThemePreference, VelocityCurve as CoreVelocityCurve};

/// Preferensi UI yang dibaca dari store pengaturan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiPreferences {
    pub theme: ThemePreference,
    pub show_note_labels: bool,
    pub show_key_labels: bool,
    pub onboarding_completed: bool,
}

impl Default for UiPreferences {
    fn default() -> Self {
        Self {
            theme: ThemePreference::System,
            show_note_labels: true,
            show_key_labels: true,
            onboarding_completed: false,
        }
    }
}

/// Preferensi suara yang dibaca dan diubah dari panel pengaturan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundPreferences {
    pub master_db: f32,
    pub reverb: f32,
    pub velocity_curve: CoreVelocityCurve,
    pub computer_velocity: f32,
}

impl Default for SoundPreferences {
    fn default() -> Self {
        Self {
            master_db: DEFAULT_MASTER_DB,
            reverb: DEFAULT_REVERB,
            velocity_curve: CoreVelocityCurve::Linear,
            computer_velocity: DEFAULT_COMPUTER_VELOCITY,
        }
    }
}

/// Kontrak kecil pengaturan agar `pino-ui` tidak bergantung pada `pino-storage`.
pub trait SettingsControl {
    fn preferences(&self) -> UiPreferences;
    fn sound(&self) -> SoundPreferences;
    fn is_read_only(&self) -> bool;
    fn set_onboarding_completed(&mut self, completed: bool);
    fn set_theme(&mut self, theme: ThemePreference);
    fn set_show_note_labels(&mut self, show: bool);
    fn set_show_key_labels(&mut self, show: bool);
    fn set_master_db(&mut self, db: f32);
    fn set_reverb(&mut self, mix: f32);
    fn set_velocity_curve(&mut self, curve: CoreVelocityCurve);
    fn set_computer_velocity(&mut self, velocity: f32);
    fn reset_preferences(&mut self);
    fn notice(&self) -> Option<String>;
    fn dismiss_notice(&mut self);
    fn poll(&mut self);
    fn flush(&mut self);
}
