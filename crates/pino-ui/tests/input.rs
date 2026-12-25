//! Test input pointer dan keyboard komputer tanpa window (P2-003).

use pino_core::{natural_14, NoteId};
use pino_input::PhysicalKey;
use pino_ui::egui::{
    pos2, vec2, Event, Key, Modifiers, PointerButton as EguiPointerButton, Pos2, Rect,
    TouchDeviceId, TouchId, TouchPhase,
};
use pino_ui::{
    translate_egui_events, AudioMessage, InputController, InputEvent, KeyModifiers, KeyboardLayout,
    PointerButton, ESCAPE_WINDOW_SECONDS, MOUSE_POINTER_ID,
};

fn layout() -> KeyboardLayout {
    KeyboardLayout::from_area(Rect::from_min_size(pos2(0.0, 0.0), vec2(1400.0, 300.0)))
}

fn note(value: u8) -> NoteId {
    NoteId::new(value).expect("MIDI valid")
}

fn key_center(layout: &KeyboardLayout, value: u8) -> Pos2 {
    layout
        .key(note(value))
        .expect("tuts tersedia")
        .rect
        .center()
}

fn key_event(
    logical: Key,
    physical: Option<Key>,
    pressed: bool,
    repeat: bool,
    modifiers: Modifiers,
) -> Event {
    Event::Key {
        key: logical,
        physical_key: physical,
        pressed,
        repeat,
        modifiers,
    }
}

fn pointer_button(pos: Pos2, button: EguiPointerButton, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn touch(id: u64, phase: TouchPhase, pos: Pos2) -> Event {
    Event::Touch {
        device_id: TouchDeviceId(0),
        id: TouchId(id),
        phase,
        pos,
        force: None,
    }
}

fn run_egui_events(
    controller: &mut InputController,
    events: &[Event],
    time: f64,
) -> Vec<AudioMessage> {
    let layout = layout();
    let mut out = Vec::new();
    for event in translate_egui_events(events, time) {
        out.extend(controller.handle(event, &layout, true));
    }
    out
}

#[test]
fn input_keyboard_translates_physical_key_not_layout_character() {
    let mut controller = InputController::new();
    let layout = layout();

    // Layout Dvorak/AZERTY: label logis W, posisi fisik Z tetap memicu C4.
    let down = translate_egui_events(
        &[key_event(
            Key::W,
            Some(Key::Z),
            true,
            false,
            Modifiers::NONE,
        )],
        0.0,
    );
    assert_eq!(down.len(), 1);
    assert_eq!(
        controller.handle(down[0], &layout, true),
        vec![AudioMessage::NoteOn {
            note: note(60),
            velocity: 92
        }]
    );

    let up = translate_egui_events(
        &[key_event(
            Key::W,
            Some(Key::Z),
            false,
            false,
            Modifiers::NONE,
        )],
        0.0,
    );
    assert_eq!(
        controller.handle(up[0], &layout, true),
        vec![AudioMessage::NoteOff { note: note(60) }]
    );

    // Tanpa physical_key, event diabaikan.
    assert!(translate_egui_events(
        &[key_event(Key::Z, None, true, false, Modifiers::NONE)],
        0.0
    )
    .is_empty());
}

#[test]
fn input_keyboard_repeat_and_duplicate_down_are_ignored() {
    let mut controller = InputController::new();
    let layout = layout();
    let down = InputEvent::KeyDown {
        key: PhysicalKey::Z,
        repeat: false,
        modifiers: KeyModifiers::default(),
    };
    let repeat = InputEvent::KeyDown {
        key: PhysicalKey::Z,
        repeat: true,
        modifiers: KeyModifiers::default(),
    };

    assert_eq!(
        controller.handle(down, &layout, true),
        vec![AudioMessage::NoteOn {
            note: note(60),
            velocity: 92
        }]
    );
    assert!(controller.handle(down, &layout, true).is_empty());
    assert!(controller.handle(repeat, &layout, true).is_empty());
    assert!(controller
        .handle(
            InputEvent::KeyUp {
                key: PhysicalKey::Z
            },
            &layout,
            true
        )
        .contains(&AudioMessage::NoteOff { note: note(60) }));
}

#[test]
fn input_pointer_hold_emits_one_note_on_and_release_outside_still_off() {
    let mut controller = InputController::new();
    let layout = layout();
    let c4 = key_center(&layout, 60);
    let d4 = key_center(&layout, 62);

    assert_eq!(
        controller.handle(
            InputEvent::PointerDown {
                id: MOUSE_POINTER_ID,
                button: PointerButton::Primary,
                pos: c4,
            },
            &layout,
            true,
        ),
        vec![AudioMessage::NoteOn {
            note: note(60),
            velocity: 92
        }]
    );

    // Tahan lama: pointer bergerak ke mana pun tidak memicu note-on baru.
    for _ in 0..300 {
        assert!(controller
            .handle(
                InputEvent::PointerMove {
                    id: MOUSE_POINTER_ID,
                    pos: d4,
                },
                &layout,
                true,
            )
            .is_empty());
        assert!(controller
            .handle(
                InputEvent::PointerDown {
                    id: MOUSE_POINTER_ID,
                    button: PointerButton::Primary,
                    pos: d4,
                },
                &layout,
                true,
            )
            .is_empty());
    }

    // Lepas di luar window tetap memakai nada saat down.
    assert_eq!(
        controller.handle(
            InputEvent::PointerUp {
                id: MOUSE_POINTER_ID,
                button: PointerButton::Primary,
                pos: pos2(-100.0, -100.0),
            },
            &layout,
            true,
        ),
        vec![AudioMessage::NoteOff { note: note(60) }]
    );
    assert!(!controller.is_pressed(note(60)));

    // Lepas di celah/margin dan dekat tuts lain juga tidak retrigger.
    assert!(
        controller
            .handle(
                InputEvent::PointerDown {
                    id: MOUSE_POINTER_ID,
                    button: PointerButton::Primary,
                    pos: c4,
                },
                &layout,
                true,
            )
            .len()
            == 1
    );
    assert!(controller
        .handle(
            InputEvent::PointerMove {
                id: MOUSE_POINTER_ID,
                pos: pos2(d4.x, 400.0),
            },
            &layout,
            true,
        )
        .is_empty());
    assert_eq!(
        controller.handle(
            InputEvent::PointerUp {
                id: MOUSE_POINTER_ID,
                button: PointerButton::Primary,
                pos: pos2(0.0, 0.0),
            },
            &layout,
            true,
        ),
        vec![AudioMessage::NoteOff { note: note(60) }]
    );
}

#[test]
fn input_pointer_cancel_and_non_primary_buttons() {
    let mut controller = InputController::new();
    let layout = layout();
    let e4 = key_center(&layout, 64);

    for button in [
        PointerButton::Secondary,
        PointerButton::Middle,
        PointerButton::Other,
    ] {
        assert!(controller
            .handle(
                InputEvent::PointerDown {
                    id: MOUSE_POINTER_ID,
                    button,
                    pos: e4,
                },
                &layout,
                true,
            )
            .is_empty());
        assert!(controller
            .handle(
                InputEvent::PointerUp {
                    id: MOUSE_POINTER_ID,
                    button,
                    pos: e4,
                },
                &layout,
                true,
            )
            .is_empty());
    }

    assert!(controller
        .handle(
            InputEvent::PointerDown {
                id: MOUSE_POINTER_ID,
                button: PointerButton::Primary,
                pos: e4,
            },
            &layout,
            true,
        )
        .contains(&AudioMessage::NoteOn {
            note: note(64),
            velocity: 92
        }));
    assert_eq!(
        controller.handle(
            InputEvent::PointerCancel {
                id: MOUSE_POINTER_ID
            },
            &layout,
            true,
        ),
        vec![AudioMessage::NoteOff { note: note(64) }]
    );
    assert_eq!(controller.active_pointer_count(), 0);
}

#[test]
fn input_multi_touch_supports_ten_notes_and_ignores_eleventh() {
    let mut controller = InputController::new();
    let layout = layout();
    let notes = natural_14();
    let mut note_ons = Vec::new();

    for (index, pressed_note) in notes.iter().take(10).enumerate() {
        let messages = controller.handle(
            InputEvent::PointerDown {
                id: index as u32 + 1,
                button: PointerButton::Primary,
                pos: key_center(&layout, pressed_note.value()),
            },
            &layout,
            true,
        );
        assert_eq!(messages.len(), 1);
        note_ons.push(messages[0]);
    }
    assert_eq!(controller.active_pointer_count(), 10);

    let eleventh = controller.handle(
        InputEvent::PointerDown {
            id: 11,
            button: PointerButton::Primary,
            pos: key_center(&layout, notes[10].value()),
        },
        &layout,
        true,
    );
    assert!(eleventh.is_empty());
    assert_eq!(controller.active_pointer_count(), 10);

    assert_eq!(
        controller.handle(
            InputEvent::PointerUp {
                id: 1,
                button: PointerButton::Primary,
                pos: key_center(&layout, notes[0].value()),
            },
            &layout,
            true
        ),
        vec![AudioMessage::NoteOff { note: notes[0] }]
    );
    assert_eq!(
        controller.handle(InputEvent::PointerCancel { id: 2 }, &layout, true),
        vec![AudioMessage::NoteOff { note: notes[1] }]
    );
    assert_eq!(controller.active_pointer_count(), 8);
    assert_eq!(note_ons.len(), 10);
}

#[test]
fn input_mouse_and_keyboard_same_note_do_not_stick() {
    let layout = layout();
    let c4 = key_center(&layout, 60);

    let mut controller = InputController::new();
    assert_eq!(
        controller.handle(
            InputEvent::PointerDown {
                id: MOUSE_POINTER_ID,
                button: PointerButton::Primary,
                pos: c4,
            },
            &layout,
            true,
        ),
        vec![AudioMessage::NoteOn {
            note: note(60),
            velocity: 92
        }]
    );
    assert!(controller
        .handle(
            InputEvent::KeyDown {
                key: PhysicalKey::Z,
                repeat: false,
                modifiers: KeyModifiers::default(),
            },
            &layout,
            true,
        )
        .is_empty());
    assert!(controller
        .handle(
            InputEvent::PointerUp {
                id: MOUSE_POINTER_ID,
                button: PointerButton::Primary,
                pos: c4,
            },
            &layout,
            true,
        )
        .is_empty());
    assert!(controller.is_pressed(note(60)));
    assert_eq!(
        controller.handle(
            InputEvent::KeyUp {
                key: PhysicalKey::Z
            },
            &layout,
            true
        ),
        vec![AudioMessage::NoteOff { note: note(60) }]
    );

    // Urutan sebaliknya: keyboard dulu, lalu mouse.
    assert!(controller
        .handle(
            InputEvent::KeyDown {
                key: PhysicalKey::Z,
                repeat: false,
                modifiers: KeyModifiers::default(),
            },
            &layout,
            true,
        )
        .contains(&AudioMessage::NoteOn {
            note: note(60),
            velocity: 92
        }));
    assert!(controller
        .handle(
            InputEvent::PointerDown {
                id: MOUSE_POINTER_ID,
                button: PointerButton::Primary,
                pos: c4,
            },
            &layout,
            true,
        )
        .is_empty());
    assert!(controller
        .handle(
            InputEvent::KeyUp {
                key: PhysicalKey::Z
            },
            &layout,
            true
        )
        .is_empty());
    assert_eq!(
        controller.handle(
            InputEvent::PointerUp {
                id: MOUSE_POINTER_ID,
                button: PointerButton::Primary,
                pos: c4,
            },
            &layout,
            true,
        ),
        vec![AudioMessage::NoteOff { note: note(60) }]
    );
    assert!(!controller.is_pressed(note(60)));
}

#[test]
fn input_focus_lost_releases_every_active_note_then_all_notes_off() {
    let mut controller = InputController::new();
    let layout = layout();

    assert!(
        controller
            .handle(
                InputEvent::PointerDown {
                    id: 1,
                    button: PointerButton::Primary,
                    pos: key_center(&layout, 64),
                },
                &layout,
                true,
            )
            .len()
            == 1
    );
    assert!(
        controller
            .handle(
                InputEvent::KeyDown {
                    key: PhysicalKey::B,
                    repeat: false,
                    modifiers: KeyModifiers::default(),
                },
                &layout,
                true,
            )
            .len()
            == 1
    );
    assert!(
        controller
            .handle(
                InputEvent::PointerDown {
                    id: 2,
                    button: PointerButton::Primary,
                    pos: key_center(&layout, 60),
                },
                &layout,
                true,
            )
            .len()
            == 1
    );

    assert_eq!(
        controller.handle(InputEvent::FocusLost, &layout, true),
        vec![
            AudioMessage::NoteOff { note: note(60) },
            AudioMessage::NoteOff { note: note(64) },
            AudioMessage::NoteOff { note: note(67) },
            AudioMessage::AllNotesOff,
        ]
    );
    assert!(!controller.is_pressed(note(60)));
    assert!(!controller.is_pressed(note(64)));
    assert!(!controller.is_pressed(note(67)));
    assert_eq!(controller.active_pointer_count(), 0);

    assert!(controller
        .handle(
            InputEvent::PointerUp {
                id: 1,
                button: PointerButton::Primary,
                pos: key_center(&layout, 64),
            },
            &layout,
            true,
        )
        .is_empty());
    assert!(controller
        .handle(
            InputEvent::KeyUp {
                key: PhysicalKey::B
            },
            &layout,
            true
        )
        .is_empty());
}

#[test]
fn input_escape_double_within_one_second_triggers_all_notes_off() {
    let mut controller = InputController::new();
    let layout = layout();
    let down = InputEvent::KeyDown {
        key: PhysicalKey::Z,
        repeat: false,
        modifiers: KeyModifiers::default(),
    };

    assert!(controller.handle(down, &layout, true).len() == 1);
    assert!(controller
        .handle(InputEvent::Escape { time: 10.0 }, &layout, true)
        .is_empty());
    assert!(controller.is_pressed(note(60)));
    assert_eq!(
        controller.handle(
            InputEvent::Escape {
                time: 10.0 + ESCAPE_WINDOW_SECONDS
            },
            &layout,
            true
        ),
        vec![
            AudioMessage::NoteOff { note: note(60) },
            AudioMessage::AllNotesOff,
        ]
    );
    assert!(!controller.is_pressed(note(60)));

    // Lebih dari 1 detik: Escape pertama dianggap awal baru, bukan panic.
    assert!(controller.handle(down, &layout, true).len() == 1);
    let mut escaped = Vec::new();
    escaped.extend(controller.handle(InputEvent::Escape { time: 20.0 }, &layout, true));
    escaped.extend(controller.handle(InputEvent::Escape { time: 21.2 }, &layout, true));
    assert!(
        escaped.is_empty(),
        "Escape > 1 detik tidak boleh panic: {escaped:?}"
    );
    assert!(controller.is_pressed(note(60)));
    assert_eq!(
        controller.handle(InputEvent::Escape { time: 21.5 }, &layout, true),
        vec![
            AudioMessage::NoteOff { note: note(60) },
            AudioMessage::AllNotesOff,
        ]
    );
}

#[test]
fn input_keyboard_blocked_when_other_widget_has_focus_but_pointer_and_release_still_work() {
    let mut controller = InputController::new();
    let layout = layout();
    let c4 = key_center(&layout, 60);
    let down = InputEvent::KeyDown {
        key: PhysicalKey::Z,
        repeat: false,
        modifiers: KeyModifiers::default(),
    };

    assert!(controller.handle(down, &layout, false).is_empty());
    assert!(controller
        .handle(
            InputEvent::KeyUp {
                key: PhysicalKey::Z
            },
            &layout,
            false
        )
        .is_empty());

    assert_eq!(
        controller.handle(
            InputEvent::PointerDown {
                id: MOUSE_POINTER_ID,
                button: PointerButton::Primary,
                pos: c4,
            },
            &layout,
            false,
        ),
        vec![AudioMessage::NoteOn {
            note: note(60),
            velocity: 92
        }]
    );
    assert_eq!(
        controller.handle(
            InputEvent::PointerUp {
                id: MOUSE_POINTER_ID,
                button: PointerButton::Primary,
                pos: c4,
            },
            &layout,
            false,
        ),
        vec![AudioMessage::NoteOff { note: note(60) }]
    );

    // Tuts piano memegang fokus: keyboard kembali berbunyi.
    assert_eq!(
        controller.handle(down, &layout, true),
        vec![AudioMessage::NoteOn {
            note: note(60),
            velocity: 92
        }]
    );
    // Fokus pindah saat tombol masih ditahan: key-up tetap melepas.
    assert_eq!(
        controller.handle(
            InputEvent::KeyUp {
                key: PhysicalKey::Z
            },
            &layout,
            false
        ),
        vec![AudioMessage::NoteOff { note: note(60) }]
    );
}

#[test]
fn input_modifier_combinations_are_ignored() {
    let mut controller = InputController::new();
    let layout = layout();

    for modifiers in [
        KeyModifiers {
            ctrl: true,
            ..KeyModifiers::default()
        },
        KeyModifiers {
            alt: true,
            ..KeyModifiers::default()
        },
        KeyModifiers {
            win: true,
            ..KeyModifiers::default()
        },
    ] {
        assert!(controller
            .handle(
                InputEvent::KeyDown {
                    key: PhysicalKey::Z,
                    repeat: false,
                    modifiers,
                },
                &layout,
                true,
            )
            .is_empty());
    }

    assert_eq!(
        controller.handle(
            InputEvent::KeyDown {
                key: PhysicalKey::Z,
                repeat: false,
                modifiers: KeyModifiers::default(),
            },
            &layout,
            true,
        ),
        vec![AudioMessage::NoteOn {
            note: note(60),
            velocity: 92
        }]
    );
    assert_eq!(
        controller.handle(
            InputEvent::KeyUp {
                key: PhysicalKey::Z
            },
            &layout,
            true
        ),
        vec![AudioMessage::NoteOff { note: note(60) }]
    );

    // Penerjemah egui membawa modifier; controller menolak semua kombinasi.
    for modifiers in [
        Modifiers::CTRL,
        Modifiers::ALT,
        Modifiers {
            mac_cmd: true,
            command: true,
            ..Modifiers::NONE
        },
    ] {
        let mut fresh = InputController::new();
        assert!(run_egui_events(
            &mut fresh,
            &[key_event(Key::Z, Some(Key::Z), true, false, modifiers)],
            0.0
        )
        .is_empty());
    }
}

#[test]
fn input_egui_touch_and_emulated_pointer_do_not_double_trigger() {
    let mut controller = InputController::new();
    let c4 = key_center(&layout(), 60);

    let start_frame = [
        touch(0, TouchPhase::Start, c4),
        Event::PointerMoved(c4),
        pointer_button(c4, EguiPointerButton::Primary, true),
    ];
    let translated = translate_egui_events(&start_frame, 0.0);
    assert_eq!(
        translated,
        vec![InputEvent::PointerDown {
            id: 1,
            button: PointerButton::Primary,
            pos: c4,
        }]
    );
    let messages = run_egui_events(&mut controller, &start_frame, 0.0);
    assert_eq!(
        messages,
        vec![AudioMessage::NoteOn {
            note: note(60),
            velocity: 92
        }]
    );

    let move_frame = [touch(0, TouchPhase::Move, c4), Event::PointerMoved(c4)];
    assert!(run_egui_events(&mut controller, &move_frame, 0.1).is_empty());

    let end_frame = [
        touch(0, TouchPhase::End, c4),
        pointer_button(c4, EguiPointerButton::Primary, false),
    ];
    assert_eq!(
        run_egui_events(&mut controller, &end_frame, 0.2),
        vec![AudioMessage::NoteOff { note: note(60) }]
    );
    assert!(!controller.is_pressed(note(60)));

    // Touch cancel tanpa pointer up emulasi tetap melepas nada.
    let start_again = [touch(0, TouchPhase::Start, c4)];
    assert_eq!(run_egui_events(&mut controller, &start_again, 0.3).len(), 1);
    let cancel_frame = [touch(0, TouchPhase::Cancel, c4)];
    assert_eq!(
        run_egui_events(&mut controller, &cancel_frame, 0.4),
        vec![AudioMessage::NoteOff { note: note(60) }]
    );
}

#[test]
fn input_egui_multitouch_touch_ids_use_distinct_pointer_ids() {
    let mut controller = InputController::new();
    let layout = layout();
    let c4 = key_center(&layout, 60);
    let d4 = key_center(&layout, 62);

    let frame = [
        touch(0, TouchPhase::Start, c4),
        touch(1, TouchPhase::Start, d4),
    ];
    let translated = translate_egui_events(&frame, 0.0);
    assert_eq!(translated.len(), 2);
    let id0 = match translated[0] {
        InputEvent::PointerDown { id, .. } => id,
        other => panic!("expected PointerDown, got {other:?}"),
    };
    let id1 = match translated[1] {
        InputEvent::PointerDown { id, .. } => id,
        other => panic!("expected PointerDown, got {other:?}"),
    };
    assert_ne!(id0, id1);
    assert_ne!(id0, MOUSE_POINTER_ID);
    assert_ne!(id1, MOUSE_POINTER_ID);

    let mut messages = Vec::new();
    for event in translated {
        messages.extend(controller.handle(event, &layout, true));
    }
    assert_eq!(messages.len(), 2);
    assert_eq!(controller.active_pointer_count(), 2);
}

#[test]
fn input_egui_escape_repeat_is_ignored_and_escape_carries_time() {
    let repeated = translate_egui_events(
        &[key_event(Key::Escape, None, true, true, Modifiers::NONE)],
        5.0,
    );
    assert!(repeated.is_empty());

    let plain = translate_egui_events(
        &[key_event(Key::Escape, None, true, false, Modifiers::NONE)],
        5.0,
    );
    assert_eq!(plain, vec![InputEvent::Escape { time: 5.0 }]);
}

#[test]
fn input_stop_rejects_later_events_and_releases_notes() {
    let mut controller = InputController::new();
    let layout = layout();

    assert!(
        controller
            .handle(
                InputEvent::PointerDown {
                    id: MOUSE_POINTER_ID,
                    button: PointerButton::Primary,
                    pos: key_center(&layout, 72),
                },
                &layout,
                true,
            )
            .len()
            == 1
    );
    assert_eq!(
        controller.stop(),
        vec![
            AudioMessage::NoteOff { note: note(72) },
            AudioMessage::AllNotesOff,
        ]
    );
    assert!(controller.stop().is_empty());
    assert!(controller
        .handle(
            InputEvent::KeyDown {
                key: PhysicalKey::Q,
                repeat: false,
                modifiers: KeyModifiers::default(),
            },
            &layout,
            true,
        )
        .is_empty());
    assert!(!controller.is_pressed(note(72)));
}

#[test]
fn input_space_translates_physical_key_only() {
    let down = translate_egui_events(
        &[key_event(
            Key::Space,
            Some(Key::Space),
            true,
            false,
            Modifiers::NONE,
        )],
        0.0,
    );
    assert_eq!(
        down,
        vec![InputEvent::SustainDown {
            repeat: false,
            modifiers: KeyModifiers::default(),
        }]
    );

    let up = translate_egui_events(
        &[key_event(
            Key::Space,
            Some(Key::Space),
            false,
            false,
            Modifiers::CTRL,
        )],
        0.0,
    );
    assert_eq!(up, vec![InputEvent::SustainUp]);

    assert!(translate_egui_events(
        &[key_event(Key::Space, None, true, false, Modifiers::NONE)],
        0.0
    )
    .is_empty());
    assert!(translate_egui_events(
        &[key_event(
            Key::Z,
            Some(Key::Space),
            true,
            false,
            Modifiers::NONE
        )],
        0.0
    )
    .iter()
    .all(|event| matches!(event, InputEvent::SustainDown { .. })));
}

#[test]
fn input_space_sustain_ignores_repeat_modifiers_and_focus_but_release_always_works() {
    let mut controller = InputController::new();
    let layout = layout();
    let down = InputEvent::SustainDown {
        repeat: false,
        modifiers: KeyModifiers::default(),
    };

    assert!(controller
        .handle(
            InputEvent::SustainDown {
                repeat: true,
                modifiers: KeyModifiers::default(),
            },
            &layout,
            true,
        )
        .is_empty());
    for modifiers in [
        KeyModifiers {
            ctrl: true,
            ..KeyModifiers::default()
        },
        KeyModifiers {
            alt: true,
            ..KeyModifiers::default()
        },
        KeyModifiers {
            win: true,
            ..KeyModifiers::default()
        },
    ] {
        assert!(controller
            .handle(
                InputEvent::SustainDown {
                    repeat: false,
                    modifiers,
                },
                &layout,
                true,
            )
            .is_empty());
    }
    assert!(!controller.is_sustain_active());

    assert!(controller.handle(down, &layout, false).is_empty());
    assert_eq!(
        controller.handle(down, &layout, true),
        vec![AudioMessage::Sustain(true)]
    );
    assert!(controller.is_sustain_active());
    assert!(controller.handle(down, &layout, true).is_empty());
    assert!(!controller.is_pressed(note(60)));

    assert_eq!(
        controller.handle(InputEvent::SustainUp, &layout, false),
        vec![AudioMessage::Sustain(false)]
    );
    assert!(!controller.is_sustain_active());
    assert!(controller
        .handle(InputEvent::SustainUp, &layout, true)
        .is_empty());
}

#[test]
fn input_sustain_cleared_on_focus_lost_double_escape_and_stop() {
    let layout = layout();
    let down = InputEvent::SustainDown {
        repeat: false,
        modifiers: KeyModifiers::default(),
    };

    let mut focus = InputController::new();
    assert_eq!(
        focus.handle(down, &layout, true),
        vec![AudioMessage::Sustain(true)]
    );
    let released = focus.handle(InputEvent::FocusLost, &layout, true);
    assert!(released.contains(&AudioMessage::Sustain(false)));
    assert!(released.contains(&AudioMessage::AllNotesOff));
    assert!(!focus.is_sustain_active());
    assert!(focus
        .handle(
            InputEvent::SustainDown {
                repeat: true,
                modifiers: KeyModifiers::default(),
            },
            &layout,
            true,
        )
        .is_empty());
    assert_eq!(
        focus.handle(down, &layout, true),
        vec![AudioMessage::Sustain(true)],
        "Spasi harus ditekan ulang setelah release massal"
    );

    let mut escape = InputController::new();
    assert_eq!(
        escape.handle(down, &layout, true),
        vec![AudioMessage::Sustain(true)]
    );
    assert!(escape
        .handle(InputEvent::Escape { time: 1.0 }, &layout, true)
        .is_empty());
    let released = escape.handle(InputEvent::Escape { time: 1.5 }, &layout, true);
    assert!(released.contains(&AudioMessage::Sustain(false)));
    assert!(released.contains(&AudioMessage::AllNotesOff));
    assert!(!escape.is_sustain_active());

    let mut stop = InputController::new();
    assert_eq!(
        stop.handle(down, &layout, true),
        vec![AudioMessage::Sustain(true)]
    );
    let stopped = stop.stop();
    assert!(stopped.contains(&AudioMessage::Sustain(false)));
    assert!(stopped.contains(&AudioMessage::AllNotesOff));
    assert!(!stop.is_sustain_active());
    assert!(stop.handle(down, &layout, true).is_empty());
}

#[test]
fn input_sustain_is_independent_from_notes() {
    let mut controller = InputController::new();
    let layout = layout();

    assert_eq!(
        controller.handle(
            InputEvent::SustainDown {
                repeat: false,
                modifiers: KeyModifiers::default(),
            },
            &layout,
            true,
        ),
        vec![AudioMessage::Sustain(true)]
    );
    assert_eq!(
        controller.handle(
            InputEvent::KeyDown {
                key: PhysicalKey::Z,
                repeat: false,
                modifiers: KeyModifiers::default(),
            },
            &layout,
            true,
        ),
        vec![AudioMessage::NoteOn {
            note: note(60),
            velocity: 92
        }]
    );
    assert_eq!(
        controller.handle(
            InputEvent::KeyUp {
                key: PhysicalKey::Z
            },
            &layout,
            true,
        ),
        vec![AudioMessage::NoteOff { note: note(60) }]
    );
    assert!(controller.is_sustain_active());
    assert_eq!(
        controller.handle(InputEvent::SustainUp, &layout, true),
        vec![AudioMessage::Sustain(false)]
    );
    assert!(!controller.is_sustain_active());
}
