//! Test envelope, smoothed gain, dan mixer (P1-004). Tanpa perangkat audio.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use pino_audio::{
    load_wav, Engine, Envelope, EnvelopeConfig, EnvelopeStage, SampleBank, VelocityLayer,
    MAX_VOICES,
};
use pino_core::{natural_14, NoteId};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("pino-env-{}-{name}-{id}", std::process::id()));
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

/// WAV 2 detik: 10 ms ramp dari 0 ke 0.8 lalu konstan 0.8 (stereo 16-bit).
fn write_ramp_wave(path: &std::path::Path, sample_rate: u32) {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let frames = (sample_rate as usize) * 2;
    let mut w = hound::WavWriter::create(path, spec).expect("buat wav");
    for n in 0..frames {
        let x = if n < 480 { 0.8 * n as f32 / 480.0 } else { 0.8 };
        let v = (x * 32767.0) as i16;
        w.write_sample(v).expect("tulis L");
        w.write_sample(v).expect("tulis R");
    }
    w.finalize().expect("finalize wav");
}

fn make_bank(target_rate: u32) -> SampleBank {
    let tmp = TempDir::new("bank");
    let path = tmp.path("ramp.wav");
    write_ramp_wave(&path, target_rate);
    let soft = load_wav(&path, note(60), VelocityLayer::Soft, target_rate).expect("muat soft");
    let hard = load_wav(&path, note(60), VelocityLayer::Hard, target_rate).expect("muat hard");
    SampleBank::from_samples(vec![soft, hard]).expect("susun bank")
}

fn max_delta_left(buf: &[f32], previous: &mut f32) -> f32 {
    let mut worst: f32 = 0.0;
    for frame in buf.as_chunks::<2>().0 {
        let x = frame[0];
        worst = worst.max((x - *previous).abs());
        *previous = x;
    }
    worst
}

#[test]
fn envelope_gain_renders_finite_and_bounded_with_32_voices() {
    let mut engine = Engine::new(make_bank(48_000));
    let notes = natural_14();
    for i in 0..64 {
        engine.note_on(notes[i % notes.len()], 127);
    }
    assert!(engine.active_voices() <= MAX_VOICES);
    let mut buf = vec![0.0f32; 2 * 1024];
    for _ in 0..24 {
        engine.process(&mut buf);
        assert!(buf.iter().all(|x| x.is_finite()));
        assert!(buf.iter().all(|&x| (-1.0..=1.0).contains(&x)));
    }
}

#[test]
fn envelope_gain_range_default_and_clamp() {
    let mut engine = Engine::new(make_bank(48_000));
    assert_eq!(engine.master_gain_db(), -6.0);
    engine.set_master_gain_db(5.0);
    assert_eq!(engine.master_gain_db(), 0.0);
    engine.set_master_gain_db(-90.0);
    assert_eq!(engine.master_gain_db(), -60.0);
}

#[test]
fn envelope_gain_muted_minus_60_db_outputs_exact_zero() {
    let mut engine = Engine::new(make_bank(48_000));
    engine.note_on(note(60), 127);
    engine.set_master_gain_db(-60.0);
    let mut buf = vec![0.0f32; 2 * 512];
    engine.process(&mut buf);
    assert!(buf.iter().any(|&x| x != 0.0));
    for _ in 0..30 {
        engine.process(&mut buf);
    }
    engine.process(&mut buf);
    assert!(buf.iter().all(|&x| x == 0.0), "mute harus tepat 0");
}

#[test]
fn envelope_gain_release_returns_voice_to_pool_with_zero() {
    let mut engine = Engine::new(make_bank(48_000));
    engine.set_reverb_mix(0.0);
    let n = note(60);
    engine.note_on(n, 127);
    let mut buf = vec![0.0f32; 2 * 512];
    engine.process(&mut buf);
    engine.note_off(n);
    let mut rel = vec![0.0f32; 2 * 40_000];
    engine.process(&mut rel);
    assert_eq!(engine.active_voices(), 0);
    let mut tail = vec![0.0f32; 2 * 128];
    engine.process(&mut tail);
    assert!(tail.iter().all(|&x| x == 0.0));
}

#[test]
fn envelope_gain_master_change_has_no_zipper() {
    const ZIPPER_MAX_DELTA: f32 = 0.01;
    let mut engine = Engine::new(make_bank(48_000));
    engine.note_on(note(60), 127);
    let mut buf = vec![0.0f32; 2 * 512];
    for _ in 0..6 {
        engine.process(&mut buf);
    }
    let mut prev = buf[buf.len() - 2];
    let mut worst: f32 = 0.0;
    engine.set_master_gain_db(0.0);
    for _ in 0..20 {
        engine.process(&mut buf);
        worst = worst.max(max_delta_left(&buf, &mut prev));
    }
    engine.set_master_gain_db(-60.0);
    for _ in 0..40 {
        engine.process(&mut buf);
        worst = worst.max(max_delta_left(&buf, &mut prev));
    }
    assert!(
        worst < ZIPPER_MAX_DELTA,
        "zipper saat gain berubah: {worst}"
    );
}

#[test]
fn envelope_gain_note_off_has_no_discontinuity() {
    const MAX_DELTA: f32 = 0.01;
    let mut engine = Engine::new(make_bank(48_000));
    let n = note(60);
    engine.note_on(n, 127);
    let mut buf = vec![0.0f32; 2 * 512];
    for _ in 0..4 {
        engine.process(&mut buf);
    }
    let mut prev = buf[buf.len() - 2];
    let mut worst: f32 = 0.0;
    engine.note_off(n);
    for _ in 0..20 {
        engine.process(&mut buf);
        worst = worst.max(max_delta_left(&buf, &mut prev));
    }
    assert!(worst < MAX_DELTA, "diskontinuitas note-off: {worst}");
}

#[test]
fn envelope_gain_stealing_has_no_discontinuity() {
    const MAX_DELTA: f32 = 0.01;
    let mut engine = Engine::new(make_bank(48_000));
    let notes = natural_14();
    for i in 0..MAX_VOICES {
        engine.note_on(notes[i % notes.len()], 100);
    }
    let mut buf = vec![0.0f32; 2 * 512];
    for _ in 0..8 {
        engine.process(&mut buf);
    }
    let mut prev = buf[buf.len() - 2];
    let mut worst: f32 = 0.0;
    for round in 0..20 {
        engine.note_on(notes[round % notes.len()], 100);
        engine.process(&mut buf);
        worst = worst.max(max_delta_left(&buf, &mut prev));
    }
    assert!(engine.voice_drops() > 0);
    assert!(worst < MAX_DELTA, "diskontinuitas stealing: {worst}");
}

#[test]
fn envelope_gain_adsr_is_stable_and_reaches_zero_exactly() {
    let cfg = EnvelopeConfig {
        attack_ms: 2.0,
        decay_ms: 4.0,
        sustain: 0.7,
        release_ms: 10.0,
    };
    let mut env = Envelope::new(cfg);
    env.note_on(1000);
    let a1 = env.next_sample();
    assert!(a1 > 0.0 && a1 < 1.0);
    let a2 = env.next_sample();
    assert!((a2 - 1.0).abs() < 1e-6);
    let mut last = a2;
    for _ in 0..4 {
        last = env.next_sample();
        assert!(last.is_finite());
    }
    assert_eq!(env.stage(), EnvelopeStage::Sustain);
    assert!((env.level() - 0.7).abs() < 1e-6);
    env.note_off(1000);
    for _ in 0..10 {
        last = env.next_sample();
        assert!(last.is_finite());
    }
    assert_eq!(last, 0.0);
    assert_eq!(env.stage(), EnvelopeStage::Idle);
    assert_eq!(env.next_sample(), 0.0);

    let mut env2 = Envelope::new(cfg);
    env2.note_on(1000);
    let mid = env2.next_sample();
    assert!(mid > 0.0 && mid < 1.0);
    env2.note_off(1000);
    for _ in 0..10 {
        let _ = env2.next_sample();
    }
    assert_eq!(env2.level(), 0.0);
    assert_eq!(env2.stage(), EnvelopeStage::Idle);

    let defaults = EnvelopeConfig::default();
    assert_eq!(defaults.attack_ms, 0.0);
    assert_eq!(defaults.decay_ms, 0.0);
    assert_eq!(defaults.sustain, 1.0);
    assert_eq!(defaults.release_ms, 260.0);
}
