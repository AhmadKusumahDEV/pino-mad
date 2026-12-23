//! Katalog teks UI Pino berbahasa Indonesia (FR-APP-005).

/// Nama aplikasi.
pub const APP_NAME: &str = "Pino";

/// Status audio saat sample dan stream sedang dimuat.
pub const AUDIO_LOADING: &str = "Memuat";

/// Status audio saat stream berjalan.
pub const AUDIO_READY: &str = "Audio siap";

/// Status audio saat stream berjalan dengan buffer fallback atau sample rate berbeda.
pub const AUDIO_LIMITED: &str = "Audio terbatas";

/// Label status saat audio gagal.
pub const AUDIO_FAILED: &str = "Masalah audio";

/// Pesan tindakan bila stream audio gagal saat berjalan.
pub const AUDIO_RUNTIME_ERROR: &str =
    "Audio berhenti karena gangguan perangkat. Periksa speaker atau headset, lalu tekan Coba lagi.";

/// Pesan tindakan bila worker audio gagal dibuat.
pub const AUDIO_WORKER_FAILED: &str =
    "Gagal memulai proses audio. Tutup aplikasi lain yang memakai audio, lalu tekan Coba lagi.";

/// Pesan tindakan bila folder assets tidak ditemukan.
pub const ASSETS_MISSING: &str =
    "Folder assets tidak ditemukan. Letakkan folder assets berisi manifest.json di folder yang sama dengan pino-app.exe, lalu jalankan ulang atau tekan Coba lagi.";

/// Petunjuk pemakaian di footer layar utama.
pub const FOOTER_HINT: &str = "Tekan tuts atau gunakan keyboard komputer";

/// Pesan kegagalan membuka window saat startup.
pub const STARTUP_FAILED: &str = "Gagal membuka jendela Pino";

/// Label tombol keyboard komputer untuk Natural 14, urut C4–B5 (FR-KEY-003).
pub const KEY_LABELS: [&str; 14] = [
    "Z", "X", "C", "V", "B", "N", "M", "Q", "W", "E", "R", "T", "Y", "U",
];

/// Tombol kecil bantuan di top bar.
pub const HELP_BUTTON: &str = "Bantuan";

/// Tombol aksi pada banner error audio.
pub const RETRY_BUTTON: &str = "Coba lagi";

/// Tombol menutup notifikasi pengaturan.
pub const DISMISS_BUTTON: &str = "Tutup";

/// Judul singkat kartu onboarding.
pub const ONBOARDING_TITLE: &str = "Selamat datang di Pino";

/// Tiga poin onboarding persis docs/02 §3.3.
pub const ONBOARDING_POINTS: [&str; 3] = [
    "Mainkan 14 nada favorit dengan klik atau keyboard.",
    "Z–M untuk oktaf bawah, Q–U untuk oktaf atas.",
    "Hubungkan keyboard MIDI kapan saja.",
];

/// Tombol utama kartu onboarding.
pub const ONBOARDING_START_BUTTON: &str = "Mulai bermain";

/// Notifikasi bila thread penyimpanan pengaturan gagal dibuat.
pub const SETTINGS_WORKER_FAILED: &str =
    "Gagal memulai proses penyimpanan pengaturan. Perubahan hanya berlaku selama Pino berjalan.";
