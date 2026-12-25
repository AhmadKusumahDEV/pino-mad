//! Test perutean gabungan UI dan MIDI (P3-002).

use pino_core::NoteId;
use pino_input::{InputRouter, RoutedEvent, VelocityCurve};

fn note(value: u8) -> NoteId {
    NoteId::new(value).expect("nomor MIDI valid")
}

fn collect(router: &mut InputRouter) -> Vec<RoutedEvent> {
    router.release_all_midi().collect()
}

#[test]
fn two_sources_on_same_note_release_cleanly_in_both_orders() {
    // Urutan 1: UI melepas dulu, MIDI terakhir.
    let mut router = InputRouter::new();
    router.set_active_device(Some(1));
    assert_eq!(
        router.ui_note_on(note(60), 92),
        Some(RoutedEvent::NoteOn {
            note: note(60),
            velocity: 92
        })
    );
    assert_eq!(router.midi_note_on(1, 0, note(60), 100), None);
    assert_eq!(router.ui_note_off(note(60)), None);
    assert!(router.is_pressed(note(60)));
    assert_eq!(
        router.midi_note_off(1, 0, note(60)),
        Some(RoutedEvent::NoteOff { note: note(60) })
    );
    assert!(!router.is_pressed(note(60)));

    // Urutan 2: MIDI melepas dulu, UI terakhir.
    let mut router = InputRouter::new();
    router.set_active_device(Some(2));
    assert_eq!(
        router.midi_note_on(2, 3, note(64), 80),
        Some(RoutedEvent::NoteOn {
            note: note(64),
            velocity: 80
        })
    );
    assert_eq!(router.ui_note_on(note(64), 92), None);
    assert_eq!(router.midi_note_off(2, 3, note(64)), None);
    assert!(router.is_pressed(note(64)));
    assert_eq!(
        router.ui_note_off(note(64)),
        Some(RoutedEvent::NoteOff { note: note(64) })
    );
    assert!(!router.is_pressed(note(64)));
}

#[test]
fn midi_velocity_uses_selected_curve_and_out_of_range_note_on_is_counted() {
    let mut router = InputRouter::new();
    router.set_active_device(Some(1));
    assert_eq!(router.velocity_curve(), VelocityCurve::Linear);
    assert_eq!(
        router.midi_note_on(1, 0, note(60), 64),
        Some(RoutedEvent::NoteOn {
            note: note(60),
            velocity: 64
        })
    );
    router.midi_note_off(1, 0, note(60));

    router.set_velocity_curve(VelocityCurve::Soft);
    assert_eq!(
        router.midi_note_on(1, 0, note(60), 64),
        Some(RoutedEvent::NoteOn {
            note: note(60),
            velocity: VelocityCurve::Soft.map_midi(64)
        })
    );
    router.midi_note_off(1, 0, note(60));

    assert_eq!(router.midi_note_on(1, 0, note(61), 100), None, "C#4");
    assert_eq!(router.midi_note_on(1, 0, note(84), 100), None, "C6");
    assert_eq!(router.out_of_range_note_on(), 2);
    // Note-off selalu diproses walaupun nada di luar note set.
    assert_eq!(router.midi_note_off(1, 0, note(61)), None);
    assert_eq!(router.out_of_range_note_on(), 2);
}

#[test]
fn sustain_is_or_of_ui_space_and_midi_pedals_per_channel() {
    let mut router = InputRouter::new();
    router.set_active_device(Some(1));
    assert_eq!(router.ui_sustain(true), Some(RoutedEvent::Sustain(true)));
    assert!(!router.midi_sustain_active());
    assert_eq!(router.midi_sustain(1, 0, true), None);
    assert!(router.midi_sustain_active());
    assert_eq!(
        router.ui_sustain(false),
        None,
        "pedal MIDI masih menahan sustain"
    );
    assert!(router.midi_sustain_active());
    assert_eq!(router.midi_sustain(1, 1, true), None);
    assert_eq!(
        router.midi_sustain(1, 0, false),
        None,
        "channel 1 masih aktif"
    );
    assert!(router.midi_sustain_active());
    assert_eq!(
        router.midi_sustain(1, 1, false),
        Some(RoutedEvent::Sustain(false))
    );
    assert!(!router.is_sustain_active());
    assert!(!router.midi_sustain_active());

    // Urutan sebaliknya: pedal MIDI dilepas dulu, Spasi terakhir.
    assert_eq!(
        router.midi_sustain(1, 0, true),
        Some(RoutedEvent::Sustain(true))
    );
    assert_eq!(router.ui_sustain(true), None);
    assert_eq!(router.midi_sustain(1, 0, false), None);
    assert!(!router.midi_sustain_active());
    assert_eq!(router.ui_sustain(false), Some(RoutedEvent::Sustain(false)));
}

#[test]
fn cc123_releases_only_that_channel_and_its_sustain() {
    let mut router = InputRouter::new();
    router.set_active_device(Some(3));
    router.ui_note_on(note(60), 92);
    router.midi_note_on(3, 0, note(60), 100);
    router.midi_note_on(3, 0, note(62), 100);
    router.midi_note_on(3, 1, note(64), 100);
    router.midi_sustain(3, 0, true);
    router.midi_sustain(3, 1, true);

    let events: Vec<_> = router.midi_all_notes_off(3, 0).collect();
    assert_eq!(
        events,
        vec![RoutedEvent::NoteOff { note: note(62) }],
        "C4 masih ditahan UI, channel 1 tetap memegang sustain"
    );
    assert!(router.is_pressed(note(60)));
    assert!(!router.is_pressed(note(62)));
    assert!(router.is_pressed(note(64)));
    assert!(router.is_sustain_active());
    assert!(router.midi_sustain(3, 1, true).is_none());

    // Channel 1 masih dapat berbunyi lalu dilepas sendiri termasuk sustain-nya.
    let events: Vec<_> = router.midi_all_notes_off(3, 1).collect();
    assert_eq!(
        events,
        vec![
            RoutedEvent::NoteOff { note: note(64) },
            RoutedEvent::Sustain(false),
        ]
    );
    assert_eq!(
        router.midi_sustain(3, 0, false),
        None,
        "channel 0 sudah dilepas"
    );
}

#[test]
fn ui_all_notes_off_releases_midi_and_new_midi_works_afterwards() {
    let mut router = InputRouter::new();
    router.set_active_device(Some(4));
    router.ui_note_on(note(60), 92);
    router.midi_note_on(4, 0, note(62), 90);
    router.midi_note_on(4, 1, note(64), 90);
    router.ui_sustain(true);
    router.midi_sustain(4, 0, true);

    let events: Vec<_> = router.ui_all_notes_off().collect();
    assert_eq!(
        events,
        vec![
            RoutedEvent::NoteOff { note: note(60) },
            RoutedEvent::NoteOff { note: note(62) },
            RoutedEvent::NoteOff { note: note(64) },
            RoutedEvent::Sustain(false),
            RoutedEvent::AllNotesOff,
        ]
    );
    assert_eq!(router.pressed_bits(), [0, 0]);
    assert!(!router.is_sustain_active());

    assert_eq!(
        router.midi_note_on(4, 0, note(60), 100),
        Some(RoutedEvent::NoteOn {
            note: note(60),
            velocity: 100
        }),
        "MIDI langsung dapat dimainkan lagi setelah all-notes-off"
    );
    assert_eq!(router.pressed_bits()[0] & (1 << 60), 1 << 60);
}

#[test]
fn device_disconnect_releases_device_notes_and_sustain_without_touching_ui() {
    let mut router = InputRouter::new();
    router.set_active_device(Some(5));
    router.ui_note_on(note(60), 92);
    router.ui_sustain(true);
    router.midi_note_on(5, 0, note(60), 100);
    router.midi_note_on(5, 0, note(64), 100);
    router.midi_note_on(5, 2, note(67), 100);
    router.midi_sustain(5, 0, true);

    let events: Vec<_> = router.disconnect_device(5).collect();
    assert_eq!(
        events,
        vec![
            RoutedEvent::NoteOff { note: note(64) },
            RoutedEvent::NoteOff { note: note(67) },
        ],
        "C4 tetap ditahan UI dan sustain UI tetap aktif"
    );
    assert!(router.is_pressed(note(60)));
    assert!(router.is_sustain_active());
    assert_eq!(router.active_device(), None);

    // Event terlambat dari device lama diabaikan; device baru diterima.
    assert_eq!(router.midi_note_on(5, 0, note(62), 100), None);
    router.set_active_device(Some(6));
    assert_eq!(router.midi_note_on(5, 0, note(62), 100), None);
    assert_eq!(
        router.midi_note_on(6, 0, note(62), 100),
        Some(RoutedEvent::NoteOn {
            note: note(62),
            velocity: 100
        })
    );
}

#[test]
fn overflow_release_clears_only_the_affected_source_group() {
    let mut router = InputRouter::new();
    router.set_active_device(Some(7));
    router.ui_note_on(note(60), 92);
    router.midi_note_on(7, 0, note(62), 100);
    router.ui_sustain(true);
    router.midi_sustain(7, 0, true);

    let midi_events: Vec<_> = router.release_all_midi().collect();
    assert_eq!(
        midi_events,
        vec![RoutedEvent::NoteOff { note: note(62) }],
        "UI C4 dan Spasi tetap aktif; sustain gabungan tidak berubah"
    );
    assert!(router.is_pressed(note(60)));
    assert!(router.is_sustain_active());
    assert_eq!(router.pressed_bits()[0] & (1 << 62), 0);

    // MIDI masih bisa dipakai setelah overflow.
    assert!(router.midi_note_on(7, 0, note(64), 100).is_some());
    assert!(router.midi_note_off(7, 0, note(64)).is_some());

    let ui_events: Vec<_> = router.release_all_ui().collect();
    assert_eq!(
        ui_events,
        vec![
            RoutedEvent::NoteOff { note: note(60) },
            RoutedEvent::Sustain(false),
        ]
    );
    assert!(!router.is_pressed(note(60)));
    assert!(!router.is_sustain_active());
    assert_eq!(collect(&mut router).len(), 0);
}

#[test]
fn release_all_midi_covers_disconnected_devices_remembered_by_router() {
    let mut router = InputRouter::new();
    router.set_active_device(Some(8));
    router.midi_note_on(8, 0, note(60), 100);
    router.disconnect_device(8);
    router.set_active_device(Some(9));
    router.midi_note_on(9, 0, note(62), 100);
    router.midi_sustain(9, 0, true);

    let events: Vec<_> = router.release_all_midi().collect();
    assert_eq!(
        events,
        vec![
            RoutedEvent::NoteOff { note: note(62) },
            RoutedEvent::Sustain(false),
        ]
    );
    assert_eq!(router.pressed_bits(), [0, 0]);
}

#[test]
fn clear_state_and_overflow_on_empty_state_emit_nothing() {
    let mut router = InputRouter::new();
    assert_eq!(router.ui_note_off(note(60)), None);
    assert_eq!(router.ui_sustain(false), None);
    assert_eq!(router.midi_note_off(0, 0, note(60)), None);
    assert_eq!(router.midi_sustain(0, 0, false), None);
    assert_eq!(
        router.ui_all_notes_off().collect::<Vec<_>>(),
        vec![RoutedEvent::AllNotesOff]
    );
    assert_eq!(router.release_all_midi().count(), 0);
    assert_eq!(router.release_all_ui().count(), 0);

    router.set_active_device(Some(1));
    router.ui_note_on(note(60), 92);
    router.midi_note_on(1, 0, note(62), 100);
    router.ui_sustain(true);
    router.clear_state();
    assert_eq!(router.pressed_bits(), [0, 0]);
    assert!(!router.is_sustain_active());
    assert_eq!(router.active_device(), Some(1));
    assert_eq!(
        router.midi_note_on(1, 0, note(62), 100),
        Some(RoutedEvent::NoteOn {
            note: note(62),
            velocity: 100
        })
    );
}
