use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use pino_core::{Settings, Theme, VelocityCurve};
use pino_storage::paths::{
    cache_dir, logs_dir, notesets_path, resolve_data_dir, settings_path, PathEnv, Platform,
};
use pino_storage::settings::{LoadOutcome, ReadOnlyReason, SettingsStore, StorageError};
use pino_storage::{AutoSave, AUTOSAVE_DEBOUNCE, AUTOSAVE_RETRY_DELAY};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(name: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "pino-storage-{name}-{}-{nanos}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn join(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn custom_settings() -> Settings {
    let mut settings = Settings::default();
    settings.audio.output_device = Some("Speakers (Realtek)".into());
    settings.audio.buffer_frames = 128;
    settings.audio.sample_rate = 44_100;
    settings.mix.master_db = -12.5;
    settings.mix.reverb = 0.5;
    settings.input.velocity_curve = VelocityCurve::Soft;
    settings.input.computer_velocity = 0.85;
    settings.input.midi_device = Some("Keystation 49".into());
    settings.ui.theme = Theme::Dark;
    settings.ui.show_note_labels = false;
    settings.ui.show_key_labels = false;
    settings.ui.onboarding_completed = true;
    settings.ui.active_note_set = "latihan".into();
    settings
}

fn backup_path(store: &SettingsStore) -> PathBuf {
    match store.outcome() {
        LoadOutcome::CorruptBackedUp(backup_path) => backup_path.clone(),
        other => panic!("outcome tidak terduga: {other:?}"),
    }
}

fn assert_corrupt_backup(name: &str, original: &[u8]) -> TempDir {
    let temp = TempDir::new(name);
    let path = temp.join("settings.json");
    fs::write(&path, original).unwrap();
    let store = SettingsStore::open(path.as_path()).unwrap();
    let backup = backup_path(&store);
    assert_eq!(fs::read(&backup).unwrap(), original);
    let file_name = backup.file_name().unwrap().to_string_lossy();
    assert!(file_name.starts_with("settings.corrupt-"));
    assert!(file_name.ends_with(".json"));
    assert_eq!(store.settings(), &Settings::default());
    assert!(!store.is_read_only());
    assert!(!path.exists());
    assert!(store.outcome().warning_message().is_some());
    temp
}

#[test]
fn default_settings_serializes_to_documented_v1_structure() {
    let temp = TempDir::new("default");
    let path = temp.join("settings.json");
    let store = SettingsStore::open(path.as_path()).unwrap();
    assert_eq!(store.outcome(), &LoadOutcome::Missing);
    store.save(store.settings()).unwrap();

    let raw = fs::read_to_string(&path).unwrap();
    let expected = concat!(
        "{\n",
        "  \"schema_version\": 1,\n",
        "  \"audio\": {\n",
        "    \"output_device\": null,\n",
        "    \"buffer_frames\": 256,\n",
        "    \"sample_rate\": 48000\n",
        "  },\n",
        "  \"mix\": {\n",
        "    \"master_db\": -6.0,\n",
        "    \"reverb\": 0.18\n",
        "  },\n",
        "  \"input\": {\n",
        "    \"velocity_curve\": \"linear\",\n",
        "    \"computer_velocity\": 0.72,\n",
        "    \"midi_device\": null\n",
        "  },\n",
        "  \"ui\": {\n",
        "    \"theme\": \"system\",\n",
        "    \"show_note_labels\": true,\n",
        "    \"show_key_labels\": true,\n",
        "    \"onboarding_completed\": false,\n",
        "    \"active_note_set\": \"natural-14\"\n",
        "  }\n",
        "}\n"
    );
    assert_eq!(raw, expected);
}

#[test]
fn round_trip_creates_folder_and_overwrites_existing_file() {
    let temp = TempDir::new("roundtrip");
    let path = temp.join("nested/data/settings.json");
    let store = SettingsStore::open(path.as_path()).unwrap();
    let first = custom_settings();
    store.save(&first).unwrap();

    let loaded = SettingsStore::open(path.as_path()).unwrap();
    assert_eq!(loaded.outcome(), &LoadOutcome::Loaded);
    assert_eq!(loaded.settings(), &first);
    assert!(!loaded.is_read_only());

    let mut second = first.clone();
    second.mix.master_db = -3.0;
    second.audio.buffer_frames = 512;
    loaded.save(&second).unwrap();
    let reloaded = SettingsStore::open(path.as_path()).unwrap();
    assert_eq!(reloaded.settings(), &second);
    assert!(!temp.join("nested/data/settings.json.tmp").exists());
}

#[test]
fn missing_file_uses_defaults_without_warning() {
    let temp = TempDir::new("missing");
    let path = temp.join("settings.json");
    let store = SettingsStore::open(path.as_path()).unwrap();
    assert_eq!(store.outcome(), &LoadOutcome::Missing);
    assert_eq!(store.settings(), &Settings::default());
    assert_eq!(store.outcome().warning_message(), None);
    assert!(!store.is_read_only());
    assert!(!path.exists());
}

#[test]
fn corrupt_json_is_backed_up_byte_for_byte() {
    let original = b"{ ini bukan json";
    let temp = assert_corrupt_backup("corrupt-json", original);
    let path = temp.join("settings.json");
    fs::write(&path, b"isi sementara").unwrap();
    let store = SettingsStore::open(path.as_path()).unwrap();
    store.save(&custom_settings()).unwrap();
    let reloaded = SettingsStore::open(path.as_path()).unwrap();
    assert_eq!(reloaded.settings(), &custom_settings());
}

#[test]
fn empty_file_is_treated_as_corrupt_and_backed_up() {
    assert_corrupt_backup("corrupt-empty", b"");
}

#[test]
fn invalid_utf8_is_treated_as_corrupt_and_backed_up() {
    assert_corrupt_backup("corrupt-utf8", &[0xff, 0xfe, 0x80, 0x00]);
}

#[test]
fn utf8_bom_settings_file_loads_as_valid() {
    let temp = TempDir::new("utf8-bom");
    let path = temp.join("settings.json");
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(
        br#"{"schema_version":1,"ui":{"theme":"light","show_note_labels":false,"onboarding_completed":true}}"#,
    );
    fs::write(&path, bytes).unwrap();

    let store = SettingsStore::open(path.as_path()).unwrap();
    assert_eq!(store.outcome(), &LoadOutcome::Loaded);
    assert_eq!(store.settings().ui.theme, Theme::Light);
    assert!(!store.settings().ui.show_note_labels);
    assert!(store.settings().ui.onboarding_completed);
    assert!(!store.is_read_only());
    assert!(fs::read_dir(temp.path()).unwrap().all(|entry| !entry
        .unwrap()
        .file_name()
        .to_string_lossy()
        .starts_with("settings.corrupt-")));
}

#[test]
fn wrong_field_type_is_treated_as_corrupt_and_backed_up() {
    assert_corrupt_backup(
        "corrupt-type",
        br#"{"schema_version":1,"mix":{"master_db":"terlalu keras"}}"#,
    );
}

#[test]
fn repeated_corruption_produces_distinct_backups() {
    let temp = TempDir::new("corrupt-twice");
    let path = temp.join("settings.json");
    let first_bytes = b"{ rusak pertama";
    let second_bytes = b"{ rusak kedua";

    fs::write(&path, first_bytes).unwrap();
    let first_store = SettingsStore::open(path.as_path()).unwrap();
    let first_backup = backup_path(&first_store);
    assert_eq!(fs::read(&first_backup).unwrap(), first_bytes);

    fs::write(&path, second_bytes).unwrap();
    let second_store = SettingsStore::open(path.as_path()).unwrap();
    let second_backup = backup_path(&second_store);
    assert_eq!(fs::read(&second_backup).unwrap(), second_bytes);
    assert_ne!(first_backup, second_backup);

    let backups: Vec<String> = fs::read_dir(temp.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("settings.corrupt-") && name.ends_with(".json"))
        .collect();
    assert_eq!(backups.len(), 2);
}

#[test]
fn newer_schema_is_untouched_and_save_is_rejected() {
    let temp = TempDir::new("newer-schema");
    let path = temp.join("settings.json");
    let original = br#"{
  "schema_version": 2,
  "audio": {"mode": "baru"},
  "mix": [],
  "masa_depan": true
}"#
    .to_vec();
    fs::write(&path, &original).unwrap();

    let store = SettingsStore::open(path.as_path()).unwrap();
    assert_eq!(store.outcome(), &LoadOutcome::NewerSchema(2));
    assert!(store.is_read_only());
    assert_eq!(store.settings(), &Settings::default());
    assert!(matches!(
        store.read_only_reason(),
        Some(ReadOnlyReason::NewerSchema {
            found: 2,
            supported: 1
        })
    ));
    assert!(store.outcome().warning_message().is_some());

    let error = store.save(&custom_settings()).unwrap_err();
    assert!(matches!(
        error,
        StorageError::ReadOnly(_, ReadOnlyReason::NewerSchema { .. })
    ));
    assert!(error.to_string().contains("perbarui"));
    assert_eq!(fs::read(&path).unwrap(), original);

    let entries: Vec<_> = fs::read_dir(temp.path()).unwrap().collect();
    assert_eq!(entries.len(), 1);
}

#[test]
fn missing_fields_fall_back_per_field() {
    let temp = TempDir::new("missing-fields");
    let path = temp.join("settings.json");
    fs::write(
        &path,
        br#"{
  "schema_version": 1,
  "audio": {"buffer_frames": 512},
  "mix": {"reverb": 0.5},
  "input": {"velocity_curve": "hard"},
  "ui": {"theme": "dark"}
}"#,
    )
    .unwrap();
    let store = SettingsStore::open(path.as_path()).unwrap();
    assert_eq!(store.outcome(), &LoadOutcome::Loaded);
    assert_eq!(store.settings().audio.buffer_frames, 512);
    assert_eq!(store.settings().audio.output_device, None);
    assert_eq!(store.settings().audio.sample_rate, 48_000);
    assert_eq!(store.settings().mix.master_db, -6.0);
    assert_eq!(store.settings().mix.reverb, 0.5);
    assert_eq!(store.settings().input.velocity_curve, VelocityCurve::Hard);
    assert_eq!(store.settings().input.computer_velocity, 0.72);
    assert_eq!(store.settings().input.midi_device, None);
    assert_eq!(store.settings().ui.theme, Theme::Dark);
    assert!(store.settings().ui.show_note_labels);
    assert!(store.settings().ui.show_key_labels);
    assert!(!store.settings().ui.onboarding_completed);
    assert_eq!(store.settings().ui.active_note_set, "natural-14");
}

#[test]
fn empty_json_object_uses_all_defaults() {
    let temp = TempDir::new("empty-object");
    let path = temp.join("settings.json");
    fs::write(&path, b"{}").unwrap();
    let store = SettingsStore::open(path.as_path()).unwrap();
    assert_eq!(store.outcome(), &LoadOutcome::Loaded);
    assert_eq!(store.settings(), &Settings::default());
}

#[test]
fn unknown_fields_are_ignored() {
    let temp = TempDir::new("unknown-fields");
    let path = temp.join("settings.json");
    fs::write(
        &path,
        br#"{
  "schema_version": 1,
  "masa_depan": true,
  "audio": {"output_device": "Speakers", "buffer_frames": 256, "sample_rate": 48000, "kode": "x"},
  "mix": {"master_db": -9.0, "reverb": 0.25, "future": 1},
  "input": {"velocity_curve": "linear", "computer_velocity": 0.72, "midi_device": null},
  "ui": {"theme": "light", "show_note_labels": true, "show_key_labels": false, "onboarding_completed": true, "active_note_set": "x", "unknown": []}
}"#,
    )
    .unwrap();
    let store = SettingsStore::open(path.as_path()).unwrap();
    assert_eq!(store.outcome(), &LoadOutcome::Loaded);
    assert_eq!(
        store.settings().audio.output_device.as_deref(),
        Some("Speakers")
    );
    assert_eq!(store.settings().mix.master_db, -9.0);
    assert_eq!(store.settings().mix.reverb, 0.25);
    assert_eq!(store.settings().ui.theme, Theme::Light);
    assert!(!store.settings().ui.show_key_labels);
    assert!(store.settings().ui.onboarding_completed);
    assert_eq!(store.settings().ui.active_note_set, "x");
}

#[test]
fn load_clamps_out_of_range_values_and_buffer() {
    let temp = TempDir::new("clamp-load");
    let path = temp.join("settings.json");
    fs::write(
        &path,
        br#"{
  "schema_version": 1,
  "audio": {"buffer_frames": 1024},
  "mix": {"master_db": 5.0, "reverb": -3.0},
  "input": {"computer_velocity": 9.0}
}"#,
    )
    .unwrap();
    let store = SettingsStore::open(path.as_path()).unwrap();
    assert_eq!(store.outcome(), &LoadOutcome::Loaded);
    assert_eq!(store.settings().audio.buffer_frames, 256);
    assert_eq!(store.settings().mix.master_db, 0.0);
    assert_eq!(store.settings().mix.reverb, 0.0);
    assert_eq!(store.settings().input.computer_velocity, 1.0);
}

#[test]
fn save_normalizes_non_finite_and_range_values() {
    let temp = TempDir::new("normalize-save");
    let path = temp.join("settings.json");
    let store = SettingsStore::open(path.as_path()).unwrap();
    let mut settings = Settings::default();
    settings.audio.buffer_frames = 999;
    settings.mix.master_db = f32::NAN;
    settings.mix.reverb = f32::INFINITY;
    settings.input.computer_velocity = f32::NEG_INFINITY;
    store.save(&settings).unwrap();

    let loaded = SettingsStore::open(path.as_path()).unwrap();
    assert_eq!(loaded.settings().audio.buffer_frames, 256);
    assert_eq!(loaded.settings().mix.master_db, -6.0);
    assert_eq!(loaded.settings().mix.reverb, 0.18);
    assert_eq!(loaded.settings().input.computer_velocity, 0.72);

    let mut clamped = Settings::default();
    clamped.audio.buffer_frames = 64;
    clamped.mix.master_db = -120.0;
    clamped.mix.reverb = 2.0;
    clamped.input.computer_velocity = 0.0;
    store.save(&clamped).unwrap();
    let loaded = SettingsStore::open(path.as_path()).unwrap();
    assert_eq!(loaded.settings().audio.buffer_frames, 256);
    assert_eq!(loaded.settings().mix.master_db, -60.0);
    assert_eq!(loaded.settings().mix.reverb, 1.0);
    assert_eq!(loaded.settings().input.computer_velocity, 0.1);
}

#[test]
fn data_dirs_match_platform_rules() {
    let appdata = OsStr::new(r"C:\Users\Alice\AppData\Roaming");
    assert_eq!(
        resolve_data_dir(
            Platform::Windows,
            PathEnv {
                appdata: Some(appdata),
                ..Default::default()
            }
        )
        .unwrap(),
        PathBuf::from(appdata).join("Pino")
    );

    let home = OsStr::new("/Users/alice");
    assert_eq!(
        resolve_data_dir(
            Platform::MacOs,
            PathEnv {
                home: Some(home),
                ..Default::default()
            }
        )
        .unwrap(),
        PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("Pino")
    );

    let xdg = OsStr::new("/home/alice/data");
    assert_eq!(
        resolve_data_dir(
            Platform::Linux,
            PathEnv {
                xdg_data_home: Some(xdg),
                home: Some(home),
                ..Default::default()
            }
        )
        .unwrap(),
        PathBuf::from(xdg).join("pino")
    );
    assert_eq!(
        resolve_data_dir(
            Platform::Linux,
            PathEnv {
                xdg_data_home: None,
                home: Some(home),
                ..Default::default()
            }
        )
        .unwrap(),
        PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("pino")
    );
    let empty = OsStr::new("");
    assert_eq!(
        resolve_data_dir(
            Platform::Linux,
            PathEnv {
                xdg_data_home: Some(empty),
                home: Some(home),
                ..Default::default()
            }
        )
        .unwrap(),
        PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("pino")
    );
}

#[test]
fn missing_or_empty_env_is_error_not_cwd() {
    let empty = OsStr::new("");
    for env in [
        PathEnv::default(),
        PathEnv {
            appdata: Some(empty),
            ..Default::default()
        },
    ] {
        let error = resolve_data_dir(Platform::Windows, env).unwrap_err();
        assert!(error.to_string().contains("APPDATA"));
        assert!(error.to_string().contains("Atur"));
    }
    assert!(resolve_data_dir(Platform::MacOs, PathEnv::default()).is_err());
    assert!(resolve_data_dir(
        Platform::MacOs,
        PathEnv {
            home: Some(empty),
            ..Default::default()
        }
    )
    .is_err());
    assert!(resolve_data_dir(Platform::Linux, PathEnv::default()).is_err());
    assert!(resolve_data_dir(
        Platform::Linux,
        PathEnv {
            xdg_data_home: Some(empty),
            home: Some(empty),
            ..Default::default()
        }
    )
    .is_err());
}

#[test]
fn data_file_layout_is_separated() {
    let dir = Path::new("data");
    assert_eq!(settings_path(dir), dir.join("settings.json"));
    assert_eq!(notesets_path(dir), dir.join("notesets.json"));
    assert_eq!(logs_dir(dir), dir.join("logs"));
    assert_eq!(cache_dir(dir), dir.join("cache"));
}

#[test]
fn autosave_debounces_and_resets_on_new_change() {
    let start = Instant::now();
    let mut saver = AutoSave::new();
    assert!(!saver.is_dirty());
    assert!(!saver.should_save(start));
    assert!(!saver.wants_flush());

    saver.notify_change(start);
    assert!(saver.is_dirty());
    assert!(!saver.should_save(start));
    assert!(!saver.should_save(start + Duration::from_millis(499)));
    assert!(saver.wants_flush());

    let later = start + Duration::from_millis(300);
    saver.notify_change(later);
    assert!(!saver.should_save(start + Duration::from_millis(799)));
    assert!(saver.should_save(later + AUTOSAVE_DEBOUNCE));

    saver.mark_saved();
    assert!(!saver.is_dirty());
    assert!(!saver.should_save(later + AUTOSAVE_DEBOUNCE));
    assert!(!saver.wants_flush());
}

#[test]
fn autosave_keeps_dirty_after_failed_save_and_throttles_retry() {
    let start = Instant::now();
    let mut saver = AutoSave::new();
    saver.notify_change(start);
    let save_time = start + AUTOSAVE_DEBOUNCE;
    assert!(saver.should_save(save_time));
    saver.mark_save_failed(save_time);
    assert!(saver.is_dirty());
    assert!(!saver.should_save(save_time));
    assert!(!saver.should_save(save_time + Duration::from_millis(499)));
    assert!(saver.should_save(save_time + AUTOSAVE_RETRY_DELAY));

    let change_time = save_time + Duration::from_millis(600);
    saver.notify_change(change_time);
    assert!(!saver.should_save(change_time + Duration::from_millis(499)));
    assert!(saver.should_save(change_time + AUTOSAVE_DEBOUNCE));

    saver.mark_saved();
    assert!(!saver.is_dirty());
}

#[test]
fn reset_preferences_restores_listed_fields_and_keeps_notesets() {
    let temp = TempDir::new("reset");
    let path = temp.join("settings.json");
    let notesets = temp.join("notesets.json");
    let original_notesets = b"{\"schema_version\":1,\"note_sets\":[]}";
    fs::write(&notesets, original_notesets).unwrap();

    let mut settings = custom_settings();
    settings.reset_preferences();
    assert_eq!(settings.audio.output_device, None);
    assert_eq!(settings.audio.buffer_frames, 128);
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
    assert_eq!(settings.ui.active_note_set, "latihan");

    let store = SettingsStore::open(path.as_path()).unwrap();
    store.save(&settings).unwrap();
    assert_eq!(fs::read(&notesets).unwrap(), original_notesets);
    let reloaded = SettingsStore::open(path.as_path()).unwrap();
    assert_eq!(reloaded.settings(), &settings);
}

#[test]
fn failed_save_keeps_old_file_intact() {
    let temp = TempDir::new("write-fail");
    let path = temp.join("settings.json");
    let store = SettingsStore::open(path.as_path()).unwrap();
    let original = custom_settings();
    store.save(&original).unwrap();
    let before = fs::read(&path).unwrap();

    let tmp_dir = temp.join("settings.json.tmp");
    fs::create_dir(&tmp_dir).unwrap();
    let mut replacement = original.clone();
    replacement.mix.master_db = -1.0;
    let error = store.save(&replacement).unwrap_err();
    assert!(matches!(error, StorageError::Write(..)));
    assert!(error.to_string().contains("coba lagi"));
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(tmp_dir.exists());
    let reloaded = SettingsStore::open(path.as_path()).unwrap();
    assert_eq!(reloaded.settings(), &original);
}

#[test]
fn read_io_error_is_not_treated_as_corrupt() {
    let temp = TempDir::new("read-error");
    let path = temp.join("settings.json");
    fs::create_dir(&path).unwrap();
    let error = SettingsStore::open(path.as_path()).unwrap_err();
    assert!(matches!(error, StorageError::Read(..)));
    assert!(path.is_dir());
    let entries: Vec<_> = fs::read_dir(temp.path()).unwrap().collect();
    assert_eq!(entries.len(), 1);
}
