//! Spike P0-002: sine 440 Hz (amplitudo 0,1) via cpal pada 44,1/48 kHz; mencetak device,
//! format, buffer, dan hitungan xrun sederhana. Bukan engine produksi.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Arc;
use std::{process::ExitCode, thread, time::Duration};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    Device, ErrorKind, OutputCallbackInfo, SampleFormat, Stream, StreamInstant,
    SupportedStreamConfig,
};

const FREQ_HZ: f32 = 440.0;
const AMPLITUDE: f32 = 0.1;
const TONE_SECS: f32 = 3.0;
const FADE_SECS: f32 = 0.01;
const TARGET_RATES: [u32; 2] = [44_100, 48_000];

/// Penghitung yang ditulis dari callback: hanya atomik, tanpa lock atau alokasi.
#[derive(Default)]
struct Stats {
    callbacks: AtomicU64,
    frames_min: AtomicU64,
    frames_max: AtomicU64,
    late_callbacks: AtomicU64,
    xrun_errors: AtomicU64,
    other_errors: AtomicU64,
}

impl Stats {
    fn new() -> Self {
        let frames_min = AtomicU64::new(u64::MAX);
        Self {
            frames_min,
            ..Self::default()
        }
    }

    /// Mencatat satu callback; jeda > 2x durasi buffer dihitung sebagai terlambat.
    fn record(&self, frames: u64, rate: u32, gap: Option<Duration>) {
        self.callbacks.fetch_add(1, Relaxed);
        self.frames_min.fetch_min(frames, Relaxed);
        self.frames_max.fetch_max(frames, Relaxed);
        let expected_ns = u128::from(frames) * 1_000_000_000 / u128::from(rate.max(1));
        if gap.is_some_and(|g| expected_ns > 0 && g.as_nanos() > expected_ns * 2) {
            self.late_callbacks.fetch_add(1, Relaxed);
        }
    }
}

fn load(counter: &AtomicU64) -> u64 {
    counter.load(Relaxed)
}

/// Gain envelope linear: fade-in dan fade-out `fade` frame, nol setelah `total`.
fn envelope(frame: u64, total: u64, fade: u64) -> f32 {
    if frame >= total || fade == 0 {
        return 0.0;
    }
    let fade_in = frame as f32 / fade as f32;
    let fade_out = (total - frame) as f32 / fade as f32;
    fade_in.min(fade_out).min(1.0)
}

/// Generator sine; seluruh state dibuat sebelum stream dibuka.
struct Tone {
    phase: f32,
    phase_inc: f32,
    frame: u64,
    total: u64,
    fade: u64,
}

impl Tone {
    fn new(sample_rate: u32) -> Self {
        let rate = sample_rate as f32;
        let (total, fade) = ((TONE_SECS * rate) as u64, (FADE_SECS * rate) as u64);
        let phase_inc = FREQ_HZ / rate;
        Self {
            phase: 0.0,
            phase_inc,
            frame: 0,
            total,
            fade,
        }
    }

    fn next_sample(&mut self) -> f32 {
        let gain = envelope(self.frame, self.total, self.fade);
        let value = (self.phase * std::f32::consts::TAU).sin() * AMPLITUDE * gain;
        self.phase += self.phase_inc;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        self.frame = (self.frame + 1).min(self.total);
        value
    }
}

/// Membuka stream f32. Callback hanya menulis buffer dan menambah counter atomik.
fn build(
    device: &Device,
    cfg: &SupportedStreamConfig,
    stats: &Arc<Stats>,
) -> Result<Stream, cpal::Error> {
    let config = cfg.config();
    let (channels, rate) = (usize::from(config.channels).max(1), config.sample_rate);
    let mut tone = Tone::new(rate);
    let mut last: Option<StreamInstant> = None;
    let (cb_stats, err_stats) = (Arc::clone(stats), Arc::clone(stats));
    device.build_output_stream(
        config,
        move |data: &mut [f32], info: &OutputCallbackInfo| {
            let now = info.timestamp().callback;
            let gap = last
                .replace(now)
                .and_then(|p| now.checked_duration_since(p));
            cb_stats.record((data.len() / channels) as u64, rate, gap);
            for frame in data.chunks_mut(channels) {
                frame.fill(tone.next_sample());
            }
        },
        move |err: cpal::Error| {
            let counter = match err.kind() {
                ErrorKind::Xrun => &err_stats.xrun_errors,
                _ => &err_stats.other_errors,
            };
            counter.fetch_add(1, Relaxed);
        },
        None,
    )
}

/// Memilih konfigurasi f32 pada `rate`, utamakan stereo.
fn pick_config(device: &Device, rate: u32) -> Result<Option<SupportedStreamConfig>, String> {
    let ranges = device
        .supported_output_configs()
        .map_err(|e| format!("tidak bisa membaca konfigurasi device ({e})"))?;
    Ok(ranges
        .filter(|range| range.sample_format() == SampleFormat::F32)
        .filter_map(|range| range.try_with_sample_rate(rate))
        .min_by_key(|cfg| cfg.channels() != 2))
}

/// Memainkan satu tes pada `rate`. `Ok(false)` berarti rate dilewati.
fn run_rate(device: &Device, rate: u32) -> Result<bool, String> {
    println!("\n=== Tes {rate} Hz ===");
    let Some(cfg) = pick_config(device, rate)? else {
        println!("Dilewati: device tidak menawarkan {rate} Hz dalam format f32.");
        return Ok(false);
    };
    println!("Konfigurasi dipakai (buffer diminta: Default): {cfg:?}");

    let stats = Arc::new(Stats::new());
    let hint = "Tutup aplikasi lain yang memakai device, lalu coba lagi.";
    let stream = build(device, &cfg, &stats)
        .map_err(|e| format!("gagal membuka stream {rate} Hz ({e}). {hint}"))?;
    stream
        .play()
        .map_err(|e| format!("gagal memulai stream {rate} Hz ({e})"))?;
    println!("Memainkan sine {FREQ_HZ} Hz, amplitudo {AMPLITUDE}, {TONE_SECS} detik...");
    thread::sleep(Duration::from_secs_f32(TONE_SECS + 0.5));
    drop(stream);

    let callbacks = load(&stats.callbacks);
    if callbacks == 0 {
        return Err(format!("stream {rate} Hz tidak pernah memanggil callback"));
    }
    let (min, max) = (load(&stats.frames_min), load(&stats.frames_max));
    let period_ms = min as f64 / f64::from(rate) * 1000.0;
    println!("Callback: {callbacks} | frame/callback: min {min} (~{period_ms:.2} ms), maks {max}");
    println!(
        "Callback terlambat (>2x buffer): {} | error xrun: {} | error stream lain: {}",
        load(&stats.late_callbacks),
        load(&stats.xrun_errors),
        load(&stats.other_errors)
    );
    Ok(true)
}

fn run() -> Result<(), String> {
    let host = cpal::default_host();
    println!("Host audio: {:?}", host.id());
    let device = host.default_output_device().ok_or(
        "tidak ada device output audio. Sambungkan speaker/headphone atau aktifkan device \
         di Pengaturan Suara Windows, lalu jalankan ulang.",
    )?;
    println!("Device output: {device}");
    match device.default_output_config() {
        Ok(cfg) => println!("Konfigurasi default: {cfg:?}"),
        Err(e) => println!("Konfigurasi default tidak tersedia: {e}"),
    }

    let mut played = 0;
    for rate in TARGET_RATES {
        match run_rate(&device, rate) {
            Ok(true) => played += 1,
            Ok(false) => {}
            Err(e) => eprintln!("Galat: {e}"),
        }
    }
    if played == 0 {
        return Err(
            "tidak ada tes yang berbunyi. Periksa device output, lalu jalankan ulang.".into(),
        );
    }
    println!(
        "\nSelesai: {played} dari {} tes berbunyi.",
        TARGET_RATES.len()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Galat: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tone_stays_within_amplitude_and_goes_silent() {
        let mut tone = Tone::new(48_000);
        assert_eq!(tone.next_sample(), 0.0);
        let peak = (1..tone.total).fold(0.0_f32, |p, _| p.max(tone.next_sample().abs()));
        assert!(peak <= AMPLITUDE + f32::EPSILON && peak > AMPLITUDE * 0.9);
        assert_eq!(tone.next_sample(), 0.0);
    }

    #[test]
    fn late_callback_is_counted() {
        let stats = Stats::new();
        stats.record(256, 48_000, None);
        stats.record(256, 48_000, Some(Duration::from_millis(5)));
        stats.record(256, 48_000, Some(Duration::from_millis(25)));
        assert_eq!(
            (load(&stats.callbacks), load(&stats.late_callbacks)),
            (3, 1)
        );
        assert_eq!(load(&stats.frames_min), 256);
    }
}
