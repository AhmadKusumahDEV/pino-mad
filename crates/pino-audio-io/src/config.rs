//! Pemilihan konfigurasi output dan format (fungsi murni, dapat diuji tanpa device).

use crate::AudioIoError;

/// Sample rate target FR-AUD-001.
pub const TARGET_SAMPLE_RATE: u32 = 48_000;
/// Jumlah kanal target FR-AUD-001.
pub const TARGET_CHANNELS: u16 = 2;
/// Ukuran buffer utama (frame).
pub const BUFFER_FRAMES_PRIMARY: u32 = 256;
/// Ukuran buffer cadangan bila 256 gagal/bermasalah.
pub const BUFFER_FRAMES_FALLBACK: u32 = 512;

/// Jenis format sample output yang didukung host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleFormatKind {
    F32,
    I16,
    /// Format lain (u16, f64, dll.) yang tidak didukung engine ini.
    Other,
}

impl SampleFormatKind {
    /// Label singkat untuk log/pesan.
    pub fn label(self) -> &'static str {
        match self {
            Self::F32 => "f32",
            Self::I16 => "i16",
            Self::Other => "lain",
        }
    }

    pub(crate) fn to_u8(self) -> u8 {
        match self {
            Self::F32 => 0,
            Self::I16 => 1,
            Self::Other => 2,
        }
    }

    pub(crate) fn from_u8(value: u8) -> Self {
        match value {
            0 => Self::F32,
            1 => Self::I16,
            _ => Self::Other,
        }
    }
}

/// Deskripsi satu format output: sample rate, jumlah kanal, jenis sample.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormatInfo {
    pub sample_rate: u32,
    pub channels: u16,
    pub sample_format: SampleFormatKind,
}

/// Konfigurasi terpilih hasil `select_format`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectedFormat {
    pub format: FormatInfo,
    pub buffer_frames: u32,
    pub needs_resample: bool,
}

impl SelectedFormat {
    /// Sample rate yang harus dipakai saat memuat `SampleBank`.
    pub fn sample_rate(&self) -> u32 {
        self.format.sample_rate
    }
}

fn is_engine_format(f: &FormatInfo) -> bool {
    f.sample_rate > 0
        && f.channels > 0
        && matches!(
            f.sample_format,
            SampleFormatKind::F32 | SampleFormatKind::I16
        )
}

fn fallback_rank(f: &FormatInfo) -> (u8, u8) {
    let fmt = match f.sample_format {
        SampleFormatKind::F32 => 0,
        SampleFormatKind::I16 => 1,
        SampleFormatKind::Other => 2,
    };
    let ch = if f.channels == TARGET_CHANNELS {
        0
    } else if f.channels == 1 {
        1
    } else {
        2
    };
    (fmt, ch)
}

/// Memilih konfigurasi output menurut FR-AUD-001:
/// 1. 48 kHz, stereo, f32 bila ada.
/// 2. Bila tidak, pakai sample rate device (format default) dengan format yang didukung
///    (f32 diutamakan, kanal stereo diutamakan).
/// 3. Format yang tidak didukung menghasilkan `AudioIoError::UnsupportedFormat`.
pub fn select_format(
    default: FormatInfo,
    supported: &[FormatInfo],
) -> Result<SelectedFormat, AudioIoError> {
    if let Some(format) = supported.iter().find(|f| {
        f.sample_rate == TARGET_SAMPLE_RATE
            && f.channels == TARGET_CHANNELS
            && f.sample_format == SampleFormatKind::F32
    }) {
        return Ok(SelectedFormat {
            format: *format,
            buffer_frames: BUFFER_FRAMES_PRIMARY,
            needs_resample: false,
        });
    }

    let device_rate = default.sample_rate.max(1);
    let mut best: Option<FormatInfo> = None;
    for f in supported
        .iter()
        .filter(|f| is_engine_format(f) && f.sample_rate == device_rate)
    {
        let replace = match best {
            Some(current) => fallback_rank(f) < fallback_rank(&current),
            None => true,
        };
        if replace {
            best = Some(*f);
        }
    }

    if let Some(format) = best.or_else(|| is_engine_format(&default).then_some(default)) {
        return Ok(SelectedFormat {
            format,
            buffer_frames: BUFFER_FRAMES_PRIMARY,
            needs_resample: format.sample_rate != TARGET_SAMPLE_RATE,
        });
    }

    let mut best_any: Option<FormatInfo> = None;
    for f in supported.iter().filter(|f| is_engine_format(f)) {
        let replace = match best_any {
            Some(current) => {
                let rate_rank_f = u8::from(f.sample_rate != TARGET_SAMPLE_RATE);
                let rate_rank_c = u8::from(current.sample_rate != TARGET_SAMPLE_RATE);
                (rate_rank_f, fallback_rank(f)) < (rate_rank_c, fallback_rank(&current))
            }
            None => true,
        };
        if replace {
            best_any = Some(*f);
        }
    }

    if let Some(format) = best_any {
        return Ok(SelectedFormat {
            format,
            buffer_frames: BUFFER_FRAMES_PRIMARY,
            needs_resample: format.sample_rate != TARGET_SAMPLE_RATE,
        });
    }

    Err(AudioIoError::UnsupportedFormat {
        rate: default.sample_rate,
        channels: default.channels,
        format: default.sample_format,
    })
}

/// Daftar ukuran buffer yang dicoba host secara berurutan.
pub const fn buffer_candidates() -> [u32; 2] {
    [BUFFER_FRAMES_PRIMARY, BUFFER_FRAMES_FALLBACK]
}
