use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Windows,
    MacOs,
    Linux,
}

#[cfg(target_os = "windows")]
const CURRENT_PLATFORM: Platform = Platform::Windows;
#[cfg(target_os = "macos")]
const CURRENT_PLATFORM: Platform = Platform::MacOs;
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
const CURRENT_PLATFORM: Platform = Platform::Linux;

impl Platform {
    pub fn current() -> Self {
        CURRENT_PLATFORM
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PathEnv<'a> {
    pub appdata: Option<&'a OsStr>,
    pub home: Option<&'a OsStr>,
    pub xdg_data_home: Option<&'a OsStr>,
}

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum PathError {
    #[error("Variabel lingkungan {name} tidak diatur atau kosong sehingga folder data Pino tidak dapat ditentukan. Atur {name} lalu jalankan ulang Pino.")]
    MissingEnv { name: &'static str },
    #[error("Variabel lingkungan XDG_DATA_HOME dan HOME tidak diatur atau kosong sehingga folder data Pino tidak dapat ditentukan. Atur salah satu lalu jalankan ulang Pino.")]
    MissingLinuxEnv,
}

pub fn resolve_data_dir(platform: Platform, env: PathEnv<'_>) -> Result<PathBuf, PathError> {
    match platform {
        Platform::Windows => {
            let appdata =
                non_empty(env.appdata).ok_or(PathError::MissingEnv { name: "APPDATA" })?;
            Ok(PathBuf::from(appdata).join("Pino"))
        }
        Platform::MacOs => {
            let home = non_empty(env.home).ok_or(PathError::MissingEnv { name: "HOME" })?;
            Ok(PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("Pino"))
        }
        Platform::Linux => {
            if let Some(xdg) = non_empty(env.xdg_data_home) {
                Ok(PathBuf::from(xdg).join("pino"))
            } else if let Some(home) = non_empty(env.home) {
                Ok(PathBuf::from(home)
                    .join(".local")
                    .join("share")
                    .join("pino"))
            } else {
                Err(PathError::MissingLinuxEnv)
            }
        }
    }
}

pub fn current_data_dir() -> Result<PathBuf, PathError> {
    let appdata = std::env::var_os("APPDATA");
    let home = std::env::var_os("HOME");
    let xdg_data_home = std::env::var_os("XDG_DATA_HOME");
    resolve_data_dir(
        Platform::current(),
        PathEnv {
            appdata: appdata.as_deref(),
            home: home.as_deref(),
            xdg_data_home: xdg_data_home.as_deref(),
        },
    )
}

pub fn settings_path(data_dir: &Path) -> PathBuf {
    data_dir.join("settings.json")
}

pub fn notesets_path(data_dir: &Path) -> PathBuf {
    data_dir.join("notesets.json")
}

pub fn logs_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("logs")
}

pub fn cache_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("cache")
}

fn non_empty(value: Option<&OsStr>) -> Option<&OsStr> {
    value.filter(|value| !value.is_empty())
}
