use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use pino_core::{Settings, SETTINGS_SCHEMA_VERSION};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("Gagal membaca file pengaturan di {}. Periksa izin akses folder pengaturan, lalu coba lagi. Detail: {}", .0.display(), .1)]
    Read(PathBuf, #[source] io::Error),
    #[error("Gagal menyimpan file pengaturan ke {}. Pastikan folder pengaturan dapat ditulis dan ruang disk cukup, lalu coba lagi. Detail: {}", .0.display(), .1)]
    Write(PathBuf, #[source] io::Error),
    #[error("Gagal mengubah pengaturan menjadi JSON. Periksa nilai pengaturan lalu coba lagi. Detail: {0}")]
    Serialize(#[source] serde_json::Error),
    #[error("Pengaturan di {} tidak disimpan karena {}.", .0.display(), .1)]
    ReadOnly(PathBuf, ReadOnlyReason),
}

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ReadOnlyReason {
    #[error("file dibuat oleh versi Pino yang lebih baru (schema_version {found}, yang didukung {supported}); perbarui Pino atau pindahkan file tersebut secara manual sebelum menyimpan")]
    NewerSchema { found: u64, supported: u32 },
    #[error("file pengaturan rusak tidak dapat dipindahkan ke {}; perbaiki izin folder pengaturan lalu mulai ulang Pino agar file tidak tertimpa", .backup.display())]
    CorruptFileKept { backup: PathBuf },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadOutcome {
    Loaded,
    Missing,
    CorruptBackedUp(PathBuf),
    CorruptNotBackedUp(PathBuf, String),
    NewerSchema(u64),
}

impl LoadOutcome {
    pub fn warning_message(&self) -> Option<String> {
        match self {
            Self::Loaded | Self::Missing => None,
            Self::CorruptBackedUp(backup_path) => Some(format!(
                "Pengaturan rusak dipindahkan ke {}. Pino memakai pengaturan bawaan; periksa kembali pengaturan Anda.",
                backup_path.display()
            )),
            Self::CorruptNotBackedUp(_, message) => Some(message.clone()),
            Self::NewerSchema(schema_version) => Some(format!(
                "Pengaturan dari versi Pino lebih baru (schema_version {schema_version}) tidak diubah dan penyimpanan dinonaktifkan; perbarui Pino untuk mengubah pengaturan."
            )),
        }
    }
}

#[derive(Debug)]
pub struct SettingsStore {
    path: PathBuf,
    read_only: Option<ReadOnlyReason>,
    settings: Settings,
    outcome: LoadOutcome,
}

impl SettingsStore {
    fn new(
        path: PathBuf,
        read_only: Option<ReadOnlyReason>,
        settings: Settings,
        outcome: LoadOutcome,
    ) -> Self {
        Self {
            path,
            read_only,
            settings,
            outcome,
        }
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let path = path.as_ref().to_path_buf();
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(source) if source.kind() == io::ErrorKind::NotFound => {
                return Ok(Self::new(
                    path,
                    None,
                    Settings::default(),
                    LoadOutcome::Missing,
                ));
            }
            Err(source) => return Err(StorageError::Read(path, source)),
        };
        match classify(&bytes) {
            ParsedFile::Valid(settings) => Ok(Self::new(path, None, settings, LoadOutcome::Loaded)),
            ParsedFile::NewerSchema(schema_version) => Ok(Self::new(
                path,
                Some(ReadOnlyReason::NewerSchema {
                    found: schema_version,
                    supported: SETTINGS_SCHEMA_VERSION,
                }),
                Settings::default(),
                LoadOutcome::NewerSchema(schema_version),
            )),
            ParsedFile::Corrupt => {
                let millis = now_millis();
                let backup = unique_backup_path(&path, millis);
                Ok(corrupt_store(path, backup, millis))
            }
        }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn outcome(&self) -> &LoadOutcome {
        &self.outcome
    }

    pub fn is_read_only(&self) -> bool {
        self.read_only.is_some()
    }

    pub fn read_only_reason(&self) -> Option<&ReadOnlyReason> {
        self.read_only.as_ref()
    }

    pub fn save(&self, settings: &Settings) -> Result<(), StorageError> {
        if let Some(reason) = &self.read_only {
            return Err(StorageError::ReadOnly(self.path.clone(), reason.clone()));
        }
        save_settings_atomic(&self.path, settings)
    }
}

enum ParsedFile {
    Valid(Settings),
    NewerSchema(u64),
    Corrupt,
}

fn classify(bytes: &[u8]) -> ParsedFile {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let Ok(text) = std::str::from_utf8(bytes) else {
        return ParsedFile::Corrupt;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return ParsedFile::Corrupt;
    };
    let Some(object) = value.as_object() else {
        return ParsedFile::Corrupt;
    };
    let version = match object.get("schema_version") {
        Some(raw) => match raw.as_u64() {
            Some(version) => version,
            None => return ParsedFile::Corrupt,
        },
        None => u64::from(SETTINGS_SCHEMA_VERSION),
    };
    if version > u64::from(SETTINGS_SCHEMA_VERSION) {
        return ParsedFile::NewerSchema(version);
    }
    if version != u64::from(SETTINGS_SCHEMA_VERSION) {
        return ParsedFile::Corrupt;
    }
    match serde_json::from_value::<Settings>(value) {
        Ok(mut settings) => {
            settings.normalize();
            ParsedFile::Valid(settings)
        }
        Err(_) => ParsedFile::Corrupt,
    }
}

fn save_settings_atomic(path: &Path, settings: &Settings) -> Result<(), StorageError> {
    let mut normalized = settings.clone();
    normalized.schema_version = SETTINGS_SCHEMA_VERSION;
    normalized.normalize();
    let mut json = serde_json::to_string_pretty(&normalized).map_err(StorageError::Serialize)?;
    json.push('\n');
    write_atomic(path, json.as_bytes())
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), StorageError> {
    let parent = parent_dir(path);
    fs::create_dir_all(parent).map_err(|source| write_error(path, source))?;
    let tmp_path = tmp_path_for(path);
    let write_result = (|| -> io::Result<()> {
        let mut file = File::create(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()
    })();
    if let Err(source) = write_result.and_then(|()| fs::rename(&tmp_path, path)) {
        let _ = fs::remove_file(&tmp_path);
        return Err(write_error(path, source));
    }
    if let Ok(directory) = File::open(parent) {
        let _ = directory.sync_all();
    }
    Ok(())
}

fn write_error(path: &Path, source: io::Error) -> StorageError {
    StorageError::Write(path.to_path_buf(), source)
}

fn tmp_path_for(path: &Path) -> PathBuf {
    let mut tmp_name = path.as_os_str().to_os_string();
    tmp_name.push(".tmp");
    PathBuf::from(tmp_name)
}

fn parent_dir(path: &Path) -> &Path {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0)
}

fn corrupt_store(path: PathBuf, backup: Result<PathBuf, io::Error>, millis: u128) -> SettingsStore {
    let (backup_path, error) = match backup {
        Ok(backup_path) => match fs::rename(&path, &backup_path) {
            Ok(()) => {
                return SettingsStore::new(
                    path,
                    None,
                    Settings::default(),
                    LoadOutcome::CorruptBackedUp(backup_path),
                )
            }
            Err(error) => (backup_path, error),
        },
        Err(error) => (backup_path_for(&path, millis, 0), error),
    };
    let message = format!(
        "File pengaturan rusak tidak dapat dipindahkan: {error}. Periksa izin folder pengaturan lalu mulai ulang Pino; file lama tidak akan ditimpa."
    );
    SettingsStore::new(
        path,
        Some(ReadOnlyReason::CorruptFileKept {
            backup: backup_path.clone(),
        }),
        Settings::default(),
        LoadOutcome::CorruptNotBackedUp(backup_path, message),
    )
}

const MAX_BACKUP_ATTEMPTS: u64 = 64;

fn unique_backup_path(path: &Path, millis: u128) -> Result<PathBuf, io::Error> {
    unique_backup_path_with(path, millis, path_absent)
}

fn unique_backup_path_with<F>(
    path: &Path,
    millis: u128,
    mut path_absent: F,
) -> Result<PathBuf, io::Error>
where
    F: FnMut(&Path) -> Result<bool, io::Error>,
{
    let mut last_error = None;
    for suffix in 0..MAX_BACKUP_ATTEMPTS {
        let candidate = backup_path_for(path, millis, suffix);
        match path_absent(&candidate) {
            Ok(true) => return Ok(candidate),
            Ok(false) => {}
            Err(error) => last_error = Some(error),
        }
    }
    Err(last_error.unwrap_or_else(|| {
        io::Error::new(
            io::ErrorKind::AlreadyExists,
            "tidak ada nama backup unik yang tersedia",
        )
    }))
}

fn backup_path_for(path: &Path, millis: u128, suffix: u64) -> PathBuf {
    let parent = parent_dir(path);
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("settings");
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("json");
    let name = if suffix == 0 {
        format!("{stem}.corrupt-{millis}.{extension}")
    } else {
        format!("{stem}.corrupt-{millis}-{suffix}.{extension}")
    };
    parent.join(name)
}

fn path_absent(path: &Path) -> Result<bool, io::Error> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(false),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(true),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "pino-storage-unit-{}-{}-{}",
                std::process::id(),
                now_millis(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn backup_path_never_reuses_existing_name() {
        let temp = TempDir::new();
        let settings_path = temp.0.join("settings.json");
        let first = unique_backup_path(&settings_path, 123_456).unwrap();
        fs::write(&first, b"lama").unwrap();
        let second = unique_backup_path(&settings_path, 123_456).unwrap();
        assert_ne!(first, second);
        assert_eq!(fs::read(&first).unwrap(), b"lama");
    }

    #[test]
    fn backup_path_lookup_is_bounded_when_metadata_fails() {
        let settings_path = Path::new("settings.json");
        let mut attempts = 0u64;
        let result = unique_backup_path_with(settings_path, 42, |_| {
            attempts += 1;
            Err(io::Error::new(io::ErrorKind::PermissionDenied, "ditolak"))
        });
        assert!(result.is_err());
        assert_eq!(attempts, MAX_BACKUP_ATTEMPTS);
    }

    #[test]
    fn corrupt_file_without_backup_name_falls_back_to_read_only() {
        let temp = TempDir::new();
        let settings_path = temp.0.join("settings.json");
        fs::write(&settings_path, b"{rusak").unwrap();

        let store = corrupt_store(
            settings_path.clone(),
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "metadata gagal",
            )),
            99,
        );
        assert!(matches!(
            store.outcome(),
            LoadOutcome::CorruptNotBackedUp(_, message)
                if message.contains("metadata gagal") && message.contains("mulai ulang")
        ));
        assert!(store.is_read_only());
        assert_eq!(store.settings(), &Settings::default());
        assert_eq!(fs::read(&settings_path).unwrap(), b"{rusak");
        assert!(matches!(
            store.save(&Settings::default()),
            Err(StorageError::ReadOnly(..))
        ));
    }

    #[test]
    fn corrupt_rename_error_enforces_read_only_store() {
        let temp = TempDir::new();
        let settings_path = temp.0.join("settings.json");
        let backup = temp.0.join("settings.corrupt-1.json");
        fs::write(&settings_path, b"{rusak").unwrap();

        let store = SettingsStore::new(
            settings_path.clone(),
            Some(ReadOnlyReason::CorruptFileKept {
                backup: backup.clone(),
            }),
            Settings::default(),
            LoadOutcome::CorruptNotBackedUp(backup, "gagal memindahkan".into()),
        );

        let error = store.save(&Settings::default()).unwrap_err();
        assert!(matches!(
            error,
            StorageError::ReadOnly(_, ReadOnlyReason::CorruptFileKept { .. })
        ));
        assert_eq!(fs::read(&settings_path).unwrap(), b"{rusak");
    }
}
