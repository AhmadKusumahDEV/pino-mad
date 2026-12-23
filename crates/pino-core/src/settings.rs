use serde::{Deserialize, Deserializer, Serialize};

pub const SETTINGS_SCHEMA_VERSION: u32 = 1;
pub const ALLOWED_BUFFER_FRAMES: [u32; 3] = [128, 256, 512];
pub const DEFAULT_BUFFER_FRAMES: u32 = 256;
pub const MIN_MASTER_DB: f32 = -60.0;
pub const MAX_MASTER_DB: f32 = 0.0;
pub const DEFAULT_MASTER_DB: f32 = -6.0;
pub const MIN_REVERB: f32 = 0.0;
pub const MAX_REVERB: f32 = 1.0;
pub const DEFAULT_REVERB: f32 = 0.18;
pub const MIN_COMPUTER_VELOCITY: f32 = 0.1;
pub const MAX_COMPUTER_VELOCITY: f32 = 1.0;
pub const DEFAULT_COMPUTER_VELOCITY: f32 = 0.72;
pub const DEFAULT_ACTIVE_NOTE_SET: &str = "natural-14";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VelocityCurve {
    Soft,
    #[default]
    Linear,
    Hard,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioSettings {
    pub output_device: Option<String>,
    pub buffer_frames: u32,
    pub sample_rate: u32,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            output_device: None,
            buffer_frames: 256,
            sample_rate: 48_000,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MixSettings {
    pub master_db: f32,
    pub reverb: f32,
}

impl Default for MixSettings {
    fn default() -> Self {
        Self {
            master_db: -6.0,
            reverb: 0.18,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InputSettings {
    pub velocity_curve: VelocityCurve,
    pub computer_velocity: f32,
    pub midi_device: Option<String>,
}

impl Default for InputSettings {
    fn default() -> Self {
        Self {
            velocity_curve: VelocityCurve::Linear,
            computer_velocity: 0.72,
            midi_device: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiSettings {
    pub theme: Theme,
    pub show_note_labels: bool,
    pub show_key_labels: bool,
    pub onboarding_completed: bool,
    pub active_note_set: String,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            show_note_labels: true,
            show_key_labels: true,
            onboarding_completed: false,
            active_note_set: DEFAULT_ACTIVE_NOTE_SET.to_owned(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Settings {
    pub schema_version: u32,
    pub audio: AudioSettings,
    pub mix: MixSettings,
    pub input: InputSettings,
    pub ui: UiSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            audio: AudioSettings::default(),
            mix: MixSettings::default(),
            input: InputSettings::default(),
            ui: UiSettings::default(),
        }
    }
}

impl Settings {
    pub fn normalize(&mut self) {
        if !ALLOWED_BUFFER_FRAMES.contains(&self.audio.buffer_frames) {
            self.audio.buffer_frames = DEFAULT_BUFFER_FRAMES;
        }
        self.mix.master_db = sanitize_f32(
            self.mix.master_db,
            MIN_MASTER_DB,
            MAX_MASTER_DB,
            DEFAULT_MASTER_DB,
        );
        self.mix.reverb = sanitize_f32(self.mix.reverb, MIN_REVERB, MAX_REVERB, DEFAULT_REVERB);
        self.input.computer_velocity = sanitize_f32(
            self.input.computer_velocity,
            MIN_COMPUTER_VELOCITY,
            MAX_COMPUTER_VELOCITY,
            DEFAULT_COMPUTER_VELOCITY,
        );
    }

    pub fn reset_preferences(&mut self) {
        self.audio.output_device = None;
        self.mix = MixSettings::default();
        self.input.velocity_curve = VelocityCurve::Linear;
        self.input.computer_velocity = DEFAULT_COMPUTER_VELOCITY;
        self.input.midi_device = None;
        self.ui.theme = Theme::System;
    }
}

fn sanitize_f32(value: f32, min: f32, max: f32, default: f32) -> f32 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        default
    }
}

#[derive(Deserialize)]
#[serde(default)]
struct RawSettings {
    schema_version: u32,
    audio: AudioSettings,
    mix: MixSettings,
    input: InputSettings,
    ui: UiSettings,
}

impl Default for RawSettings {
    fn default() -> Self {
        let Settings {
            schema_version,
            audio,
            mix,
            input,
            ui,
        } = Settings::default();
        Self {
            schema_version,
            audio,
            mix,
            input,
            ui,
        }
    }
}

impl<'de> Deserialize<'de> for Settings {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawSettings::deserialize(deserializer)?;
        let mut settings = Self {
            schema_version: raw.schema_version,
            audio: raw.audio,
            mix: raw.mix,
            input: raw.input,
            ui: raw.ui,
        };
        settings.normalize();
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_matches_documented_v1_defaults() {
        let settings = Settings::default();
        assert_eq!(settings.schema_version, 1);
        assert_eq!(settings.audio.output_device, None);
        assert_eq!(settings.audio.buffer_frames, 256);
        assert_eq!(settings.audio.sample_rate, 48_000);
        assert_eq!(settings.mix.master_db, -6.0);
        assert_eq!(settings.mix.reverb, 0.18);
        assert_eq!(settings.input.velocity_curve, VelocityCurve::Linear);
        assert_eq!(settings.input.computer_velocity, 0.72);
        assert_eq!(settings.input.midi_device, None);
        assert_eq!(settings.ui.theme, Theme::System);
        assert!(settings.ui.show_note_labels);
        assert!(settings.ui.show_key_labels);
        assert!(!settings.ui.onboarding_completed);
        assert_eq!(settings.ui.active_note_set, "natural-14");
    }

    #[test]
    fn normalize_clamps_ranges_and_non_finite_values() {
        let mut settings = Settings::default();
        settings.audio.buffer_frames = 300;
        settings.mix.master_db = -120.0;
        settings.mix.reverb = 2.0;
        settings.input.computer_velocity = 0.0;
        settings.normalize();
        assert_eq!(settings.audio.buffer_frames, 256);
        assert_eq!(settings.mix.master_db, -60.0);
        assert_eq!(settings.mix.reverb, 1.0);
        assert_eq!(settings.input.computer_velocity, 0.1);

        let mut settings = Settings::default();
        settings.mix.master_db = f32::NAN;
        settings.mix.reverb = f32::INFINITY;
        settings.input.computer_velocity = f32::NEG_INFINITY;
        settings.normalize();
        assert_eq!(settings.mix.master_db, -6.0);
        assert_eq!(settings.mix.reverb, 0.18);
        assert_eq!(settings.input.computer_velocity, 0.72);
    }

    #[test]
    fn reset_preferences_keeps_unlisted_fields() {
        let mut settings = Settings::default();
        settings.audio.output_device = Some("Speakers".into());
        settings.audio.buffer_frames = 512;
        settings.audio.sample_rate = 44_100;
        settings.mix.master_db = -12.0;
        settings.mix.reverb = 0.5;
        settings.input.velocity_curve = VelocityCurve::Hard;
        settings.input.computer_velocity = 0.9;
        settings.input.midi_device = Some("Keystation".into());
        settings.ui.theme = Theme::Dark;
        settings.ui.show_note_labels = false;
        settings.ui.show_key_labels = false;
        settings.ui.onboarding_completed = true;
        settings.ui.active_note_set = "custom".into();

        settings.reset_preferences();

        assert_eq!(settings.audio.output_device, None);
        assert_eq!(settings.audio.buffer_frames, 512);
        assert_eq!(settings.audio.sample_rate, 44_100);
        assert_eq!(settings.mix.master_db, -6.0);
        assert_eq!(settings.mix.reverb, 0.18);
        assert_eq!(settings.input.velocity_curve, VelocityCurve::Linear);
        assert_eq!(settings.input.computer_velocity, 0.72);
        assert_eq!(settings.input.midi_device, None);
        assert_eq!(settings.ui.theme, Theme::System);
        assert!(!settings.ui.show_note_labels);
        assert!(!settings.ui.show_key_labels);
        assert!(settings.ui.onboarding_completed);
        assert_eq!(settings.ui.active_note_set, "custom");
    }
}
