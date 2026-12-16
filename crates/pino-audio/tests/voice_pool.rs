//! Test voice pool (P1-003). Tidak butuh perangkat audio.

use std::f32::consts::PI;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use pino_audio::{load_wav, Engine, SampleBank, VelocityLayer, MAX_VOICES};
use pino_core::{natural_14, NoteId};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

/// Folder temp unik per test; dihapus ketika di-drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("pino-voice-{}-{name}-{id}", std::process::id()));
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

fn note(value: u8) -> NoteId {
    NoteId::new(value).expect("nada valid")
}

/// Sine 1 Hz satu detik. Frekuensi rendah membuat delta antar-sample kecil,
/// sehingga diskontinuitas akibat voice stealing mudah diukur.
fn write_slow_sine(path: &Path, sample_rate: u32) {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let frames = sample_rate as usize;
    let mut writer = hound::WavWriter::create(path, spec).expect("buat wav");
    for n in 0..frames {
        let x = 0.8 * (2.0 * PI * n as f32 / sample_rate as f32).sin();
        let value = (x * 32767.0) as i16;
        writer.write_sample(value).expect("tulis L");
        writer.write_sample(value).expect("tulis R");
    }
    writer.finalize().expect("finalize wav");
}

fn test_bank(target_rate: u32) -> SampleBank {
    let tmp = TempDir::new("bank");
    let path = tmp.path("sine.wav");
    write_slow_sine(&path, target_rate);
    let soft = load_wav(&path, note(60), VelocityLayer::Soft, target_rate).expect("muat soft");
    let hard = load_wav(&path, note(60), VelocityLayer::Hard, target_rate).expect("muat hard");
    SampleBank::from_samples(vec![soft, hard]).expect("susun bank")
}

#[test]
fn voice_pool_handles_64_note_ons_and_never_exceeds_32() {
    let mut engine = Engine::new(test_bank(48_000));
    let notes = natural_14();
    for i in 0..64 {
        let velocity = if i % 2 == 0 { 40 } else { 100 };
        engine.note_on(notes[i % notes.len()], velocity);
        assert!(
            engine.active_voices() <= MAX_VOICES,
            "{} voice aktif",
            engine.active_voices()
        );
    }
    assert_eq!(engine.active_voices(), MAX_VOICES);
    assert_eq!(engine.voice_drops(), (64 - MAX_VOICES) as u32);
}

#[test]
fn voice_pool_note_off_after_steal_is_ignored() {
    let mut engine = Engine::new(test_bank(48_000));
    let n = note(60);
    for _ in 0..=MAX_VOICES {
        engine.note_on(n, 100);
    }
    assert_eq!(engine.voice_drops(), 1);

    engine.note_off(n);
    engine.note_off(n);

    let mut output = [0.0f32; 512];
    engine.process(&mut output);
    assert!(output.iter().all(|x| x.is_finite()));
    assert!(engine.active_voices() <= MAX_VOICES);
}

#[test]
fn voice_pool_returns_voice_after_release() {
    let mut engine = Engine::new(test_bank(48_000));
    let n = note(60);
    engine.note_on(n, 100);

    let mut output = [0.0f32; 256];
    engine.process(&mut output);
    assert_eq!(engine.active_voices(), 1);

    engine.note_off(n);
    assert_eq!(engine.active_voices(), 1);

    // Release default 260 ms @ 48 kHz = 12.480 frame; render 16.384 frame (32.768 float).
    let mut release = vec![0.0f32; 32_768];
    engine.process(&mut release);
    assert_eq!(engine.active_voices(), 0);
    assert!(release.iter().all(|x| x.is_finite()));
}

#[test]
fn voice_pool_stealing_fades_without_discontinuity() {
    let mut engine = Engine::new(test_bank(48_000));
    let notes = natural_14();
    for i in 0..MAX_VOICES {
        engine.note_on(notes[i % notes.len()], 100);
    }

    let mut block = [0.0f32; 256];
    let mut max_delta = 0.0f32;
    let mut previous = 0.0f32;

    // Settle awal, lalu picu stealing di antara blok.
    for round in 0..24 {
        engine.process(&mut block);
        let (frames, _) = block.as_chunks::<2>();
        for frame in frames {
            let x = frame[0];
            max_delta = max_delta.max((x - previous).abs());
            previous = x;
        }
        if round >= 4 {
            let n = notes[(round - 4) % notes.len()];
            engine.note_on(n, 100);
        }
    }

    assert!(engine.voice_drops() > 0, "tidak ada voice yang di-steal");
    assert!(
        max_delta < 0.05,
        "diskontinuitas {max_delta} melewati threshold"
    );
    assert!(block.iter().all(|x| x.is_finite()));
}

#[test]
fn voice_pool_renders_at_44k() {
    let mut engine = Engine::new(test_bank(44_100));
    assert_eq!(engine.sample_rate(), 44_100);
    engine.note_on(note(60), 90);

    let mut output = [0.0f32; 256];
    engine.process(&mut output);
    assert_eq!(engine.active_voices(), 1);
    assert!(output.iter().all(|x| x.is_finite()));
}
