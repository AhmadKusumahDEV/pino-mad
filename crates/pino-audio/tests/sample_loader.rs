//! Test pemuat sample (P1-002). Tidak butuh perangkat audio.
//!
//! Fixture rusak dibuat di temp dir saat test; tidak ada file biner baru di repo.

use std::f32::consts::PI;
use std::fs;
use std::path::{Path, PathBuf};

use pino_audio::{
    load_wav, SampleBank, SampleError, VelocityLayer, ENGINE_SAMPLE_RATE, TARGET_PEAK_DBFS,
};
use pino_core::{natural_14, NoteId};

fn assets_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

fn manifest_path() -> PathBuf {
    assets_dir().join("manifest.json")
}

fn c4_vl3() -> PathBuf {
    assets_dir().join("samples/vcsl_steinway_b_C4_vl3.wav")
}

/// Folder temp unik per test; dihapus ketika di-drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("pino-audio-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("buat temp dir");
        Self(dir)
    }

    fn path(&self, file: &str) -> PathBuf {
        self.0.join(file)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn dbfs(linear: f32) -> f32 {
    20.0 * linear.log10()
}

fn note(value: u8) -> NoteId {
    NoteId::new(value).expect("nada valid")
}

/// Menulis WAV sine mono/stereo dengan hound.
fn write_sine(path: &Path, spec: hound::WavSpec, freq: f32, amp: f32, frames: usize) {
    let mut w = hound::WavWriter::create(path, spec).expect("buat wav");
    for n in 0..frames {
        let x = amp * (2.0 * PI * freq * n as f32 / spec.sample_rate as f32).sin();
        for _ in 0..spec.channels {
            match spec.sample_format {
                hound::SampleFormat::Float => w.write_sample(x).expect("tulis"),
                hound::SampleFormat::Int => w.write_sample((x * 32767.0) as i16).expect("tulis"),
            }
        }
    }
    w.finalize().expect("finalize wav");
}

fn spec(channels: u16, sample_rate: u32, float: bool) -> hound::WavSpec {
    hound::WavSpec {
        channels,
        sample_rate,
        bits_per_sample: if float { 32 } else { 16 },
        sample_format: if float {
            hound::SampleFormat::Float
        } else {
            hound::SampleFormat::Int
        },
    }
}

#[test]
fn sample_loader_loads_manifest_at_uniform_48k_with_safe_peak() {
    let bank = SampleBank::load_manifest(&manifest_path(), ENGINE_SAMPLE_RATE)
        .expect("manifest assets dimuat");
    assert_eq!(bank.sample_rate(), ENGINE_SAMPLE_RATE);
    assert_eq!(bank.samples().len(), 26);
    for s in bank.samples() {
        assert_eq!(s.sample_rate(), ENGINE_SAMPLE_RATE, "{s:?}");
        // 176400 frame @ 44,1 kHz (4 detik) -> 192000 frame @ 48 kHz.
        assert_eq!(s.frames(), 192_000, "{s:?}");
        assert!(s.data().iter().all(|x| x.is_finite()), "{s:?}");
        let peak = dbfs(s.peak());
        assert!(peak <= -0.1, "{s:?} peak {peak} dBFS");
        assert!(
            (peak - TARGET_PEAK_DBFS).abs() < 0.01,
            "{s:?} peak {peak} dBFS"
        );
    }
}

#[test]
fn sample_loader_maps_every_natural_14_note_on_both_layers() {
    let bank = SampleBank::load_manifest(&manifest_path(), ENGINE_SAMPLE_RATE)
        .expect("manifest assets dimuat");
    for n in natural_14() {
        for layer in VelocityLayer::ALL {
            let zone = bank.zone(n, layer).expect("setiap nada punya zone");
            let s = bank.sample(zone.sample).expect("SampleId valid");
            assert_eq!(s.layer(), layer);
            let mapped = i16::from(s.root().value()) + i16::from(zone.semitones);
            assert_eq!(mapped, i16::from(n.value()), "{n} {layer:?}");
        }
    }
    let c4 = bank.zone(note(60), VelocityLayer::Soft).expect("C4");
    assert_eq!(c4.semitones, 0);
    // G4 berjarak sama dari F#4 dan G#4: pilih G#4 (pitch turun 1 semitone).
    let g4 = bank.zone(note(67), VelocityLayer::Hard).expect("G4");
    assert_eq!(g4.semitones, -1);
    assert_eq!(bank.sample(g4.sample).map(|s| s.root()), Some(note(68)));
}

#[test]
fn sample_loader_keeps_transpose_within_one_semitone_c4_to_b5() {
    let bank = SampleBank::load_manifest(&manifest_path(), ENGINE_SAMPLE_RATE)
        .expect("manifest assets dimuat");
    for midi in 60..=83u8 {
        let n = note(midi);
        for layer in VelocityLayer::ALL {
            let zone = bank.zone(n, layer).expect("setiap nada punya zone");
            assert!(
                zone.semitones.unsigned_abs() <= 1,
                "{n} {layer:?} transpose {} semitone",
                zone.semitones
            );
        }
    }
}

#[test]
fn sample_loader_missing_file_is_error_not_panic() {
    let tmp = TempDir::new("missing");
    let err = load_wav(
        &tmp.path("tidak-ada.wav"),
        note(60),
        VelocityLayer::Soft,
        48_000,
    )
    .expect_err("file hilang harus error");
    assert!(matches!(err, SampleError::NotFound { .. }), "{err:?}");

    let err = SampleBank::load_manifest(&tmp.path("manifest.json"), 48_000)
        .expect_err("manifest hilang harus error");
    assert!(matches!(err, SampleError::NotFound { .. }), "{err:?}");

    // Manifest valid yang menunjuk file sample hilang.
    let manifest = r#"{"schema_version":1,
        "layers":[{"id":"vl3","order":0}],
        "samples":[{"file":"samples/hilang.wav","root_note":60,"layer":"vl3"}]}"#;
    fs::write(tmp.path("manifest.json"), manifest).expect("tulis manifest");
    let err = SampleBank::load_manifest(&tmp.path("manifest.json"), 48_000)
        .expect_err("sample hilang harus error");
    assert!(matches!(err, SampleError::NotFound { .. }), "{err:?}");
}

#[test]
fn sample_loader_corrupt_file_is_error_not_panic() {
    let tmp = TempDir::new("corrupt");

    let garbage = tmp.path("sampah.wav");
    fs::write(&garbage, b"ini bukan file wav sama sekali").expect("tulis");
    let err = load_wav(&garbage, note(60), VelocityLayer::Soft, 48_000).expect_err("sampah");
    assert!(matches!(err, SampleError::Corrupt { .. }), "{err:?}");

    // Salinan sample asli yang terpotong: header utuh, data kurang.
    let bytes = fs::read(c4_vl3()).expect("baca sample asli");
    let truncated = tmp.path("terpotong.wav");
    fs::write(&truncated, &bytes[..bytes.len() / 2]).expect("tulis");
    let err = load_wav(&truncated, note(60), VelocityLayer::Soft, 48_000).expect_err("terpotong");
    assert!(matches!(err, SampleError::Corrupt { .. }), "{err:?}");

    let bad_json = tmp.path("manifest.json");
    fs::write(&bad_json, "{ rusak").expect("tulis");
    let err = SampleBank::load_manifest(&bad_json, 48_000).expect_err("json rusak");
    assert!(matches!(err, SampleError::Manifest { .. }), "{err:?}");

    fs::write(&bad_json, r#"{"schema_version":2}"#).expect("tulis");
    let err = SampleBank::load_manifest(&bad_json, 48_000).expect_err("schema baru");
    assert!(
        matches!(err, SampleError::UnsupportedSchema { found: 2, .. }),
        "{err:?}"
    );
}

#[test]
fn sample_loader_rejects_unsupported_rate_length_and_silence() {
    let tmp = TempDir::new("reject");

    let low_rate = tmp.path("22k.wav");
    write_sine(&low_rate, spec(1, 22_050, false), 440.0, 0.5, 22_050);
    let err = load_wav(&low_rate, note(60), VelocityLayer::Soft, 48_000).expect_err("22,05 kHz");
    assert!(
        matches!(err, SampleError::UnsupportedSampleRate { rate: 22_050, .. }),
        "{err:?}"
    );

    let too_long = tmp.path("panjang.wav");
    write_sine(&too_long, spec(1, 44_100, false), 440.0, 0.5, 44_100 * 11);
    let err = load_wav(&too_long, note(60), VelocityLayer::Soft, 48_000).expect_err("11 detik");
    assert!(matches!(err, SampleError::InvalidLength { .. }), "{err:?}");

    let silent = tmp.path("senyap.wav");
    write_sine(&silent, spec(2, 48_000, true), 440.0, 0.0, 4_800);
    let err = load_wav(&silent, note(60), VelocityLayer::Soft, 48_000).expect_err("senyap");
    assert!(matches!(err, SampleError::Silent { .. }), "{err:?}");

    let err = load_wav(&c4_vl3(), note(60), VelocityLayer::Soft, 22_050).expect_err("target");
    assert!(
        matches!(err, SampleError::UnsupportedTargetRate { rate: 22_050 }),
        "{err:?}"
    );
}

#[test]
fn sample_loader_resamples_mono_44k_sine_accurately() {
    let tmp = TempDir::new("sine");
    let path = tmp.path("sine.wav");
    // 0,5 detik sine 1 kHz mono 16-bit @ 44,1 kHz.
    write_sine(&path, spec(1, 44_100, false), 1_000.0, 0.5, 22_050);
    let s = load_wav(&path, note(60), VelocityLayer::Hard, ENGINE_SAMPLE_RATE).expect("dimuat");

    assert_eq!(s.sample_rate(), 48_000);
    assert_eq!(s.frames(), 24_000);
    let target = 10f32.powf(TARGET_PEAK_DBFS / 20.0);
    assert!((s.peak() - target).abs() < 1e-4);

    let data = s.data();
    let mut max_err = 0.0f32;
    // Lewati tepi (kernel 16 tap) dan bandingkan dengan sine ideal @ 48 kHz.
    for n in 100..s.frames() - 100 {
        let ideal = target * (2.0 * PI * 1_000.0 * n as f32 / 48_000.0).sin();
        let (l, r) = (data[2 * n], data[2 * n + 1]);
        assert_eq!(l, r, "mono harus diduplikasi ke L dan R");
        max_err = max_err.max((l - ideal).abs());
    }
    assert!(
        dbfs(max_err) < -60.0,
        "error resampling {} dBFS",
        dbfs(max_err)
    );
}

#[test]
fn sample_loader_keeps_48k_length_without_resampling() {
    let tmp = TempDir::new("passthrough");
    let path = tmp.path("48k.wav");
    write_sine(&path, spec(2, 48_000, true), 440.0, 0.9, 9_600);
    let s = load_wav(&path, note(72), VelocityLayer::Soft, ENGINE_SAMPLE_RATE).expect("dimuat");
    assert_eq!(s.frames(), 9_600);
    assert_eq!(s.root(), note(72));
    assert!(dbfs(s.peak()) <= -0.1);
}
