//! Pencarian manifest sample dengan urutan yang dapat diuji tanpa filesystem.

use std::path::{Path, PathBuf};

use pino_ui::strings;

/// Nama folder assets.
pub const ASSETS_DIR_NAME: &str = "assets";
/// Nama file manifest sample.
pub const MANIFEST_FILE_NAME: &str = "manifest.json";

/// Memilih manifest dengan urutan: `assets/` di sebelah exe, lalu `assets/`
/// di root source untuk development.
///
/// `exists` adalah predicate murni agar urutan pencarian dapat diuji tanpa
/// menyentuh disk.
pub fn select_manifest<F>(exe_dir: &Path, source_root: &Path, exists: F) -> Option<PathBuf>
where
    F: Fn(&Path) -> bool,
{
    let candidates = [
        exe_dir.join(ASSETS_DIR_NAME).join(MANIFEST_FILE_NAME),
        source_root.join(ASSETS_DIR_NAME).join(MANIFEST_FILE_NAME),
    ];
    candidates.into_iter().find(|path| exists(path))
}

/// Mencari manifest di filesystem dengan urutan yang sama seperti
/// [`select_manifest`].
pub fn find_manifest(exe_dir: &Path, source_root: &Path) -> Option<PathBuf> {
    select_manifest(exe_dir, source_root, |path| path.is_file())
}

/// Manifest untuk proses yang sedang berjalan.
///
/// Folder exe dicoba lebih dulu (exe hasil packaging/zip CI), lalu root source
/// (`CARGO_MANIFEST_DIR/../..`) untuk pengembangan.
pub fn runtime_manifest() -> Result<PathBuf, String> {
    let source_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf));
    exe_dir
        .and_then(|dir| find_manifest(&dir, &source_root))
        .ok_or_else(|| strings::ASSETS_MISSING.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn assets_selects_folder_next_to_exe_before_source() {
        let exe_dir = Path::new("D:/pino-dist");
        let source_root = Path::new("D:/pinoapp");
        let exe_manifest = exe_dir.join("assets").join("manifest.json");
        let source_manifest = source_root.join("assets").join("manifest.json");

        let chosen = select_manifest(exe_dir, source_root, |path| {
            path == exe_manifest || path == source_manifest
        });
        assert_eq!(chosen, Some(exe_manifest));
    }

    #[test]
    fn assets_falls_back_to_source_folder_for_development() {
        let exe_dir = Path::new("D:/pinoapp/target/debug");
        let source_root = Path::new("D:/pinoapp");
        let source_manifest = source_root.join("assets").join("manifest.json");

        let chosen = select_manifest(exe_dir, source_root, |path| path == source_manifest);
        assert_eq!(chosen, Some(source_manifest));
    }

    #[test]
    fn assets_checks_exe_folder_first_and_source_second() {
        let exe_dir = Path::new("D:/pino-dist");
        let source_root = Path::new("D:/pinoapp");
        let checked = RefCell::new(Vec::new());

        let chosen = select_manifest(exe_dir, source_root, |path| {
            checked.borrow_mut().push(path.to_path_buf());
            false
        });

        assert_eq!(chosen, None);
        assert_eq!(
            *checked.borrow(),
            vec![
                exe_dir.join("assets").join("manifest.json"),
                source_root.join("assets").join("manifest.json"),
            ]
        );
    }

    #[test]
    fn assets_missing_message_names_action() {
        assert!(strings::ASSETS_MISSING.contains("assets"));
        assert!(strings::ASSETS_MISSING.contains("pino-app.exe"));
        assert!(strings::ASSETS_MISSING.contains("jalankan ulang"));
    }
}
