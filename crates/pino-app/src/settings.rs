//! Pengaturan aplikasi `pino-app`: memuat `SettingsStore`, menerapkan preferensi
//! UI, dan menyimpan lewat `AutoSave` di thread terpisah.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use pino_core::{Settings, Theme, VelocityCurve};
use pino_storage::{current_data_dir, settings_path, AutoSave, PathError, SettingsStore};
use pino_ui::{strings, SettingsControl, SoundPreferences, UiPreferences};

const FLUSH_TIMEOUT: Duration = Duration::from_millis(1000);

struct SaveRequest {
    seq: u64,
    settings: Settings,
}

struct SaveOutcome {
    seq: u64,
    result: Result<(), String>,
}

struct Writer {
    requests: Sender<SaveRequest>,
}

/// Implementasi [`SettingsControl`] dengan penyimpanan di thread terpisah.
pub struct AppSettings {
    settings: Settings,
    read_only: bool,
    notice: Option<String>,
    /// Pesan gagal simpan yang sudah ditampilkan, agar retry tidak memunculkannya lagi.
    save_failure: Option<String>,
    autosave: AutoSave,
    writer: Option<Writer>,
    outcomes: Option<Receiver<SaveOutcome>>,
    in_flight: bool,
    change_seq: u64,
}

impl AppSettings {
    /// Memuat pengaturan dari folder data OS; kegagalan menjadi notifikasi.
    pub fn open_default() -> Self {
        Self::from_data_dir(current_data_dir().map(|dir| settings_path(&dir)))
    }

    /// Nama perangkat MIDI tersimpan; `None` bila pengguna belum memilih.
    pub fn midi_device(&self) -> Option<String> {
        self.settings.input.midi_device.clone()
    }

    fn from_data_dir(result: Result<PathBuf, PathError>) -> Self {
        match result {
            Ok(path) => Self::open_path(path),
            Err(error) => Self::unavailable(error.to_string()),
        }
    }

    fn open_path(path: PathBuf) -> Self {
        match SettingsStore::open(&path) {
            Ok(store) => {
                let settings = store.settings().clone();
                let notice = store.outcome().warning_message();
                let read_only = store.is_read_only();
                let mut app = Self::with_settings(settings, notice, read_only);
                if !read_only {
                    app.start_writer(store);
                }
                app
            }
            Err(error) => Self::unavailable(error.to_string()),
        }
    }

    fn unavailable(message: String) -> Self {
        Self::with_settings(Settings::default(), Some(message), true)
    }

    fn with_settings(settings: Settings, notice: Option<String>, read_only: bool) -> Self {
        Self {
            settings,
            read_only,
            notice,
            save_failure: None,
            autosave: AutoSave::new(),
            writer: None,
            outcomes: None,
            in_flight: false,
            change_seq: 0,
        }
    }

    fn start_writer(&mut self, store: SettingsStore) {
        let (request_tx, request_rx) = mpsc::channel();
        let (outcome_tx, outcome_rx) = mpsc::channel();
        match thread::Builder::new()
            .name("pino-settings".to_string())
            .spawn(move || run_writer(store, request_rx, outcome_tx))
        {
            Ok(_) => {
                self.writer = Some(Writer {
                    requests: request_tx,
                });
                self.outcomes = Some(outcome_rx);
            }
            Err(_) => {
                self.read_only = true;
                self.notice = Some(strings::SETTINGS_WORKER_FAILED.to_string());
            }
        }
    }

    fn set_onboarding_completed_at(&mut self, completed: bool, now: Instant) {
        if self.settings.ui.onboarding_completed == completed {
            return;
        }
        self.settings.ui.onboarding_completed = completed;
        if self.read_only {
            return;
        }
        self.change_seq = self.change_seq.wrapping_add(1);
        self.autosave.notify_change(now);
    }

    fn update_settings(&mut self, update: impl FnOnce(&mut Settings)) {
        let before = self.settings.clone();
        update(&mut self.settings);
        self.settings.normalize();
        if self.settings != before && !self.read_only {
            self.change_seq = self.change_seq.wrapping_add(1);
            self.autosave.notify_change(Instant::now());
        }
    }

    fn start_save(&mut self, now: Instant) {
        let Some(writer) = &self.writer else {
            return;
        };
        let request = SaveRequest {
            seq: self.change_seq,
            settings: self.settings.clone(),
        };
        if writer.requests.send(request).is_ok() {
            self.in_flight = true;
        } else {
            self.read_only = true;
            self.writer = None;
            self.outcomes = None;
            self.notice = Some(strings::SETTINGS_WORKER_FAILED.to_string());
            self.autosave.mark_save_failed(now);
        }
    }

    fn handle_outcomes(&mut self, now: Instant) {
        let mut received = Vec::new();
        if let Some(rx) = &self.outcomes {
            loop {
                match rx.try_recv() {
                    Ok(outcome) => received.push(outcome),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        self.outcomes = None;
                        self.writer = None;
                        self.in_flight = false;
                        self.read_only = true;
                        self.notice = Some(strings::SETTINGS_WORKER_FAILED.to_string());
                        break;
                    }
                }
            }
        }
        for outcome in received {
            self.in_flight = false;
            match outcome.result {
                Ok(()) => {
                    if outcome.seq == self.change_seq {
                        self.autosave.mark_saved();
                    }
                    self.clear_save_failure();
                }
                Err(message) => {
                    self.report_save_failure(message);
                    self.autosave.mark_save_failed(now);
                }
            }
        }
    }

    /// Menampilkan kegagalan simpan sekali; retry berikutnya tetap diam sampai
    /// penyimpanan berhasil lagi.
    fn report_save_failure(&mut self, message: String) {
        if self.save_failure.is_none() {
            self.notice = Some(message.clone());
            self.save_failure = Some(message);
        }
    }

    /// Menutup notifikasi gagal simpan yang sudah tidak berlaku.
    fn clear_save_failure(&mut self) {
        if let Some(message) = self.save_failure.take() {
            if self.notice.as_ref() == Some(&message) {
                self.notice = None;
            }
        }
    }

    fn poll_at(&mut self, now: Instant) {
        self.handle_outcomes(now);
        if !self.read_only
            && self.writer.is_some()
            && !self.in_flight
            && self.autosave.should_save(now)
        {
            self.start_save(now);
        }
    }

    fn flush_until(&mut self, deadline: Instant) {
        if self.read_only || self.writer.is_none() {
            return;
        }
        let now = Instant::now();
        self.handle_outcomes(now);
        if self.read_only {
            return;
        }
        if self.autosave.wants_flush() && !self.in_flight {
            self.start_save(now);
        }
        while self.in_flight || self.autosave.wants_flush() {
            let now = Instant::now();
            if self.in_flight {
                let remaining = deadline.saturating_duration_since(now);
                if remaining.is_zero() {
                    break;
                }
                let Some(rx) = &self.outcomes else {
                    break;
                };
                match rx.recv_timeout(remaining) {
                    Ok(outcome) => {
                        self.in_flight = false;
                        match outcome.result {
                            Ok(()) => {
                                if outcome.seq == self.change_seq {
                                    self.autosave.mark_saved();
                                }
                            }
                            Err(message) => {
                                self.notice = Some(message);
                                self.autosave.mark_save_failed(now);
                                break;
                            }
                        }
                        if self.autosave.wants_flush() && !self.in_flight {
                            self.start_save(Instant::now());
                        }
                    }
                    Err(_) => {
                        self.in_flight = false;
                        break;
                    }
                }
            } else if self.autosave.wants_flush() {
                self.start_save(Instant::now());
                if !self.in_flight {
                    break;
                }
            } else {
                break;
            }
        }
    }
}

impl SettingsControl for AppSettings {
    fn preferences(&self) -> UiPreferences {
        UiPreferences {
            theme: self.settings.ui.theme,
            show_note_labels: self.settings.ui.show_note_labels,
            show_key_labels: self.settings.ui.show_key_labels,
            onboarding_completed: self.settings.ui.onboarding_completed,
        }
    }

    fn sound(&self) -> SoundPreferences {
        SoundPreferences {
            master_db: self.settings.mix.master_db,
            reverb: self.settings.mix.reverb,
            velocity_curve: self.settings.input.velocity_curve,
            computer_velocity: self.settings.input.computer_velocity,
        }
    }

    fn is_read_only(&self) -> bool {
        self.read_only
    }

    fn set_onboarding_completed(&mut self, completed: bool) {
        self.set_onboarding_completed_at(completed, Instant::now());
    }

    fn set_theme(&mut self, theme: Theme) {
        self.update_settings(|settings| settings.ui.theme = theme);
    }

    fn set_show_note_labels(&mut self, show: bool) {
        self.update_settings(|settings| settings.ui.show_note_labels = show);
    }

    fn set_show_key_labels(&mut self, show: bool) {
        self.update_settings(|settings| settings.ui.show_key_labels = show);
    }

    fn set_master_db(&mut self, db: f32) {
        self.update_settings(|settings| settings.mix.master_db = db);
    }

    fn set_reverb(&mut self, mix: f32) {
        self.update_settings(|settings| settings.mix.reverb = mix);
    }

    fn set_velocity_curve(&mut self, curve: VelocityCurve) {
        self.update_settings(|settings| settings.input.velocity_curve = curve);
    }

    fn set_computer_velocity(&mut self, velocity: f32) {
        self.update_settings(|settings| settings.input.computer_velocity = velocity);
    }

    fn midi_device(&self) -> Option<String> {
        self.settings.input.midi_device.clone()
    }

    fn set_midi_device(&mut self, device: Option<String>) {
        self.update_settings(|settings| settings.input.midi_device = device);
    }

    fn reset_preferences(&mut self) {
        let before = self.settings.clone();
        self.settings.reset_preferences();
        self.settings.normalize();
        if self.settings != before && !self.read_only {
            self.change_seq = self.change_seq.wrapping_add(1);
            self.autosave.notify_change(Instant::now());
        }
    }

    fn notice(&self) -> Option<String> {
        self.notice.clone()
    }

    fn dismiss_notice(&mut self) {
        self.notice = None;
    }

    fn poll(&mut self) {
        self.poll_at(Instant::now());
    }

    fn flush(&mut self) {
        self.flush_until(Instant::now() + FLUSH_TIMEOUT);
    }
}

fn run_writer(
    store: SettingsStore,
    requests: Receiver<SaveRequest>,
    outcomes: Sender<SaveOutcome>,
) {
    for request in requests {
        let result = store
            .save(&request.settings)
            .map_err(|error| error.to_string());
        if outcomes
            .send(SaveOutcome {
                seq: request.seq,
                result,
            })
            .is_err()
        {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::fs;
    use std::path::Path;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    use pino_storage::{resolve_data_dir, PathEnv, Platform};

    use super::*;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "pino-app-settings-{name}-{}-{nanos}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn missing_file_creates_nothing_without_changes() {
        let temp = TempDir::new("missing");
        let path = temp.path().join("settings.json");
        let mut settings = AppSettings::open_path(path.clone());
        assert_eq!(settings.notice(), None);
        assert_eq!(settings.preferences(), UiPreferences::default());
        assert_eq!(settings.midi_device(), None);
        settings.poll_at(Instant::now() + Duration::from_secs(2));
        settings.flush_until(Instant::now() + Duration::from_secs(2));
        assert!(!path.exists());
    }

    #[test]
    fn autosave_waits_debounce_then_flush_writes_temp_folder() {
        let temp = TempDir::new("autosave");
        let path = temp.path().join("settings.json");
        let mut settings = AppSettings::open_path(path.clone());
        let start = Instant::now();
        settings.set_onboarding_completed_at(true, start);
        assert!(settings.preferences().onboarding_completed);

        settings.poll_at(start + Duration::from_millis(499));
        assert!(!path.exists());
        settings.poll_at(start + Duration::from_millis(500));
        settings.flush_until(Instant::now() + Duration::from_secs(2));
        assert!(path.exists());
        let reloaded = SettingsStore::open(&path).unwrap();
        assert!(reloaded.settings().ui.onboarding_completed);
    }

    #[test]
    fn flush_saves_dirty_change_before_debounce_elapses() {
        let temp = TempDir::new("flush");
        let path = temp.path().join("settings.json");
        let mut settings = AppSettings::open_path(path.clone());
        settings.set_onboarding_completed_at(true, Instant::now());
        assert!(!path.exists());
        settings.flush_until(Instant::now() + Duration::from_secs(2));
        assert!(path.exists());
        let reloaded = SettingsStore::open(&path).unwrap();
        assert!(reloaded.settings().ui.onboarding_completed);
    }

    #[test]
    fn save_failure_notice_shows_once_until_a_save_succeeds() {
        let (tx, rx) = mpsc::channel();
        let mut settings = AppSettings::with_settings(Settings::default(), None, false);
        settings.outcomes = Some(rx);
        let finish = |settings: &mut AppSettings, result: Result<(), String>| {
            tx.send(SaveOutcome { seq: 0, result }).unwrap();
            settings.poll_at(Instant::now());
        };

        finish(&mut settings, Err("gagal 1".to_string()));
        assert_eq!(settings.notice().as_deref(), Some("gagal 1"));
        settings.dismiss_notice();
        finish(&mut settings, Err("gagal 2".to_string()));
        assert_eq!(settings.notice(), None);

        finish(&mut settings, Ok(()));
        finish(&mut settings, Err("gagal 3".to_string()));
        assert_eq!(settings.notice().as_deref(), Some("gagal 3"));
        finish(&mut settings, Ok(()));
        assert_eq!(settings.notice(), None);
    }

    #[test]
    fn read_only_newer_schema_is_never_written() {
        let temp = TempDir::new("readonly");
        let path = temp.path().join("settings.json");
        let original = b"{\n  \"schema_version\": 2,\n  \"masa_depan\": true\n}\n";
        fs::write(&path, original).unwrap();
        let mut settings = AppSettings::open_path(path.clone());
        assert!(settings.notice().is_some());
        assert!(settings.notice().unwrap().contains("lebih baru"));
        settings.set_onboarding_completed(true);
        assert!(settings.preferences().onboarding_completed);
        settings.poll_at(Instant::now() + Duration::from_secs(2));
        settings.flush_until(Instant::now() + Duration::from_secs(2));
        assert_eq!(fs::read(&path).unwrap(), original);
        let entries: Vec<_> = fs::read_dir(temp.path()).unwrap().collect();
        assert_eq!(entries.len(), 1);
    }

    #[test]
    fn corrupt_file_shows_one_dismissible_notice_and_defaults() {
        let temp = TempDir::new("corrupt");
        let path = temp.path().join("settings.json");
        fs::write(&path, b"{ rusak").unwrap();
        let mut settings = AppSettings::open_path(path.clone());
        assert_eq!(settings.preferences(), UiPreferences::default());
        let notice = settings.notice().expect("notifikasi rusak");
        assert!(notice.contains("rusak"));
        settings.dismiss_notice();
        assert_eq!(settings.notice(), None);
    }

    #[test]
    fn read_error_shows_notice_and_does_not_write() {
        let temp = TempDir::new("read-error");
        let path = temp.path().join("settings.json");
        fs::create_dir(&path).unwrap();
        let mut settings = AppSettings::open_path(path.clone());
        let notice = settings.notice().expect("notifikasi gagal baca");
        assert!(notice.contains("Gagal membaca"));
        assert_eq!(settings.preferences(), UiPreferences::default());
        settings.set_onboarding_completed(true);
        settings.flush_until(Instant::now() + Duration::from_secs(2));
        assert!(path.is_dir());
        assert!(fs::read_dir(temp.path()).unwrap().count() == 1);
    }

    #[test]
    fn empty_appdata_shows_notice_and_uses_defaults() {
        let error = resolve_data_dir(
            Platform::Windows,
            PathEnv {
                appdata: Some(OsStr::new("")),
                ..Default::default()
            },
        )
        .unwrap_err();
        let mut settings = AppSettings::from_data_dir(Err(error));
        assert_eq!(settings.preferences(), UiPreferences::default());
        let notice = settings.notice().expect("notifikasi APPDATA");
        assert!(notice.contains("APPDATA"));
        settings.set_onboarding_completed(true);
        settings.flush_until(Instant::now() + Duration::from_secs(2));
        assert!(settings.preferences().onboarding_completed);
    }

    #[test]
    fn panel_setters_mark_dirty_only_when_value_changes() {
        use pino_ui::SoundPreferences;

        let temp = TempDir::new("setters");
        let path = temp.path().join("settings.json");
        let mut settings = AppSettings::open_path(path.clone());
        assert_eq!(settings.sound(), SoundPreferences::default());
        let seq = settings.change_seq;

        settings.set_master_db(-6.0);
        settings.set_reverb(0.18);
        settings.set_velocity_curve(VelocityCurve::Linear);
        settings.set_computer_velocity(0.72);
        settings.set_theme(Theme::System);
        settings.set_show_note_labels(true);
        settings.set_show_key_labels(true);
        settings.set_midi_device(None);
        assert_eq!(
            settings.change_seq, seq,
            "nilai sama tidak boleh menandai kotor"
        );
        settings.poll_at(Instant::now() + Duration::from_secs(2));
        settings.flush_until(Instant::now() + Duration::from_secs(2));
        assert!(!path.exists());

        settings.set_master_db(-12.0);
        assert_eq!(settings.change_seq, seq + 1);
        settings.set_reverb(0.5);
        settings.set_velocity_curve(VelocityCurve::Hard);
        settings.set_computer_velocity(0.9);
        settings.set_theme(Theme::Dark);
        settings.set_show_note_labels(false);
        settings.set_show_key_labels(false);
        settings.set_midi_device(Some("Keystation 49".to_string()));
        assert_eq!(settings.sound().master_db, -12.0);
        assert_eq!(settings.sound().reverb, 0.5);
        assert_eq!(settings.sound().velocity_curve, VelocityCurve::Hard);
        assert_eq!(settings.sound().computer_velocity, 0.9);
        assert_eq!(settings.preferences().theme, Theme::Dark);
        assert!(!settings.preferences().show_note_labels);
        assert!(!settings.preferences().show_key_labels);
        settings.flush_until(Instant::now() + Duration::from_secs(2));
        let reloaded = SettingsStore::open(&path).unwrap();
        assert_eq!(reloaded.settings().mix.master_db, -12.0);
        assert_eq!(reloaded.settings().mix.reverb, 0.5);
        assert_eq!(
            reloaded.settings().input.velocity_curve,
            VelocityCurve::Hard
        );
        assert_eq!(reloaded.settings().input.computer_velocity, 0.9);
        assert_eq!(reloaded.settings().ui.theme, Theme::Dark);
        assert_eq!(
            reloaded.settings().input.midi_device.as_deref(),
            Some("Keystation 49")
        );

        // Nilai di luar rentang dinormalisasi dan diterima sebagai perubahan.
        settings.set_master_db(-999.0);
        assert_eq!(settings.sound().master_db, -60.0);
        settings.set_reverb(9.0);
        assert_eq!(settings.sound().reverb, 1.0);
        settings.set_computer_velocity(-1.0);
        assert_eq!(settings.sound().computer_velocity, 0.1);
    }

    #[test]
    fn reset_preferences_applies_defaults_keeps_onboarding_and_persists() {
        let temp = TempDir::new("reset");
        let path = temp.path().join("settings.json");
        let mut settings = AppSettings::open_path(path.clone());
        settings.set_onboarding_completed(true);
        settings.set_master_db(-20.0);
        settings.set_reverb(0.7);
        settings.set_velocity_curve(VelocityCurve::Hard);
        settings.set_computer_velocity(0.4);
        settings.set_theme(Theme::Dark);
        settings.set_show_note_labels(false);
        settings.flush_until(Instant::now() + Duration::from_secs(2));

        let seq = settings.change_seq;
        settings.reset_preferences();
        assert_eq!(settings.change_seq, seq + 1);
        assert_eq!(settings.sound(), SoundPreferences::default());
        assert_eq!(settings.preferences().theme, Theme::System);
        assert!(settings.preferences().onboarding_completed);
        assert!(!settings.preferences().show_note_labels);
        assert_eq!(settings.sound().velocity_curve, VelocityCurve::Linear);
        settings.flush_until(Instant::now() + Duration::from_secs(2));
        let reloaded = SettingsStore::open(&path).unwrap();
        assert_eq!(reloaded.settings().mix.master_db, -6.0);
        assert_eq!(reloaded.settings().mix.reverb, 0.18);
        assert_eq!(reloaded.settings().ui.theme, Theme::System);
        assert!(reloaded.settings().ui.onboarding_completed);
        assert!(!reloaded.settings().ui.show_note_labels);

        let seq = settings.change_seq;
        settings.reset_preferences();
        assert_eq!(
            settings.change_seq, seq,
            "reset tanpa perubahan tidak menandai kotor"
        );
    }

    #[test]
    fn midi_device_selection_autosaves_same_is_ignored_and_reset_clears() {
        let temp = TempDir::new("midi-device");
        let path = temp.path().join("settings.json");
        let mut settings = AppSettings::open_path(path.clone());
        assert_eq!(settings.midi_device(), None);
        let seq = settings.change_seq;
        settings.set_midi_device(Some("Keystation 49".to_string()));
        assert_eq!(settings.change_seq, seq + 1);
        assert_eq!(settings.midi_device().as_deref(), Some("Keystation 49"));
        settings.set_midi_device(Some("Keystation 49".to_string()));
        assert_eq!(settings.change_seq, seq + 1, "pilihan sama tidak kotor");
        settings.flush_until(Instant::now() + Duration::from_secs(2));
        let reloaded = SettingsStore::open(&path).unwrap();
        assert_eq!(
            reloaded.settings().input.midi_device.as_deref(),
            Some("Keystation 49")
        );

        settings.set_midi_device(None);
        assert_eq!(settings.change_seq, seq + 2);
        assert_eq!(settings.midi_device(), None);
        settings.flush_until(Instant::now() + Duration::from_secs(2));
        let reloaded = SettingsStore::open(&path).unwrap();
        assert_eq!(reloaded.settings().input.midi_device, None);

        settings.set_midi_device(Some("Roland".to_string()));
        settings.flush_until(Instant::now() + Duration::from_secs(2));
        let seq = settings.change_seq;
        settings.reset_preferences();
        assert_eq!(settings.change_seq, seq + 1);
        assert_eq!(settings.midi_device(), None);
        settings.flush_until(Instant::now() + Duration::from_secs(2));
        let reloaded = SettingsStore::open(&path).unwrap();
        assert_eq!(reloaded.settings().input.midi_device, None);
    }

    #[test]
    fn read_only_sound_controls_work_in_memory_without_writing() {
        let temp = TempDir::new("readonly-sound");
        let path = temp.path().join("settings.json");
        let original = b"{\n  \"schema_version\": 2\n}\n";
        fs::write(&path, original).unwrap();
        let mut settings = AppSettings::open_path(path.clone());
        assert!(settings.is_read_only());
        settings.set_master_db(-20.0);
        settings.set_reverb(0.5);
        settings.set_show_key_labels(false);
        settings.set_midi_device(Some("Keystation 49".to_string()));
        assert_eq!(settings.sound().master_db, -20.0);
        assert_eq!(settings.sound().reverb, 0.5);
        assert!(!settings.preferences().show_key_labels);
        assert_eq!(settings.midi_device().as_deref(), Some("Keystation 49"));
        settings.reset_preferences();
        assert_eq!(settings.sound(), SoundPreferences::default());
        assert_eq!(settings.preferences().theme, Theme::System);
        assert_eq!(settings.midi_device(), None);
        settings.poll_at(Instant::now() + Duration::from_secs(2));
        settings.flush_until(Instant::now() + Duration::from_secs(2));
        assert_eq!(fs::read(&path).unwrap(), original);
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
    }

    #[test]
    fn loaded_preferences_apply_theme_labels_and_onboarding() {
        let temp = TempDir::new("prefs");
        let path = temp.path().join("settings.json");
        fs::write(
            &path,
            br#"{
  "schema_version": 1,
  "ui": {
    "theme": "light",
    "show_note_labels": false,
    "show_key_labels": false,
    "onboarding_completed": true
  }
}"#,
        )
        .unwrap();
        let settings = AppSettings::open_path(path);
        assert_eq!(
            settings.preferences(),
            UiPreferences {
                theme: pino_core::Theme::Light,
                show_note_labels: false,
                show_key_labels: false,
                onboarding_completed: true,
            }
        );
        assert_eq!(settings.notice(), None);
    }
}
