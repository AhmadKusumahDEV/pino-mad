//! Host audio Pino: jembatan `pino-audio::Engine` ke perangkat output lewat cpal.
//!
//! Callback realtime-safe: tanpa alokasi, lock, I/O, logging, `unwrap`/`expect`, atau `clone`.
//! Antrean perintah memakai rtrb SPSC kapasitas tetap; snapshot memakai atomik.

use std::path::Path;

pub mod command;
pub mod config;
pub mod cpal_host;
pub mod render;
pub mod snapshot;

pub use command::{
    command_queue, command_queue_with, AudioCommand, CommandReceiver, CommandSender,
    COMMAND_QUEUE_CAPACITY, CRITICAL_RESERVE,
};
pub use config::{
    buffer_candidates, select_format, FormatInfo, SampleFormatKind, SelectedFormat,
    BUFFER_FRAMES_FALLBACK, BUFFER_FRAMES_PRIMARY, TARGET_CHANNELS, TARGET_SAMPLE_RATE,
};
pub use cpal_host::CpalHost;
pub use render::{
    apply_command, render_callback_f32, render_callback_i16, sample_to_i16, write_f32_chunk,
    write_i16_chunk, MAX_CHUNK_FRAMES, MAX_EVENTS_PER_CALLBACK,
};
pub use snapshot::{EngineState, HostSnapshot};

/// Error domain host audio; pesan menyebut tindakan pengguna.
#[derive(Debug, thiserror::Error)]
pub enum AudioIoError {
    #[error(
        "Tidak ada perangkat output audio. Sambungkan speaker atau headset, pastikan driver \
         aktif, lalu jalankan ulang."
    )]
    NoOutputDevice,
    #[error(
        "Gagal membaca konfigurasi perangkat audio ({detail}). Periksa pengaturan suara Windows \
         lalu coba lagi."
    )]
    DeviceConfig { detail: String },
    #[error(
        "Format audio {format:?} pada {rate} Hz dan {channels} kanal tidak didukung. Pilih \
         perangkat output yang mendukung 48 kHz stereo f32/i16, lalu coba lagi."
    )]
    UnsupportedFormat {
        rate: u32,
        channels: u16,
        format: SampleFormatKind,
    },
    #[error("{}", sample_load_message(.detail))]
    SampleLoad { detail: String },
    #[error(
        "Gagal membuka stream output audio ({detail}). Tutup aplikasi lain yang memakai \
         perangkat ini, lalu coba lagi."
    )]
    BuildStream { detail: String },
    #[error(
        "Gagal memulai stream output audio ({detail}). Periksa perangkat output lalu jalankan \
         ulang."
    )]
    PlayStream { detail: String },
    #[error("Host audio sudah berjalan. Hentikan dulu sebelum memulai lagi.")]
    AlreadyRunning,
}

fn sample_load_message(detail: &str) -> String {
    let detail = detail.trim_end().trim_end_matches('.').trim_end();
    if detail.is_empty() {
        "Gagal memuat sample. Pastikan folder assets/sample tersedia lalu jalankan ulang."
            .to_string()
    } else {
        format!(
            "Gagal memuat sample: {detail}. Pastikan folder assets/sample tersedia lalu jalankan ulang."
        )
    }
}

/// Kontrak backend audio agar host lain (mis. Android/oboe) bisa ditambah tanpa mengubah Engine.
pub trait AudioBackend {
    /// Memuat sample dari manifest lalu membuka stream output di thread pemanggil.
    fn start(&mut self, manifest: &Path) -> Result<(), AudioIoError>;
    /// Menghentikan stream dengan rapi.
    fn stop(&mut self);
    /// Mengantrekan perintah kecil ke audio thread tanpa memblokir.
    fn send_command(&mut self, command: AudioCommand);
    /// Mengambil snapshot status lock-free.
    fn snapshot(&self) -> HostSnapshot;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_load_error_has_no_double_period() {
        let error = AudioIoError::SampleLoad {
            detail: "manifest C:/Pino/assets/manifest.json tidak dapat dibaca: rusak. Pasang ulang Pino untuk memulihkan manifest.".to_string(),
        };
        let text = error.to_string();
        assert!(!text.contains(".."), "{text}");
        assert!(
            text.contains("manifest. Pastikan folder assets/sample"),
            "{text}"
        );
    }

    #[test]
    fn sample_load_error_adds_period_when_detail_has_none() {
        let error = AudioIoError::SampleLoad {
            detail: "detail tanpa titik".to_string(),
        };
        let text = error.to_string();
        assert!(text.contains("detail tanpa titik. Pastikan"), "{text}");
    }
}
