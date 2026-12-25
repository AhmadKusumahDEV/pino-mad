//! Test sustain engine (P3-004). Tanpa perangkat audio.

use std::f32::consts::PI;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use pino_audio::{load_wav, Engine, SampleBank, VelocityLayer, MAX_VOICES};
use pino_core::NoteId;

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("pino-sustain-{}-{name}-{id}", std::process::id()));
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

/// Sine 1 Hz tiga detik: delta antar-sample kecil sehingga lompatan mudah diukur.
fn write_slow_sine(path: &std::path::Path, sample_rate: u32) {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let frames = sample_rate as usize * 3;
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

/// Engine dengan reverb disetel ke 0 dan sudah tenang, sehingga sisa output
/// hanya berasal dari voice.
fn settled_engine() -> Engine {
    let mut engine = Engine::new(test_bank(48_000));
    engine.set_reverb_mix(0.0);
    let mut settle = vec![0.0f32; 2 * 48_000];
    engine.process(&mut settle);
    engine
}

fn render(engine: &mut Engine, frames: usize) -> Vec<f32> {
    let mut buffer = vec![0.0f32; frames * 2];
    engine.process(&mut buffer);
    assert!(buffer.iter().all(|x| x.is_finite()));
    buffer
}

fn is_audible(buffer: &[f32]) -> bool {
    buffer.iter().any(|x| x.abs() > 1e-3)
}

fn assert_silent(buffer: &[f32]) {
    assert!(buffer.iter().all(|&x| x == 0.0), "output harus tepat nol");
}

#[test]
fn sustain_holds_released_note_until_pedal_up_then_returns_silent_pool() {
    let mut engine = settled_engine();
    engine.set_sustain(true);
    engine.note_on(note(60), 100);
    render(&mut engine, 256);
    engine.note_off(note(60));
    assert_eq!(engine.active_voices(), 1);

    let held = render(&mut engine, 24_000);
    assert_eq!(engine.active_voices(), 1, "voice harus ditahan sustain");
    assert!(is_audible(&held), "nada yang ditahan harus tetap berbunyi");

    engine.set_sustain(false);
    assert!(!engine.sustain_active());
    render(&mut engine, 16_000);
    assert_eq!(
        engine.active_voices(),
        0,
        "semua voice harus kembali ke pool"
    );
    let tail = render(&mut engine, 512);
    assert_silent(&tail);
}

#[test]
fn sustain_off_keeps_other_pressed_note_sounding() {
    let mut engine = settled_engine();
    engine.set_sustain(true);
    engine.note_on(note(60), 100);
    engine.note_on(note(64), 100);
    render(&mut engine, 256);
    engine.note_off(note(60));
    render(&mut engine, 1_000);

    engine.set_sustain(false);
    render(&mut engine, 16_000);
    assert_eq!(
        engine.active_voices(),
        1,
        "nada yang tombolnya ditekan tetap ada"
    );
    let sounding = render(&mut engine, 512);
    assert!(
        is_audible(&sounding),
        "nada yang masih ditekan harus tetap berbunyi"
    );

    engine.note_off(note(64));
    render(&mut engine, 16_000);
    assert_eq!(engine.active_voices(), 0);
}

#[test]
fn sustain_on_after_release_does_not_revive_releasing_voice() {
    let mut engine = settled_engine();
    engine.note_on(note(60), 100);
    render(&mut engine, 256);
    engine.note_off(note(60));
    engine.set_sustain(true);
    assert!(engine.sustain_active());
    assert_eq!(engine.active_voices(), 1);

    render(&mut engine, 16_000);
    assert_eq!(
        engine.active_voices(),
        0,
        "voice Releasing tidak boleh hidup lagi"
    );
    assert_silent(&render(&mut engine, 512));
}

#[test]
fn sustain_same_value_repeatedly_has_no_effect() {
    let mut engine = settled_engine();
    engine.set_sustain(true);
    engine.note_on(note(60), 100);
    render(&mut engine, 256);
    engine.note_off(note(60));

    for _ in 0..5 {
        engine.set_sustain(true);
    }
    let held = render(&mut engine, 16_000);
    assert_eq!(
        engine.active_voices(),
        1,
        "set_sustain(true) berulang tidak melepas"
    );
    assert!(is_audible(&held));

    engine.set_sustain(false);
    engine.set_sustain(false);
    render(&mut engine, 16_000);
    assert_eq!(engine.active_voices(), 0);

    engine.note_on(note(64), 100);
    render(&mut engine, 256);
    for _ in 0..5 {
        engine.set_sustain(false);
    }
    let sounding = render(&mut engine, 16_000);
    assert_eq!(
        engine.active_voices(),
        1,
        "set_sustain(false) berulang tidak melepas nada aktif"
    );
    assert!(is_audible(&sounding));
    engine.all_notes_off();
    render(&mut engine, 16_000);
    assert_eq!(engine.active_voices(), 0);
}

#[test]
fn repeated_note_while_held_releases_old_voice_but_not_pressed_older_voice() {
    let mut engine = settled_engine();
    engine.set_sustain(true);
    engine.note_on(note(60), 100);
    render(&mut engine, 256);
    engine.note_off(note(60));
    engine.note_on(note(60), 100);
    assert_eq!(engine.active_voices(), 2);

    render(&mut engine, 16_000);
    assert_eq!(
        engine.active_voices(),
        1,
        "versi lama harus selesai release"
    );
    engine.note_off(note(60));
    engine.set_sustain(false);
    render(&mut engine, 16_000);
    assert_eq!(engine.active_voices(), 0);

    let mut engine = settled_engine();
    engine.set_sustain(true);
    engine.note_on(note(60), 100);
    engine.note_on(note(60), 100);
    assert_eq!(engine.active_voices(), 2);
    render(&mut engine, 16_000);
    assert_eq!(
        engine.active_voices(),
        2,
        "voice yang tombolnya masih ditekan tidak boleh dilepas"
    );
    engine.note_off(note(60));
    engine.set_sustain(false);
    render(&mut engine, 16_000);
    assert_eq!(engine.active_voices(), 0);
}

#[test]
fn stealing_pending_note_released_during_sustain_starts_held() {
    let mut engine = settled_engine();
    for _ in 0..MAX_VOICES {
        engine.note_on(note(60), 100);
    }
    render(&mut engine, 256);
    assert_eq!(engine.active_voices(), MAX_VOICES);

    engine.set_sustain(true);
    engine.note_on(note(62), 100);
    assert_eq!(engine.voice_drops(), 1);
    engine.note_off(note(62));

    render(&mut engine, 512);
    assert_eq!(
        engine.active_voices(),
        MAX_VOICES,
        "nada tertunda di Stealing harus tetap dimulai"
    );
    render(&mut engine, 24_000);
    assert_eq!(
        engine.active_voices(),
        MAX_VOICES,
        "nada baru harus berstatus ditahan"
    );

    engine.set_sustain(false);
    render(&mut engine, 16_000);
    assert_eq!(engine.active_voices(), MAX_VOICES - 1);
    engine.all_notes_off();
    render(&mut engine, 16_000);
    assert_eq!(engine.active_voices(), 0);
}

#[test]
fn all_notes_off_turns_off_sustain_and_releases_held_and_pending_voices() {
    let mut engine = settled_engine();
    engine.set_sustain(true);
    engine.note_on(note(60), 100);
    engine.note_on(note(62), 100);
    render(&mut engine, 256);
    engine.note_off(note(60));
    engine.note_off(note(62));
    assert_eq!(engine.active_voices(), 2);

    engine.all_notes_off();
    assert!(
        !engine.sustain_active(),
        "all-notes-off harus mematikan sustain"
    );
    render(&mut engine, 16_000);
    assert_eq!(engine.active_voices(), 0);
    assert_silent(&render(&mut engine, 512));

    engine.note_on(note(64), 100);
    render(&mut engine, 256);
    engine.note_off(note(64));
    render(&mut engine, 16_000);
    assert_eq!(
        engine.active_voices(),
        0,
        "note-off setelah all-notes-off normal"
    );

    engine.set_sustain(true);
    for _ in 0..MAX_VOICES {
        engine.note_on(note(67), 100);
    }
    render(&mut engine, 256);
    engine.note_on(note(69), 100);
    engine.note_off(note(69));
    assert_eq!(engine.active_voices(), MAX_VOICES);
    engine.all_notes_off();
    render(&mut engine, 16_000);
    assert_eq!(
        engine.active_voices(),
        0,
        "pending Stealing harus dibatalkan"
    );
    assert_silent(&render(&mut engine, 512));
}

#[test]
fn full_32_voices_with_sustain_return_to_pool_after_pedal_up() {
    let mut engine = settled_engine();
    engine.set_sustain(true);
    for _ in 0..MAX_VOICES {
        engine.note_on(note(60), 100);
    }
    render(&mut engine, 256);
    for _ in 0..MAX_VOICES {
        engine.note_off(note(60));
    }

    let held = render(&mut engine, 16_000);
    assert_eq!(engine.active_voices(), MAX_VOICES);
    assert!(is_audible(&held));
    render(&mut engine, 24_000);
    assert_eq!(engine.active_voices(), MAX_VOICES);

    engine.set_sustain(false);
    render(&mut engine, 16_000);
    assert_eq!(engine.active_voices(), 0);
    assert_silent(&render(&mut engine, 512));
}

#[test]
fn sustain_release_has_no_sample_jump() {
    let mut engine = settled_engine();
    engine.set_sustain(true);
    engine.note_on(note(60), 100);
    let mut block = render(&mut engine, 256);
    let mut previous = block[block.len() - 2];
    let mut max_delta = 0.0f32;

    engine.note_off(note(60));
    engine.set_sustain(false);
    for _ in 0..80 {
        block = render(&mut engine, 256);
        for frame in block.as_chunks::<2>().0 {
            max_delta = max_delta.max((frame[0] - previous).abs());
            previous = frame[0];
        }
    }
    assert_eq!(engine.active_voices(), 0);
    assert!(
        max_delta < 0.01,
        "lonjakan sampel {max_delta} saat sustain dilepas"
    );
}
