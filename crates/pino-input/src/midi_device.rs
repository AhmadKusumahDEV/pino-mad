//! Pemilihan perangkat MIDI dan jadwal sambung ulang yang murni.
//!
//! Modul ini tidak mengenal midir, thread, atau audio. Pemanggil memberi daftar
//! nama port dan waktu; hasilnya indeks port terpilih dan langkah sambung ulang
//! yang deterministik sehingga dapat diuji tanpa perangkat nyata.

use std::time::{Duration, Instant};

/// Jeda antar percobaan sambung ulang setelah perangkat terputus.
pub const RECONNECT_INTERVAL: Duration = Duration::from_secs(2);
/// Batas total masa percobaan sambung ulang.
pub const RECONNECT_WINDOW: Duration = Duration::from_secs(30);

/// Informasi port MIDI input yang relevan untuk pemilihan berdasarkan nama.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MidiPortInfo {
    name: String,
}

impl MidiPortInfo {
    /// Membuat informasi port dari nama yang ditampilkan sistem.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }

    /// Nama port seperti yang dikenali pengguna dan midir.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Hasil pemilihan satu perangkat aktif dari daftar port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceSelection {
    /// Indeks port yang harus disambungkan.
    Selected(usize),
    /// Nama tersimpan tidak ditemukan; jangan memakai perangkat lain.
    PreferredMissing,
    /// Tidak ada port dan pengguna belum pernah memilih perangkat.
    NoDevices,
}

/// Memilih satu perangkat sesuai aturan FR-MIDI-002.
///
/// Nama tersimpan selalu diutamakan dan tidak pernah jatuh ke perangkat lain
/// bila hilang. Bila belum pernah memilih, port pertama dipakai. Nama kembar
/// dipilih yang pertama tanpa panic.
pub fn select_device(ports: &[MidiPortInfo], preferred: Option<&str>) -> DeviceSelection {
    match preferred {
        Some(name) => ports
            .iter()
            .position(|port| port.name == name)
            .map_or(DeviceSelection::PreferredMissing, DeviceSelection::Selected),
        None => {
            if ports.is_empty() {
                DeviceSelection::NoDevices
            } else {
                DeviceSelection::Selected(0)
            }
        }
    }
}

/// Langkah yang harus diambil pemanggil untuk jadwal sambung ulang.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReconnectAction {
    /// Belum waktunya memindai/menyambung ulang.
    Wait,
    /// Lakukan satu percobaan sambung ulang sekarang.
    Attempt,
    /// Jendela 30 detik sudah selesai; berhenti mencoba.
    Stopped,
}

/// Jadwal percobaan sambung ulang setiap 2 detik selama 30 detik.
#[derive(Clone, Debug)]
pub struct ReconnectSchedule {
    started_at: Instant,
    next_attempt_at: Instant,
    attempts: u32,
    stopped: bool,
}

impl ReconnectSchedule {
    /// Memulai jadwal saat perangkat terputus pada waktu `now`.
    pub fn new(now: Instant) -> Self {
        Self {
            started_at: now,
            next_attempt_at: now + RECONNECT_INTERVAL,
            attempts: 0,
            stopped: false,
        }
    }

    /// Jumlah percobaan yang sudah dijadwalkan.
    pub fn attempts(&self) -> u32 {
        self.attempts
    }

    /// Waktu percobaan berikutnya, atau `None` bila jadwal sudah berhenti.
    pub fn next_attempt_at(&self) -> Option<Instant> {
        if self.stopped {
            None
        } else {
            Some(self.next_attempt_at)
        }
    }

    /// `true` bila jadwal sudah berhenti dan tidak mencoba lagi.
    pub fn is_finished(&self) -> bool {
        self.stopped
    }

    /// Mengevaluasi jadwal pada waktu `now`; waktu selalu berasal dari pemanggil.
    pub fn poll(&mut self, now: Instant) -> ReconnectAction {
        if self.stopped {
            return ReconnectAction::Stopped;
        }
        let deadline = self.started_at + RECONNECT_WINDOW;
        if now > deadline {
            self.stopped = true;
            return ReconnectAction::Stopped;
        }
        if now < self.next_attempt_at {
            if now >= deadline {
                self.stopped = true;
                return ReconnectAction::Stopped;
            }
            return ReconnectAction::Wait;
        }
        if self.next_attempt_at > deadline {
            self.stopped = true;
            return ReconnectAction::Stopped;
        }
        self.attempts = self.attempts.saturating_add(1);
        self.next_attempt_at += RECONNECT_INTERVAL;
        while self.next_attempt_at <= now {
            self.next_attempt_at += RECONNECT_INTERVAL;
        }
        ReconnectAction::Attempt
    }
}
