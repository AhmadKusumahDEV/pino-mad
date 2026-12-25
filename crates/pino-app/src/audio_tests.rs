use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use pino_audio::{Engine, SampleBank};
use pino_audio_io::{apply_command, AudioCommand};
use pino_core::settings::{DEFAULT_MASTER_DB, DEFAULT_REVERB};
use pino_core::NoteId;
use pino_input::VelocityCurve;
use pino_ui::{AudioMessage, MidiStatus};

use super::*;
use crate::worker::{volume_ramp_duration, WorkerCore, WorkerEvent, MUTE_RAMP_SETTLE};

fn shared_state(wake: Wake, master_db: f32, reverb_mix: f32) -> SharedState {
    SharedState {
        wake: Arc::clone(&wake),
        status: Arc::new(Mutex::new(AudioStatus::Loading)),
        midi_shared: Arc::new(MidiShared::new(wake)),
        pressed: Arc::new(PressedSnapshot::default()),
        midi_note_events: Arc::new(AtomicU64::new(0)),
        velocity_curve: Arc::new(AtomicU8::new(CURVE_LINEAR)),
        sustain_active: Arc::new(AtomicBool::new(false)),
        midi_sustain_active: Arc::new(AtomicBool::new(false)),
        master_db: Arc::new(AtomicU32::new(master_db.to_bits())),
        reverb_mix: Arc::new(AtomicU32::new(reverb_mix.to_bits())),
        ui_overflow: Arc::new(AtomicBool::new(false)),
        midi_overflow: Arc::new(AtomicBool::new(false)),
        diagnostics: Arc::new(MidiDiagnostics::new()),
    }
}

fn wake_counter() -> (Wake, Arc<AtomicUsize>) {
    let count = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&count);
    let wake: Wake = Arc::new(move || {
        counter.fetch_add(1, Ordering::Relaxed);
    });
    (wake, count)
}

#[test]
fn status_retry_helper_only_accepts_failed_state() {
    let status = Arc::new(Mutex::new(AudioStatus::Failed("gagal".to_string())));
    let (wake, wake_count) = wake_counter();
    assert!(!publish_status(
        &status,
        AudioStatus::Failed("gagal".to_string()),
        &wake
    ));
    assert_eq!(wake_count.load(Ordering::Relaxed), 0);
    assert!(publish_status(&status, AudioStatus::Loading, &wake));
    assert_eq!(status.lock().unwrap().clone(), AudioStatus::Loading);
    assert_eq!(wake_count.load(Ordering::Relaxed), 1);
    assert_eq!(MidiStatus::NoDevice, MidiStatus::default());
}

#[test]
fn worker_wake_only_fires_on_snapshot_sustain_or_midi_sustain_changes() {
    let (wake, wake_count) = wake_counter();
    let shared = shared_state(wake, DEFAULT_MASTER_DB, DEFAULT_REVERB);
    let mut core = WorkerCore::new(DEFAULT_MASTER_DB, DEFAULT_REVERB);
    core.set_active_device(Some(1));
    let mut last_pressed = [u64::MAX; 2];
    let mut last_sustain = !core.sustain_active();
    let mut last_midi_sustain = !core.midi_sustain_active();
    let mut last_core_notes = 0;
    let mut published_notes = 0;
    let mut sync = |core: &WorkerCore| {
        sync_shared(
            core,
            &shared,
            &mut last_pressed,
            &mut last_sustain,
            &mut last_midi_sustain,
            &mut last_core_notes,
            &mut published_notes,
        );
    };
    sync(&core);
    let initial = wake_count.load(Ordering::Relaxed);
    assert_eq!(initial, 3, "pressed, sustain, dan MIDI sustain diumumkan");
    sync(&core);
    assert_eq!(
        wake_count.load(Ordering::Relaxed),
        initial,
        "tidak bangun saat state tidak berubah"
    );

    let mut core_note = Vec::new();
    core.handle_event(
        WorkerEvent::Midi {
            device: 1,
            event: pino_input::MidiEvent::NoteOn {
                channel: 0,
                note: NoteId::new(60).unwrap(),
                velocity: 100,
            },
        },
        &mut |command| core_note.push(command),
    );
    assert!(core_note.is_empty());
    sync(&core);
    assert_eq!(wake_count.load(Ordering::Relaxed), initial + 1);
    let after_note = wake_count.load(Ordering::Relaxed);
    sync(&core);
    assert_eq!(wake_count.load(Ordering::Relaxed), after_note);
    assert_eq!(shared.midi_note_events.load(Ordering::Acquire), 0);

    let mut sustain_commands = Vec::new();
    core.handle_event(
        WorkerEvent::Midi {
            device: 1,
            event: pino_input::MidiEvent::Sustain {
                channel: 0,
                active: true,
            },
        },
        &mut |command| sustain_commands.push(command),
    );
    assert!(sustain_commands.is_empty());
    sync(&core);
    assert_eq!(wake_count.load(Ordering::Relaxed), after_note + 2);
    assert!(shared.sustain_active.load(Ordering::Acquire));
    assert!(shared.midi_sustain_active.load(Ordering::Acquire));
}

#[test]
fn sync_controls_applies_ui_volume_and_reverb_before_ready_and_while_ready() {
    let (wake, _) = wake_counter();
    let shared = shared_state(wake, DEFAULT_MASTER_DB, DEFAULT_REVERB);
    let mut core = WorkerCore::new(DEFAULT_MASTER_DB, DEFAULT_REVERB);
    let mut last_curve = VelocityCurve::Linear;
    let mut last_master = DEFAULT_MASTER_DB;
    let mut last_reverb = DEFAULT_REVERB;

    shared
        .master_db
        .store((-60.0f32).to_bits(), Ordering::Release);
    shared.reverb_mix.store(0.0f32.to_bits(), Ordering::Release);
    let mut dropped = Vec::new();
    sync_controls(
        &mut core,
        &shared,
        &mut last_curve,
        &mut last_master,
        &mut last_reverb,
        &mut |command| dropped.push(command),
    );
    assert!(
        dropped.is_empty(),
        "belum siap tidak boleh mengirim ke host"
    );
    assert_eq!(core.master_gain_db(), -60.0);
    assert_eq!(core.reverb_mix(), 0.0);
    assert_eq!(last_master, -60.0);
    assert_eq!(last_reverb, 0.0);

    let mut startup = Vec::new();
    let now = Instant::now();
    core.set_audio_ready(true, now, &mut |command| startup.push(command));
    assert_eq!(
        startup,
        vec![
            AudioCommand::SetMasterGainDb(-60.0),
            AudioCommand::SetReverbMix(0.0),
            AudioCommand::Sustain(false),
        ]
    );

    shared
        .master_db
        .store((-12.0f32).to_bits(), Ordering::Release);
    shared.reverb_mix.store(0.4f32.to_bits(), Ordering::Release);
    let mut live = Vec::new();
    sync_controls(
        &mut core,
        &shared,
        &mut last_curve,
        &mut last_master,
        &mut last_reverb,
        &mut |command| live.push(command),
    );
    assert_eq!(
        live,
        vec![
            AudioCommand::SetMasterGainDb(-12.0),
            AudioCommand::SetReverbMix(0.4),
        ]
    );
}

#[test]
fn app_audio_send_remembers_mix_without_worker_channel() {
    let (wake, _) = wake_counter();
    let shared = Arc::new(shared_state(wake, DEFAULT_MASTER_DB, DEFAULT_REVERB));
    let mut audio = AppAudio {
        shared: Arc::clone(&shared),
        events: None,
        control: None,
        worker: None,
        done: None,
        midi_service: None,
        preferred_midi: None,
    };
    audio.send(AudioMessage::SetMasterGainDb(-60.0));
    audio.send(AudioMessage::SetReverbMix(0.0));
    assert_eq!(
        f32::from_bits(shared.master_db.load(Ordering::Acquire)),
        -60.0
    );
    assert_eq!(
        f32::from_bits(shared.reverb_mix.load(Ordering::Acquire)),
        0.0
    );
}

#[test]
fn real_engine_is_exact_zero_from_first_sample_at_minus_60_db() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/manifest.json");
    let bank = SampleBank::load_manifest(&manifest, 48_000).expect("manifest sample");
    let mut engine = Engine::new(bank);
    apply_command(&mut engine, AudioCommand::SetMasterGainDb(-60.0));
    apply_command(&mut engine, AudioCommand::SetReverbMix(0.0));

    let settle = volume_ramp_duration(-60.0, 0.0);
    assert_eq!(settle, MUTE_RAMP_SETTLE);
    let frames = (48_000.0_f64 * settle.as_secs_f64()).ceil() as usize;
    let mut silence = vec![0.0f32; frames * 2];
    engine.process(&mut silence);

    apply_command(
        &mut engine,
        AudioCommand::NoteOn {
            note: 60,
            velocity: 127,
        },
    );
    assert_eq!(engine.active_voices(), 1, "nada C4 harus punya sample");
    let mut first = vec![0.0f32; 2 * 512];
    engine.process(&mut first);
    let peak = first.iter().fold(0.0f32, |peak, x| peak.max(x.abs()));
    assert_eq!(peak, 0.0, "keluaran harus tepat 0 sejak sampel pertama");
}
