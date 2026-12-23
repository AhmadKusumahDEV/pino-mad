//! Penyimpanan pengaturan Pino: path OS, tulis atomik, pemulihan, dan debounce.

pub mod autosave;
pub mod paths;
pub mod settings;

pub use autosave::{AutoSave, AUTOSAVE_DEBOUNCE, AUTOSAVE_RETRY_DELAY};
pub use paths::{
    cache_dir, current_data_dir, logs_dir, notesets_path, resolve_data_dir, settings_path, PathEnv,
    PathError, Platform,
};
pub use settings::{LoadOutcome, ReadOnlyReason, SettingsStore, StorageError};
