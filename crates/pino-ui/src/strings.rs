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
pub const FOOTER_HINT: &str =
    "Tekan tuts atau gunakan keyboard komputer — tahan Spasi untuk sustain";

/// Keterangan footer saat sustain sedang aktif.
pub const FOOTER_SUSTAIN_ACTIVE: &str = "Sustain aktif — lepaskan Spasi untuk mematikan sustain";

/// Keterangan footer saat sustain aktif hanya dari pedal MIDI.
pub const FOOTER_SUSTAIN_MIDI_ACTIVE: &str =
    "Sustain aktif — lepaskan pedal untuk mematikan sustain";

/// Keterangan footer saat sustain aktif dari Spasi dan pedal MIDI sekaligus.
pub const FOOTER_SUSTAIN_BOTH_ACTIVE: &str =
    "Sustain aktif — lepaskan Spasi dan pedal untuk mematikan sustain";

/// Keterangan footer saat perangkat MIDI terputus setelah terhubung.
pub const FOOTER_MIDI_DISCONNECTED: &str = "MIDI terputus";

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

/// Tombol panel pengaturan di top bar.
pub const SETTINGS_BUTTON: &str = "Pengaturan";

/// Judul panel pengaturan.
pub const SETTINGS_TITLE: &str = "Pengaturan";

/// Judul grup suara di panel pengaturan.
pub const SETTINGS_GROUP_SOUND: &str = "Suara";

/// Judul grup tampilan di panel pengaturan.
pub const SETTINGS_GROUP_APPEARANCE: &str = "Tampilan";

/// Judul grup MIDI di panel pengaturan.
pub const SETTINGS_GROUP_MIDI: &str = "MIDI";

/// Judul grup tentang di panel pengaturan.
pub const SETTINGS_GROUP_ABOUT: &str = "Tentang";

/// Label slider volume utama.
pub const SETTINGS_VOLUME_LABEL: &str = "Volume";

/// Label slider reverb.
pub const SETTINGS_REVERB_LABEL: &str = "Reverb";

/// Label pilihan kurva velocity.
pub const SETTINGS_CURVE_LABEL: &str = "Kurva velocity";

/// Nama kurva velocity lembut.
pub const SETTINGS_CURVE_SOFT: &str = "Lembut";

/// Penjelasan awam kurva velocity lembut.
pub const SETTINGS_CURVE_SOFT_DESC: &str = "Nada pelan terdengar lebih kuat.";

/// Nama kurva velocity linear.
pub const SETTINGS_CURVE_LINEAR: &str = "Linear";

/// Penjelasan awam kurva velocity linear.
pub const SETTINGS_CURVE_LINEAR_DESC: &str = "Kekuatan nada mengikuti tekanan.";

/// Nama kurva velocity keras.
pub const SETTINGS_CURVE_HARD: &str = "Keras";

/// Penjelasan awam kurva velocity keras.
pub const SETTINGS_CURVE_HARD_DESC: &str = "Nada pelan terdengar lebih lembut.";

/// Label slider kekuatan tekan.
pub const SETTINGS_PRESS_STRENGTH_LABEL: &str = "Kekuatan tekan";

/// Keterangan sumber kekuatan tekan.
pub const SETTINGS_PRESS_STRENGTH_DESC: &str = "Untuk mouse dan keyboard komputer.";

/// Label pilihan tema.
pub const SETTINGS_THEME_LABEL: &str = "Tema";

/// Pilihan tema mengikuti sistem.
pub const SETTINGS_THEME_SYSTEM: &str = "Ikuti sistem";

/// Pilihan tema terang.
pub const SETTINGS_THEME_LIGHT: &str = "Terang";

/// Pilihan tema gelap.
pub const SETTINGS_THEME_DARK: &str = "Gelap";

/// Label saklar label nada.
pub const SETTINGS_NOTE_LABELS: &str = "Label nada";

/// Label saklar label tombol keyboard komputer.
pub const SETTINGS_KEY_LABELS: &str = "Label tombol";

/// Label daftar pilihan perangkat MIDI.
pub const SETTINGS_MIDI_DEVICE_LABEL: &str = "Perangkat";

/// Awalan status saat perangkat MIDI terhubung.
pub const SETTINGS_MIDI_CONNECTED_PREFIX: &str = "Terhubung ke ";

/// Status saat sambungan MIDI terputus dan masih dijadwalkan mencoba lagi.
pub const SETTINGS_MIDI_RECONNECTING: &str = "Terputus dan sedang mencoba menyambung ulang";

/// Status saat sambungan MIDI terputus dan percobaan ulang sudah berhenti.
pub const SETTINGS_MIDI_STOPPED: &str = "Terputus dan sudah berhenti mencoba";

/// Status saat port MIDI gagal dibuka (mis. dipakai aplikasi lain).
pub const SETTINGS_MIDI_OPEN_FAILED: &str = "Tidak bisa membuka perangkat MIDI";

/// Tindakan saat port MIDI gagal dibuka.
pub const SETTINGS_MIDI_OPEN_FAILED_ACTION: &str =
    "Tutup aplikasi lain yang memakai perangkat MIDI ini, lalu tekan Pindai ulang.";

/// Status saat belum ada perangkat MIDI.
pub const SETTINGS_MIDI_NO_DEVICE: &str = "Belum ada perangkat MIDI";

/// Petunjuk saat belum ada perangkat MIDI.
pub const SETTINGS_MIDI_NO_DEVICE_HINT: &str =
    "Colokkan keyboard MIDI lewat USB, lalu tekan Pindai ulang.";

/// Pilihan perangkat MIDI otomatis.
pub const SETTINGS_MIDI_AUTO: &str = "Otomatis (perangkat pertama)";

/// Keterangan pilihan tersimpan yang sedang tidak terlihat.
pub const SETTINGS_MIDI_NOT_CONNECTED: &str = "Tidak terhubung";

/// Tombol pindai ulang perangkat MIDI.
pub const SETTINGS_MIDI_RESCAN_BUTTON: &str = "Pindai ulang";

/// Catatan cakupan nada MIDI di panel.
pub const SETTINGS_MIDI_NOTE: &str =
    "Pino memainkan 14 nada putih C4–B5. Tuts lain di keyboard MIDI diabaikan.";

/// Label baris versi aplikasi.
pub const SETTINGS_VERSION_LABEL: &str = "Versi";

/// Label baris sumber sample.
pub const SETTINGS_SAMPLE_LABEL: &str = "Sample";

/// Nama sample pack yang dipakai.
pub const SETTINGS_SAMPLE_NAME: &str = "VCSL Grand Piano, Steinway B (Joachim's Piano)";

/// Kredit pembuat dan lisensi sample.
pub const SETTINGS_SAMPLE_CREDIT: &str = "Versilian Studios LLC — CC0-1.0";

/// Sumber repositori sample.
pub const SETTINGS_SAMPLE_SOURCE: &str = "Sumber: github.com/sgossner/VCSL";

/// Tombol reset pengaturan.
pub const SETTINGS_RESET_BUTTON: &str = "Reset pengaturan";

/// Teks konfirmasi reset dua langkah.
pub const SETTINGS_RESET_CONFIRM: &str =
    "Yakin reset pengaturan? Volume, reverb, velocity, tema, dan perangkat MIDI kembali ke bawaan.";

/// Tombol konfirmasi reset.
pub const SETTINGS_RESET_CONFIRM_BUTTON: &str = "Ya, reset";

/// Tombol batal reset.
pub const SETTINGS_RESET_CANCEL_BUTTON: &str = "Batal";

/// Keterangan mode read-only di panel pengaturan.
pub const SETTINGS_READ_ONLY_NOTE: &str =
    "Penyimpanan dinonaktifkan. Perubahan hanya berlaku selama Pino berjalan.";

/// Nilai volume saat dibisukan (-60 dB).
pub const MUTE_LABEL: &str = "Bisu";

/// Akhiran satuan desibel pada nilai volume.
pub const DB_SUFFIX: &str = " dB";

/// Akhiran satuan persen pada nilai reverb dan kekuatan tekan.
pub const PERCENT_SUFFIX: &str = "%";
