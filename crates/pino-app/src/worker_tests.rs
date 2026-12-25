use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use pino_audio_io::AudioCommand;
use pino_core::settings::{DEFAULT_MASTER_DB, DEFAULT_REVERB};
use pino_input::{MidiDiagnostics, MidiEvent};
use pino_ui::AudioMessage;

use super::*;

fn note(value: u8) -> NoteId {
    NoteId::new(value).expect("nomor MIDI valid")
}

fn default_core() -> WorkerCore {
    WorkerCore::new(DEFAULT_MASTER_DB, DEFAULT_REVERB)
}

fn midi_note_on(device: u16, channel: u8, value: u8, velocity: u8) -> WorkerEvent {
    WorkerEvent::Midi {
        device,
        event: MidiEvent::NoteOn {
            channel,
            note: note(value),
            velocity,
        },
    }
}

fn midi_note_off(device: u16, channel: u8, value: u8) -> WorkerEvent {
    WorkerEvent::Midi {
        device,
        event: MidiEvent::NoteOff {
            channel,
            note: note(value),
        },
    }
}

fn midi_sustain(device: u16, channel: u8, active: bool) -> WorkerEvent {
    WorkerEvent::Midi {
        device,
        event: MidiEvent::Sustain { channel, active },
    }
}

fn send_event(core: &mut WorkerCore, event: WorkerEvent) -> Vec<AudioCommand> {
    let mut out = Vec::new();
    core.handle_event(event, &mut |command| out.push(command));
    out
}

fn set_ready_at(core: &mut WorkerCore, ready: bool, now: Instant) -> Vec<AudioCommand> {
    let mut out = Vec::new();
    core.set_audio_ready(ready, now, &mut |command| out.push(command));
    out
}

fn set_ready(core: &mut WorkerCore, ready: bool) -> Vec<AudioCommand> {
    set_ready_at(core, ready, Instant::now())
}

fn midi_overflow(core: &mut WorkerCore) -> Vec<AudioCommand> {
    let mut out = Vec::new();
    core.handle_midi_overflow(&mut |command| out.push(command));
    out
}

fn ui_overflow(core: &mut WorkerCore) -> Vec<AudioCommand> {
    let mut out = Vec::new();
    core.handle_ui_overflow(&mut |command| out.push(command));
    out
}

fn ready_commands(sustain: bool) -> Vec<AudioCommand> {
    vec![
        AudioCommand::SetMasterGainDb(DEFAULT_MASTER_DB),
        AudioCommand::SetReverbMix(DEFAULT_REVERB),
        AudioCommand::Sustain(sustain),
    ]
}

#[test]
fn copy_event_and_snapshot_round_trip() {
    fn assert_copy<T: Copy>() {}
    assert_copy::<WorkerEvent>();
    assert_copy::<MidiEvent>();

    let snapshot = PressedSnapshot::default();
    assert!(snapshot.load().is_empty());
    snapshot.store([1 << 60, 1 << 1]);
    let loaded = snapshot.load();
    assert!(loaded.contains(note(60)));
    assert!(loaded.contains(note(65)));
    assert!(!loaded.contains(note(62)));
    assert_eq!(loaded.bits(), [1 << 60, 1 << 1]);
}

#[test]
fn startup_order_puts_volume_and_reverb_before_sustain_and_notes() {
    let mut core = WorkerCore::new(-60.0, 0.0);
    core.set_active_device(Some(1));
    let now = Instant::now();

    assert!(send_event(&mut core, midi_note_on(1, 0, 60, 100)).is_empty());
    assert!(send_event(&mut core, midi_sustain(1, 0, true)).is_empty());
    assert_eq!(core.pressed_bits()[0] & (1 << 60), 1 << 60);

    assert_eq!(
        set_ready_at(&mut core, true, now),
        vec![
            AudioCommand::SetMasterGainDb(-60.0),
            AudioCommand::SetReverbMix(0.0),
            AudioCommand::Sustain(true),
        ]
    );
    assert_eq!(core.midi_note_events(), 0, "nada pra-siap tidak berbunyi");

    // Nada MIDI yang ditekan selama ramp juga ditahan dan tidak diputar ulang.
    assert!(send_event(&mut core, midi_note_on(1, 0, 64, 100)).is_empty());
    let ramp = volume_ramp_duration(-60.0, 0.0);
    assert_eq!(ramp, MUTE_RAMP_SETTLE);
    core.poll_volume_ramp(now + ramp - Duration::from_millis(1));
    assert!(send_event(&mut core, midi_note_off(1, 0, 64)).is_empty());
    core.poll_volume_ramp(now + ramp);
    assert!(send_event(&mut core, midi_note_off(1, 0, 60)).is_empty());
    assert_eq!(core.pressed_bits(), [0, 0]);
    assert_eq!(core.midi_note_events(), 0);

    // Setelah ramp selesai, nada MIDI baru langsung berbunyi.
    assert_eq!(
        send_event(&mut core, midi_note_on(1, 0, 67, 100)),
        vec![AudioCommand::NoteOn {
            note: 67,
            velocity: 100
        }]
    );
    assert_eq!(core.midi_note_events(), 1);
    assert_eq!(
        send_event(&mut core, midi_sustain(1, 0, false)),
        vec![AudioCommand::Sustain(false)]
    );
}

#[test]
fn retry_resends_last_volume_reverb_before_sustain() {
    let mut core = WorkerCore::new(-60.0, 0.0);
    let now = Instant::now();
    assert_eq!(
        set_ready_at(&mut core, true, now),
        vec![
            AudioCommand::SetMasterGainDb(-60.0),
            AudioCommand::SetReverbMix(0.0),
            AudioCommand::Sustain(false),
        ]
    );
    assert!(set_ready_at(&mut core, false, now).is_empty());
    core.reset_state();
    assert_eq!(
        set_ready_at(&mut core, true, now + Duration::from_secs(1)),
        vec![
            AudioCommand::SetMasterGainDb(-60.0),
            AudioCommand::SetReverbMix(0.0),
            AudioCommand::Sustain(false),
        ]
    );
}

#[test]
fn volume_reverb_changes_during_loading_and_failure_are_remembered() {
    let mut core = default_core();
    assert!(send_event(
        &mut core,
        WorkerEvent::Ui(AudioMessage::SetMasterGainDb(-60.0))
    )
    .is_empty());
    assert!(send_event(&mut core, WorkerEvent::Ui(AudioMessage::SetReverbMix(0.0))).is_empty());
    assert_eq!(core.master_gain_db(), -60.0);
    assert_eq!(core.reverb_mix(), 0.0);
    assert_eq!(
        set_ready(&mut core, true),
        vec![
            AudioCommand::SetMasterGainDb(-60.0),
            AudioCommand::SetReverbMix(0.0),
            AudioCommand::Sustain(false),
        ]
    );

    assert!(set_ready(&mut core, false).is_empty());
    assert!(send_event(
        &mut core,
        WorkerEvent::Ui(AudioMessage::SetMasterGainDb(-12.0))
    )
    .is_empty());
    assert!(send_event(&mut core, WorkerEvent::Ui(AudioMessage::SetReverbMix(0.5))).is_empty());
    core.reset_state();
    assert_eq!(
        set_ready(&mut core, true),
        vec![
            AudioCommand::SetMasterGainDb(-12.0),
            AudioCommand::SetReverbMix(0.5),
            AudioCommand::Sustain(false),
        ]
    );
}

#[test]
fn volume_and_reverb_changes_while_ready_emit_once() {
    let mut core = default_core();
    let _ = set_ready(&mut core, true);
    assert_eq!(
        send_event(
            &mut core,
            WorkerEvent::Ui(AudioMessage::SetMasterGainDb(-12.0))
        ),
        vec![AudioCommand::SetMasterGainDb(-12.0)]
    );
    assert!(send_event(
        &mut core,
        WorkerEvent::Ui(AudioMessage::SetMasterGainDb(-12.0))
    )
    .is_empty());
    assert_eq!(
        send_event(&mut core, WorkerEvent::Ui(AudioMessage::SetReverbMix(0.3))),
        vec![AudioCommand::SetReverbMix(0.3)]
    );
    assert!(send_event(&mut core, WorkerEvent::Ui(AudioMessage::SetReverbMix(0.3))).is_empty());
}

#[test]
fn default_mix_needs_no_ramp_and_non_mute_ramp_is_short() {
    let mut core = default_core();
    core.set_active_device(Some(1));
    let now = Instant::now();
    let _ = set_ready_at(&mut core, true, now);
    assert_eq!(
        send_event(&mut core, midi_note_on(1, 0, 60, 100)),
        vec![AudioCommand::NoteOn {
            note: 60,
            velocity: 100
        }],
        "mix default tidak perlu menahan nada"
    );
    assert_eq!(
        volume_ramp_duration(0.0, DEFAULT_REVERB),
        VOLUME_RAMP_SETTLE
    );
    assert_eq!(
        volume_ramp_duration(DEFAULT_MASTER_DB, 0.0),
        VOLUME_RAMP_SETTLE
    );
}

#[test]
fn loading_and_failed_audio_update_state_without_sounding_then_resync() {
    let mut core = default_core();
    core.set_active_device(Some(1));
    assert!(send_event(&mut core, midi_note_on(1, 0, 60, 100)).is_empty());
    assert!(send_event(&mut core, midi_sustain(1, 0, true)).is_empty());
    assert_eq!(core.pressed_bits()[0] & (1 << 60), 1 << 60);
    assert!(core.sustain_active());
    assert!(core.midi_sustain_active());
    assert_eq!(core.midi_note_events(), 0);

    // Siap: volume, reverb, lalu sustain sekarang; bukan NoteOn lama.
    assert_eq!(set_ready(&mut core, true), ready_commands(true));
    assert_eq!(core.midi_note_events(), 0);

    // Pelepasan sustain dan nada yang tidak pernah berbunyi tetap konsisten.
    assert_eq!(
        send_event(&mut core, midi_sustain(1, 0, false)),
        vec![AudioCommand::Sustain(false)]
    );
    assert!(!core.midi_sustain_active());
    assert!(send_event(&mut core, midi_note_off(1, 0, 60)).is_empty());
    assert_eq!(core.pressed_bits()[0] & (1 << 60), 0);

    // Nada baru saat siap benar-benar berbunyi dan dihitung.
    assert_eq!(
        send_event(&mut core, midi_note_on(1, 0, 60, 100)),
        vec![AudioCommand::NoteOn {
            note: 60,
            velocity: 100
        }]
    );
    assert_eq!(core.midi_note_events(), 1);
    assert_eq!(
        send_event(&mut core, midi_note_off(1, 0, 60)),
        vec![AudioCommand::NoteOff { note: 60 }]
    );

    // Gagal lalu siap lagi: urutan mix+sustain dikirim, tidak ada note lama.
    assert_eq!(send_event(&mut core, midi_note_on(1, 0, 62, 90)).len(), 1);
    assert!(set_ready(&mut core, false).is_empty());
    assert_eq!(set_ready(&mut core, true), ready_commands(false));
    assert!(send_event(&mut core, midi_note_off(1, 0, 62)).is_empty());
    assert_eq!(core.midi_note_events(), 2);
}

#[test]
fn retry_reset_clears_old_notes_sustain_and_keeps_midi_playable() {
    let mut core = default_core();
    core.set_active_device(Some(1));
    let _ = set_ready(&mut core, true);
    let _ = send_event(
        &mut core,
        WorkerEvent::Ui(AudioMessage::NoteOn {
            note: note(60),
            velocity: 92,
        }),
    );
    let _ = send_event(&mut core, midi_note_on(1, 0, 62, 100));
    let _ = send_event(&mut core, midi_sustain(1, 0, true));
    assert!(core.sustain_active());
    assert_ne!(core.pressed_bits(), [0, 0]);
    let notes_before = core.midi_note_events();

    core.reset_state();
    assert_eq!(core.pressed_bits(), [0, 0]);
    assert!(!core.sustain_active());
    assert_eq!(core.midi_note_events(), notes_before);

    assert_eq!(set_ready(&mut core, true), ready_commands(false));
    assert!(send_event(&mut core, midi_note_off(1, 0, 62)).is_empty());
    assert_eq!(
        send_event(&mut core, midi_note_on(1, 0, 64, 100)),
        vec![AudioCommand::NoteOn {
            note: 64,
            velocity: 100
        }]
    );
}

#[test]
fn disconnect_while_chord_and_pedal_held_releases_only_that_device() {
    let mut core = default_core();
    core.set_active_device(Some(1));
    let _ = set_ready(&mut core, true);
    let _ = send_event(
        &mut core,
        WorkerEvent::Ui(AudioMessage::NoteOn {
            note: note(60),
            velocity: 92,
        }),
    );
    let _ = send_event(&mut core, midi_note_on(1, 0, 60, 100));
    let _ = send_event(&mut core, midi_note_on(1, 0, 64, 100));
    let _ = send_event(&mut core, midi_note_on(1, 0, 67, 100));
    let _ = send_event(&mut core, midi_sustain(1, 0, true));

    core.set_active_device(None);
    let released = send_event(&mut core, WorkerEvent::MidiDisconnected { device: 1 });
    assert_eq!(
        released,
        vec![
            AudioCommand::NoteOff { note: 64 },
            AudioCommand::NoteOff { note: 67 },
            AudioCommand::Sustain(false),
        ]
    );
    assert!(core.pressed_bits()[0] & (1 << 60) != 0, "C4 UI tetap");
    assert!(!core.sustain_active());
    assert!(send_event(&mut core, midi_note_on(1, 0, 62, 100)).is_empty());

    // Sambungan baru memakai nomor device baru; nada langsung berbunyi.
    core.set_active_device(Some(2));
    assert_eq!(
        send_event(&mut core, midi_note_on(2, 0, 62, 100)),
        vec![AudioCommand::NoteOn {
            note: 62,
            velocity: 100
        }]
    );
    assert_eq!(
        send_event(&mut core, WorkerEvent::Ui(AudioMessage::AllNotesOff)),
        vec![
            AudioCommand::NoteOff { note: 60 },
            AudioCommand::NoteOff { note: 62 },
            AudioCommand::AllNotesOff,
        ]
    );
}

#[test]
fn ui_all_notes_off_releases_midi_and_next_midi_note_plays_while_unfocused() {
    let mut core = default_core();
    core.set_active_device(Some(3));
    let _ = set_ready(&mut core, true);
    let _ = send_event(&mut core, midi_note_on(3, 0, 60, 100));
    let _ = send_event(&mut core, midi_sustain(3, 0, true));
    let released = send_event(&mut core, WorkerEvent::Ui(AudioMessage::AllNotesOff));
    assert_eq!(
        released,
        vec![
            AudioCommand::NoteOff { note: 60 },
            AudioCommand::Sustain(false),
            AudioCommand::AllNotesOff,
        ]
    );
    assert_eq!(core.pressed_bits(), [0, 0]);
    assert_eq!(
        send_event(&mut core, midi_note_on(3, 0, 64, 100)),
        vec![AudioCommand::NoteOn {
            note: 64,
            velocity: 100
        }]
    );
}

#[test]
fn ui_and_midi_share_note_through_worker_in_both_release_orders() {
    // UI dulu, MIDI terakhir.
    let mut core = default_core();
    core.set_active_device(Some(1));
    let _ = set_ready(&mut core, true);
    assert_eq!(
        send_event(
            &mut core,
            WorkerEvent::Ui(AudioMessage::NoteOn {
                note: note(60),
                velocity: 92,
            })
        ),
        vec![AudioCommand::NoteOn {
            note: 60,
            velocity: 92
        }]
    );
    assert!(send_event(&mut core, midi_note_on(1, 0, 60, 100)).is_empty());
    assert!(send_event(
        &mut core,
        WorkerEvent::Ui(AudioMessage::NoteOff { note: note(60) })
    )
    .is_empty());
    assert_eq!(
        send_event(&mut core, midi_note_off(1, 0, 60)),
        vec![AudioCommand::NoteOff { note: 60 }]
    );

    // MIDI dulu, UI terakhir.
    let mut core = default_core();
    core.set_active_device(Some(1));
    let _ = set_ready(&mut core, true);
    assert_eq!(
        send_event(&mut core, midi_note_on(1, 0, 64, 80)),
        vec![AudioCommand::NoteOn {
            note: 64,
            velocity: 80
        }]
    );
    assert!(send_event(
        &mut core,
        WorkerEvent::Ui(AudioMessage::NoteOn {
            note: note(64),
            velocity: 92,
        })
    )
    .is_empty());
    assert!(send_event(&mut core, midi_note_off(1, 0, 64)).is_empty());
    assert_eq!(
        send_event(
            &mut core,
            WorkerEvent::Ui(AudioMessage::NoteOff { note: note(64) })
        ),
        vec![AudioCommand::NoteOff { note: 64 }]
    );
}

#[test]
fn velocity_curve_setting_and_midi_cc123_apply_in_worker() {
    let mut core = default_core();
    core.set_active_device(Some(1));
    let _ = set_ready(&mut core, true);
    core.set_velocity_curve(VelocityCurve::Soft);
    assert_eq!(
        send_event(&mut core, midi_note_on(1, 0, 60, 64)),
        vec![AudioCommand::NoteOn {
            note: 60,
            velocity: VelocityCurve::Soft.map_midi(64),
        }]
    );
    assert_eq!(
        send_event(&mut core, midi_note_on(1, 0, 61, 100)),
        vec![],
        "nada di luar Natural 14 diabaikan"
    );
    assert_eq!(core.out_of_range_note_on(), 1);
    let _ = send_event(&mut core, midi_sustain(1, 0, true));
    let released = send_event(
        &mut core,
        WorkerEvent::Midi {
            device: 1,
            event: MidiEvent::AllNotesOff { channel: 0 },
        },
    );
    assert_eq!(
        released,
        vec![
            AudioCommand::NoteOff { note: 60 },
            AudioCommand::Sustain(false),
        ]
    );
    assert_eq!(core.pressed_bits(), [0, 0]);
}

#[test]
fn overflow_release_preserves_other_source_and_ui_channel_full_sets_flag() {
    let mut core = default_core();
    core.set_active_device(Some(1));
    let _ = set_ready(&mut core, true);
    let _ = send_event(
        &mut core,
        WorkerEvent::Ui(AudioMessage::NoteOn {
            note: note(60),
            velocity: 92,
        }),
    );
    let _ = send_event(&mut core, midi_note_on(1, 0, 62, 100));
    let _ = send_event(&mut core, midi_sustain(1, 0, true));
    let _ = send_event(&mut core, WorkerEvent::Ui(AudioMessage::Sustain(true)));

    assert_eq!(
        midi_overflow(&mut core),
        vec![AudioCommand::NoteOff { note: 62 }]
    );
    assert!(core.pressed_bits()[0] & (1 << 60) != 0);
    assert!(core.sustain_active());
    assert_eq!(send_event(&mut core, midi_note_on(1, 0, 64, 100)).len(), 1);

    // Channel UI penuh dengan kapasitas 1 mengisi penanda atomik.
    let (tx, _rx) = mpsc::sync_channel::<WorkerEvent>(1);
    let overflow = AtomicBool::new(false);
    let event = WorkerEvent::Ui(AudioMessage::NoteOn {
        note: note(67),
        velocity: 92,
    });
    assert!(tx.try_send(event).is_ok());
    assert!(tx.try_send(event).is_err());
    overflow.store(true, Ordering::Release);
    assert!(overflow.load(Ordering::Acquire));

    // UI overflow hanya melepas UI; MIDI tetap.
    let ui_released = ui_overflow(&mut core);
    assert!(ui_released.contains(&AudioCommand::NoteOff { note: 60 }));
    assert!(ui_released.contains(&AudioCommand::Sustain(false)));
    assert!(!ui_released.contains(&AudioCommand::NoteOff { note: 64 }));
    assert!(core.pressed_bits()[1] & 1 != 0);
    assert!(!core.sustain_active());
}

#[test]
fn midi_channel_full_sets_atomic_and_worker_releases_all_midi() {
    let (tx, rx) = mpsc::sync_channel::<WorkerEvent>(2);
    let overflow = Arc::new(AtomicBool::new(false));
    let diagnostics = Arc::new(MidiDiagnostics::new());
    let sink = crate::midi::MidiSink::new(tx, Arc::clone(&overflow), diagnostics);
    sink.handle_bytes(
        1,
        &[
            0x90, 60, 100, // NoteOn C4
            0x90, 64, 100, // NoteOn E4
            0x90, 67, 100, // NoteOn G4 -> penuh
            0x90, 72, 100, // tidak dikirim
        ],
    );
    assert!(overflow.load(Ordering::Acquire));
    assert_eq!(rx.try_iter().count(), 2);

    // Worker memproses dua event yang sempat masuk lalu melepas semua MIDI.
    let (tx2, rx2) = mpsc::sync_channel::<WorkerEvent>(8);
    let overflow2 = Arc::new(AtomicBool::new(false));
    let diagnostics2 = Arc::new(MidiDiagnostics::new());
    let sink2 = crate::midi::MidiSink::new(tx2, Arc::clone(&overflow2), diagnostics2);
    let mut core = default_core();
    core.set_active_device(Some(1));
    let _ = set_ready(&mut core, true);
    let _ = send_event(
        &mut core,
        WorkerEvent::Ui(AudioMessage::NoteOn {
            note: note(60),
            velocity: 92,
        }),
    );
    sink2.handle_bytes(1, &[0x90, 62, 100, 0x90, 64, 100]);
    let mut commands = Vec::new();
    for event in rx2.try_iter() {
        core.handle_event(event, &mut |command| commands.push(command));
    }
    assert_eq!(commands.len(), 2);
    assert!(!overflow2.load(Ordering::Acquire));
    let released = midi_overflow(&mut core);
    assert_eq!(
        released,
        vec![
            AudioCommand::NoteOff { note: 62 },
            AudioCommand::NoteOff { note: 64 },
        ]
    );
    assert!(core.pressed_bits()[0] & (1 << 60) != 0);
}

#[test]
fn muted_target_holds_ui_notes_during_ramp_like_midi() {
    let mut core = WorkerCore::new(-60.0, 0.0);
    let now = Instant::now();
    let mut commands = set_ready_at(&mut core, true, now);
    assert_eq!(
        commands,
        vec![
            AudioCommand::SetMasterGainDb(-60.0),
            AudioCommand::SetReverbMix(0.0),
            AudioCommand::Sustain(false),
        ]
    );
    commands.clear();

    assert!(send_event(
        &mut core,
        WorkerEvent::Ui(AudioMessage::NoteOn {
            note: note(62),
            velocity: 92,
        })
    )
    .is_empty());
    assert!(core.pressed_bits()[0] & (1 << 62) != 0);
    assert!(send_event(
        &mut core,
        WorkerEvent::Ui(AudioMessage::NoteOn {
            note: note(64),
            velocity: 92,
        })
    )
    .is_empty());
    core.poll_volume_ramp(now + MUTE_RAMP_SETTLE - Duration::from_millis(1));
    assert!(send_event(
        &mut core,
        WorkerEvent::Ui(AudioMessage::NoteOff { note: note(64) })
    )
    .is_empty());

    core.poll_volume_ramp(now + MUTE_RAMP_SETTLE);
    assert!(commands.is_empty(), "nada tertahan tidak diputar ulang");
    assert!(send_event(
        &mut core,
        WorkerEvent::Ui(AudioMessage::NoteOff { note: note(62) })
    )
    .is_empty());
    assert_eq!(core.pressed_bits(), [0, 0]);
    assert_eq!(
        send_event(
            &mut core,
            WorkerEvent::Ui(AudioMessage::NoteOn {
                note: note(67),
                velocity: 92,
            })
        ),
        vec![AudioCommand::NoteOn {
            note: 67,
            velocity: 92
        }]
    );
}

#[test]
fn non_mute_target_lets_ui_notes_sound_immediately_but_holds_midi() {
    let mut core = WorkerCore::new(-12.0, DEFAULT_REVERB);
    core.set_active_device(Some(1));
    let now = Instant::now();
    let _ = set_ready_at(&mut core, true, now);
    assert_eq!(
        volume_ramp_duration(-12.0, DEFAULT_REVERB),
        VOLUME_RAMP_SETTLE
    );

    assert_eq!(
        send_event(
            &mut core,
            WorkerEvent::Ui(AudioMessage::NoteOn {
                note: note(60),
                velocity: 92,
            })
        ),
        vec![AudioCommand::NoteOn {
            note: 60,
            velocity: 92
        }],
        "nada UI tetap langsung berbunyi untuk volume non-mute"
    );
    assert!(send_event(&mut core, midi_note_on(1, 0, 62, 100)).is_empty());
    core.poll_volume_ramp(now + VOLUME_RAMP_SETTLE);
    assert_eq!(
        send_event(&mut core, midi_note_on(1, 0, 64, 100)),
        vec![AudioCommand::NoteOn {
            note: 64,
            velocity: 100
        }]
    );
}
