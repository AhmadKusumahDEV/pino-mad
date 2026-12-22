//! Katalog teks UI Pino berbahasa Indonesia (FR-APP-005).

/// Nama aplikasi.
pub const APP_NAME: &str = "Pino";

/// Status audio saat sample dan stream sedang dimuat.
pub const AUDIO_LOADING: &str = "Memuat";

/// Status audio saat stream berjalan.
pub const AUDIO_READY: &str = "Audio siap";

/// Label status saat audio gagal.
pub const AUDIO_FAILED: &str = "Masalah audio";

/// Pesan tindakan bila stream audio gagal saat berjalan.
pub const AUDIO_RUNTIME_ERROR: &str =
    "Audio berhenti karena gangguan perangkat. Periksa speaker atau headset, lalu jalankan ulang Pino.";

/// Pesan tindakan bila worker audio gagal dibuat.
pub const AUDIO_WORKER_FAILED: &str =
    "Gagal memulai proses audio. Tutup aplikasi lain yang memakai audio, lalu jalankan ulang Pino.";

/// Pesan tindakan bila folder assets tidak ditemukan.
pub const ASSETS_MISSING: &str =
    "Folder assets tidak ditemukan. Letakkan folder assets berisi manifest.json di folder yang sama dengan pino-app.exe, lalu jalankan ulang.";

/// Petunjuk pemakaian di footer layar utama.
pub const FOOTER_HINT: &str = "Tekan tuts atau gunakan keyboard komputer";

/// Pesan kegagalan membuka window saat startup.
pub const STARTUP_FAILED: &str = "Gagal membuka jendela Pino";

/// Label tombol keyboard komputer untuk Natural 14, urut C4–B5 (FR-KEY-003).
pub const KEY_LABELS: [&str; 14] = [
    "Z", "X", "C", "V", "B", "N", "M", "Q", "W", "E", "R", "T", "Y", "U",
];
