//! Sample bank dan pemuat sample WAV.
//!
//! Semua fungsi pemuat di modul ini melakukan I/O file, decode, resampling, dan
//! alokasi. Panggil HANYA dari thread loader/startup, JANGAN dari audio
//! callback. Hasilnya (`SampleBank`) diserahkan ke engine sekali jadi lalu
//! hanya dibaca; engine merujuk sample lewat `SampleId` (indeks stabil), bukan
//! `Arc` per voice.

use std::fmt;
use std::fs::File;
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};

use pino_core::NoteId;
use serde::Deserialize;

/// Sample rate internal engine. Semua sample di-resample ke rate ini saat load.
pub const ENGINE_SAMPLE_RATE: u32 = 48_000;
/// Sample rate file sumber dan tujuan resampling yang didukung.
pub const SUPPORTED_SAMPLE_RATES: [u32; 4] = [44_100, 48_000, 88_200, 96_000];
/// Peak setiap sample setelah normalisasi (docs/06 §8).
pub const TARGET_PEAK_DBFS: f32 = -3.0;
/// Durasi minimum file sumber, dalam detik.
pub const MIN_SAMPLE_SECONDS: f64 = 0.05;
/// Durasi maksimum file sumber, dalam detik (one-shot MVP 3–4 detik, docs/06 §11).
pub const MAX_SAMPLE_SECONDS: f64 = 10.0;
/// Jumlah channel data PCM di memori: selalu stereo interleaved (L, R).
pub const OUTPUT_CHANNELS: usize = 2;
/// Versi `assets/manifest.json` yang dipahami loader.
pub const MANIFEST_SCHEMA_VERSION: u32 = 1;

/// Setengah panjang kernel windowed-sinc (total 32 tap per titik output).
const SINC_HALF_TAPS: usize = 16;
/// Cutoff low-pass relatif terhadap Nyquist terendah, memberi pita transisi.
const SINC_CUTOFF: f64 = 0.95;
/// Di bawah peak ini sample dianggap senyap dan tidak dinormalisasi.
const SILENCE_PEAK: f32 = 1.0e-6;

/// Error domain pemuatan sample. Tidak ada jalur yang panic.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SampleError {
    #[error("file sample tidak ditemukan: {}. Pasang ulang Pino agar folder assets lengkap.", path.display())]
    NotFound { path: PathBuf },
    #[error("gagal membaca {}: {source}. Periksa izin akses file lalu coba lagi.", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("file WAV rusak atau tidak dapat dibaca: {} ({source}). Ganti dengan salinan dari paket asli.", path.display())]
    Corrupt {
        path: PathBuf,
        #[source]
        source: hound::Error,
    },
    #[error("data audio tidak valid di {}: {detail}. Ganti dengan salinan dari paket asli.", path.display())]
    InvalidData { path: PathBuf, detail: &'static str },
    #[error("format {} tidak didukung ({detail}). Gunakan WAV PCM 16/24/32-bit atau float 32-bit.", path.display())]
    UnsupportedFormat { path: PathBuf, detail: String },
    #[error("sample rate {rate} Hz di {} tidak didukung. Gunakan 44100, 48000, 88200, atau 96000 Hz.", path.display())]
    UnsupportedSampleRate { path: PathBuf, rate: u32 },
    #[error("{channels} channel di {} tidak didukung. Gunakan WAV mono atau stereo.", path.display())]
    UnsupportedChannels { path: PathBuf, channels: u16 },
    #[error("durasi {} {seconds:.3} detik di luar batas {MIN_SAMPLE_SECONDS}–{MAX_SAMPLE_SECONDS} detik. Potong atau ganti sample.", path.display())]
    InvalidLength { path: PathBuf, seconds: f64 },
    #[error("sample {} senyap sehingga tidak dapat dinormalisasi. Ganti file sample.", path.display())]
    Silent { path: PathBuf },
    #[error("manifest {} tidak dapat dibaca: {source}. Pasang ulang Pino untuk memulihkan manifest.", path.display())]
    Manifest {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("manifest {} memakai schema_version {found}, sedangkan yang didukung {MANIFEST_SCHEMA_VERSION}. Perbarui Pino.", path.display())]
    UnsupportedSchema { path: PathBuf, found: u32 },
    #[error("isi manifest tidak valid: {detail}. Pasang ulang Pino untuk memulihkan assets.")]
    InvalidManifest { detail: String },
    #[error(
        "sample rate tujuan {rate} Hz tidak didukung. Pilih 44100, 48000, 88200, atau 96000 Hz."
    )]
    UnsupportedTargetRate { rate: u32 },
}

/// Velocity layer MVP (ADR-005): lembut dan keras.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VelocityLayer {
    Soft,
    Hard,
}

impl VelocityLayer {
    /// Semua layer, urut dari lembut ke keras.
    pub const ALL: [VelocityLayer; 2] = [Self::Soft, Self::Hard];

    /// Indeks stabil 0 (lembut) atau 1 (keras).
    pub const fn index(self) -> usize {
        match self {
            Self::Soft => 0,
            Self::Hard => 1,
        }
    }

    /// Layer dari field `order` di manifest; `None` bila bukan 0 atau 1.
    pub const fn from_order(order: u8) -> Option<Self> {
        match order {
            0 => Some(Self::Soft),
            1 => Some(Self::Hard),
            _ => None,
        }
    }
}

/// Indeks stabil sebuah sample di dalam `SampleBank`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SampleId(u16);

impl SampleId {
    /// Posisi sample di `SampleBank::samples()`.
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Satu sample siap pakai: f32 stereo interleaved, sudah di-resample dan dinormalisasi.
pub struct Sample {
    root: NoteId,
    layer: VelocityLayer,
    sample_rate: u32,
    data: Box<[f32]>,
}

impl Sample {
    /// Nada asli rekaman.
    pub fn root(&self) -> NoteId {
        self.root
    }

    /// Velocity layer sample ini.
    pub fn layer(&self) -> VelocityLayer {
        self.layer
    }

    /// Sample rate data di memori.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Jumlah frame stereo.
    pub fn frames(&self) -> usize {
        self.data.len() / OUTPUT_CHANNELS
    }

    /// Durasi dalam detik.
    pub fn duration_seconds(&self) -> f64 {
        self.frames() as f64 / f64::from(self.sample_rate)
    }

    /// Data PCM interleaved `[L0, R0, L1, R1, ...]`.
    pub fn data(&self) -> &[f32] {
        &self.data
    }

    /// Peak absolut (linear).
    pub fn peak(&self) -> f32 {
        self.data.iter().fold(0.0, |m, x| m.max(x.abs()))
    }
}

impl fmt::Debug for Sample {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sample")
            .field("root", &self.root)
            .field("layer", &self.layer)
            .field("sample_rate", &self.sample_rate)
            .field("frames", &self.frames())
            .finish()
    }
}

/// Hasil pemetaan nada: sample yang dipakai dan jarak transposisinya.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Zone {
    pub sample: SampleId,
    /// `note - root`; engine memutar dengan ratio 2^(semitones/12) (docs/03 §8.2).
    pub semitones: i8,
}

/// Kumpulan sample dengan peta nada → zone per velocity layer, dihitung saat load.
pub struct SampleBank {
    sample_rate: u32,
    samples: Vec<Sample>,
    zones: [[Option<Zone>; 128]; 2],
}

impl SampleBank {
    /// Menyusun bank dari sample yang sudah dimuat. Semua sample harus satu sample rate
    /// dan tiap pasangan (root, layer) unik.
    pub fn from_samples(samples: Vec<Sample>) -> Result<Self, SampleError> {
        let invalid = |detail: String| SampleError::InvalidManifest { detail };
        let first = samples
            .first()
            .ok_or_else(|| invalid("tidak ada sample".into()))?;
        let sample_rate = first.sample_rate;
        if samples.len() > usize::from(u16::MAX) {
            return Err(invalid(format!(
                "terlalu banyak sample ({})",
                samples.len()
            )));
        }
        for (i, s) in samples.iter().enumerate() {
            if s.sample_rate != sample_rate {
                return Err(invalid(format!(
                    "sample rate campur ({} dan {sample_rate} Hz)",
                    s.sample_rate
                )));
            }
            if samples[..i]
                .iter()
                .any(|o| o.root == s.root && o.layer == s.layer)
            {
                return Err(invalid(format!(
                    "sample ganda untuk {} {:?}",
                    s.root, s.layer
                )));
            }
        }
        let mut zones = [[None; 128]; 2];
        for layer in VelocityLayer::ALL {
            for (note, zone) in zones[layer.index()].iter_mut().enumerate() {
                *zone = nearest_zone(&samples, note as i16, layer);
            }
        }
        Ok(Self {
            sample_rate,
            samples,
            zones,
        })
    }

    /// Memuat bank dari `manifest.json` (schema_version 1). Path file sample relatif
    /// terhadap folder manifest. Semua sample di-resample ke `target_rate`.
    pub fn load_manifest(path: &Path, target_rate: u32) -> Result<Self, SampleError> {
        check_target_rate(target_rate)?;
        let text = std::fs::read_to_string(path).map_err(|e| io_error(path, e))?;
        let manifest_err = |source| SampleError::Manifest {
            path: path.to_path_buf(),
            source,
        };
        let version: ManifestVersion = serde_json::from_str(&text).map_err(manifest_err)?;
        if version.schema_version != MANIFEST_SCHEMA_VERSION {
            return Err(SampleError::UnsupportedSchema {
                path: path.to_path_buf(),
                found: version.schema_version,
            });
        }
        let manifest: Manifest = serde_json::from_str(&text).map_err(manifest_err)?;
        let dir = path.parent().unwrap_or(Path::new(""));
        let mut samples = Vec::with_capacity(manifest.samples.len());
        for entry in &manifest.samples {
            let invalid = |detail: String| SampleError::InvalidManifest { detail };
            let root = NoteId::new(entry.root_note)
                .ok_or_else(|| invalid(format!("root_note {} di luar 0–127", entry.root_note)))?;
            let layer = manifest
                .layers
                .iter()
                .find(|l| l.id == entry.layer)
                .and_then(|l| VelocityLayer::from_order(l.order))
                .ok_or_else(|| invalid(format!("layer '{}' tidak dikenal", entry.layer)))?;
            let file = dir.join(&entry.file);
            let decoded = decode_wav(&file)?;
            entry.check(&file, &decoded)?;
            samples.push(build_sample(&file, decoded, root, layer, target_rate)?);
        }
        Self::from_samples(samples)
    }

    /// Sample rate semua sample di bank.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Semua sample, diindeks dengan `SampleId::index`.
    pub fn samples(&self) -> &[Sample] {
        &self.samples
    }

    /// Sample berdasarkan indeks stabil.
    pub fn sample(&self, id: SampleId) -> Option<&Sample> {
        self.samples.get(id.index())
    }

    /// Zone untuk sebuah nada dan layer: sample dengan root terdekat. `None` bila
    /// layer tidak punya sample sama sekali. Lookup O(1), tanpa alokasi.
    pub fn zone(&self, note: NoteId, layer: VelocityLayer) -> Option<Zone> {
        self.zones[layer.index()][usize::from(note.value())]
    }
}

impl fmt::Debug for SampleBank {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SampleBank")
            .field("sample_rate", &self.sample_rate)
            .field("samples", &self.samples)
            .finish()
    }
}

/// Memuat satu file WAV menjadi `Sample`: validasi, upmix ke stereo, resample ke
/// `target_rate`, lalu normalisasi peak ke `TARGET_PEAK_DBFS`.
pub fn load_wav(
    path: &Path,
    root: NoteId,
    layer: VelocityLayer,
    target_rate: u32,
) -> Result<Sample, SampleError> {
    check_target_rate(target_rate)?;
    let decoded = decode_wav(path)?;
    build_sample(path, decoded, root, layer, target_rate)
}

/// Root terdekat; bila seri, utamakan root lebih tinggi (pitch turun, tanpa aliasing).
fn nearest_zone(samples: &[Sample], note: i16, layer: VelocityLayer) -> Option<Zone> {
    samples
        .iter()
        .enumerate()
        .filter(|(_, s)| s.layer == layer)
        .min_by_key(|(_, s)| {
            let root = i16::from(s.root.value());
            ((note - root).abs(), std::cmp::Reverse(root))
        })
        .map(|(i, s)| Zone {
            sample: SampleId(i as u16),
            semitones: (note - i16::from(s.root.value())) as i8,
        })
}

#[derive(Deserialize)]
struct ManifestVersion {
    schema_version: u32,
}

#[derive(Deserialize)]
struct Manifest {
    layers: Vec<ManifestLayer>,
    samples: Vec<ManifestSample>,
}

#[derive(Deserialize)]
struct ManifestLayer {
    id: String,
    order: u8,
}

#[derive(Deserialize)]
struct ManifestSample {
    file: String,
    root_note: u8,
    layer: String,
    sample_rate: Option<u32>,
    channels: Option<u16>,
    frames: Option<u64>,
}

impl ManifestSample {
    /// Header WAV harus cocok dengan metadata manifest bila metadata itu ada.
    fn check(&self, path: &Path, decoded: &Decoded) -> Result<(), SampleError> {
        let checks = [
            (
                "sample_rate",
                self.sample_rate.map(u64::from),
                u64::from(decoded.sample_rate),
            ),
            (
                "channels",
                self.channels.map(u64::from),
                u64::from(decoded.channels),
            ),
            ("frames", self.frames, decoded.frames as u64),
        ];
        for (field, expected, found) in checks {
            if let Some(expected) = expected.filter(|e| *e != found) {
                return Err(SampleError::InvalidManifest {
                    detail: format!(
                        "{field} {} = {found}, manifest = {expected}",
                        path.display()
                    ),
                });
            }
        }
        Ok(())
    }
}

/// Isi file WAV setelah decode, sudah stereo interleaved, sebelum resample.
struct Decoded {
    sample_rate: u32,
    channels: u16,
    frames: usize,
    stereo: Vec<f32>,
}

fn decode_wav(path: &Path) -> Result<Decoded, SampleError> {
    let file = File::open(path).map_err(|e| io_error(path, e))?;
    let corrupt = |source| SampleError::Corrupt {
        path: path.to_path_buf(),
        source,
    };
    let reader = hound::WavReader::new(BufReader::new(file)).map_err(corrupt)?;
    let spec = reader.spec();
    if !SUPPORTED_SAMPLE_RATES.contains(&spec.sample_rate) {
        return Err(SampleError::UnsupportedSampleRate {
            path: path.to_path_buf(),
            rate: spec.sample_rate,
        });
    }
    if !(1..=2).contains(&spec.channels) {
        return Err(SampleError::UnsupportedChannels {
            path: path.to_path_buf(),
            channels: spec.channels,
        });
    }
    // Cek durasi dari header sebelum alokasi, agar header palsu tidak memicu alokasi besar.
    let frames = reader.duration() as usize;
    let seconds = frames as f64 / f64::from(spec.sample_rate);
    if !(MIN_SAMPLE_SECONDS..=MAX_SAMPLE_SECONDS).contains(&seconds) {
        return Err(SampleError::InvalidLength {
            path: path.to_path_buf(),
            seconds,
        });
    }
    let raw: Vec<f32> = match (spec.sample_format, spec.bits_per_sample) {
        (hound::SampleFormat::Int, bits @ (16 | 24 | 32)) => {
            let scale = 1.0 / (1u64 << (bits - 1)) as f32;
            reader
                .into_samples::<i32>()
                .map(|s| s.map(|v| v as f32 * scale))
                .collect::<Result<_, _>>()
        }
        (hound::SampleFormat::Float, 32) => reader.into_samples::<f32>().collect::<Result<_, _>>(),
        (format, bits) => {
            return Err(SampleError::UnsupportedFormat {
                path: path.to_path_buf(),
                detail: format!("{format:?} {bits}-bit"),
            })
        }
    }
    .map_err(corrupt)?;
    let channels = usize::from(spec.channels);
    if raw.len() != frames * channels {
        return Err(SampleError::InvalidData {
            path: path.to_path_buf(),
            detail: "jumlah frame tidak lengkap",
        });
    }
    let stereo = if channels == 1 {
        raw.iter().flat_map(|&x| [x, x]).collect()
    } else {
        raw
    };
    Ok(Decoded {
        sample_rate: spec.sample_rate,
        channels: spec.channels,
        frames,
        stereo,
    })
}

fn build_sample(
    path: &Path,
    decoded: Decoded,
    root: NoteId,
    layer: VelocityLayer,
    target_rate: u32,
) -> Result<Sample, SampleError> {
    let mut data = resample(decoded.stereo, decoded.sample_rate, target_rate);
    normalize(path, &mut data)?;
    Ok(Sample {
        root,
        layer,
        sample_rate: target_rate,
        data: data.into_boxed_slice(),
    })
}

/// Normalisasi peak ke `TARGET_PEAK_DBFS`. Dilakukan setelah resample agar overshoot
/// filter ikut terhitung.
fn normalize(path: &Path, data: &mut [f32]) -> Result<(), SampleError> {
    if data.iter().any(|x| !x.is_finite()) {
        return Err(SampleError::InvalidData {
            path: path.to_path_buf(),
            detail: "nilai NaN atau tak hingga",
        });
    }
    let peak = data.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    if peak < SILENCE_PEAK {
        return Err(SampleError::Silent {
            path: path.to_path_buf(),
        });
    }
    let gain = 10f32.powf(TARGET_PEAK_DBFS / 20.0) / peak;
    data.iter_mut().for_each(|x| *x *= gain);
    Ok(())
}

/// Resampling stereo interleaved dengan windowed-sinc (Blackman, 32 tap) memakai tabel
/// fase polyphase rasional. Hanya dipanggil saat load (docs/06 §6).
fn resample(input: Vec<f32>, from: u32, to: u32) -> Vec<f32> {
    if from == to {
        return input;
    }
    let g = gcd(from, to);
    let (up, down) = ((to / g) as usize, (from / g) as usize);
    let in_frames = input.len() / OUTPUT_CHANNELS;
    let out_frames = (in_frames * up).div_ceil(down);
    let taps = 2 * SINC_HALF_TAPS;
    let table = sinc_table(up, f64::from(to) / f64::from(from));
    let mut out = Vec::with_capacity(out_frames * OUTPUT_CHANNELS);
    for n in 0..out_frames {
        let pos = n * down;
        let (base, phase) = (pos / up, pos % up);
        let weights = &table[phase * taps..(phase + 1) * taps];
        let first = base as isize + 1 - SINC_HALF_TAPS as isize;
        let (mut l, mut r) = (0.0f32, 0.0f32);
        for (k, w) in weights.iter().enumerate() {
            let idx = first + k as isize;
            if idx >= 0 && (idx as usize) < in_frames {
                let i = idx as usize * OUTPUT_CHANNELS;
                l += w * input[i];
                r += w * input[i + 1];
            }
        }
        out.push(l);
        out.push(r);
    }
    out
}

/// Tabel `up × 32` koefisien; tiap fase dinormalisasi agar gain DC = 1.
fn sinc_table(up: usize, ratio: f64) -> Vec<f32> {
    use std::f64::consts::PI;
    let cutoff = SINC_CUTOFF * ratio.min(1.0);
    let half = SINC_HALF_TAPS as f64;
    let taps = 2 * SINC_HALF_TAPS;
    let mut table = Vec::with_capacity(up * taps);
    for phase in 0..up {
        let frac = phase as f64 / up as f64;
        let coeffs: Vec<f64> = (0..taps)
            .map(|k| {
                // Jarak dari titik output ke input `base + 1 - HALF + k`.
                let t = frac + half - 1.0 - k as f64;
                let x = PI * cutoff * t;
                let sinc = if x.abs() < 1e-12 { 1.0 } else { x.sin() / x };
                let w = t / half;
                let window = if w.abs() >= 1.0 {
                    0.0
                } else {
                    0.42 + 0.5 * (PI * w).cos() + 0.08 * (2.0 * PI * w).cos()
                };
                sinc * window
            })
            .collect();
        let sum: f64 = coeffs.iter().sum();
        table.extend(coeffs.iter().map(|c| (c / sum) as f32));
    }
    table
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn check_target_rate(rate: u32) -> Result<(), SampleError> {
    if SUPPORTED_SAMPLE_RATES.contains(&rate) {
        Ok(())
    } else {
        Err(SampleError::UnsupportedTargetRate { rate })
    }
}

fn io_error(path: &Path, source: io::Error) -> SampleError {
    match source.kind() {
        io::ErrorKind::NotFound => SampleError::NotFound {
            path: path.to_path_buf(),
        },
        _ => SampleError::Io {
            path: path.to_path_buf(),
            source,
        },
    }
}
