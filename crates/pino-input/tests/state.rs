//! Test integrasi state keyboard dan kurva velocity (P2-001).

use pino_core::NoteId;
use pino_input::{KeyboardState, NoteEvent, SourceId, VelocityConfig, VelocityCurve};

fn note(value: u8) -> NoteId {
    NoteId::new(value).expect("nomor MIDI valid")
}

fn midi_source(device: u16, channel: u8) -> SourceId {
    SourceId::midi(device, channel).expect("channel MIDI valid")
}

#[test]
fn keyboard_state_mouse_and_midi_do_not_stick_when_mouse_releases_first() {
    let mut state = KeyboardState::new();
    let c4 = note(60);
    let mouse = SourceId::pointer(0);
    let midi = midi_source(0, 0);

    assert_eq!(
        state.press(c4, mouse, 92),
        Some(NoteEvent::NoteOn {
            note: c4,
            velocity: 92
        })
    );
    assert_eq!(state.press(c4, midi, 100), None);
    assert!(state.is_pressed(c4));
    assert!(state.is_held_by(c4, mouse));
    assert!(state.is_held_by(c4, midi));

    assert_eq!(state.release(c4, mouse), None);
    assert!(state.is_pressed(c4));

    assert_eq!(
        state.release(c4, midi),
        Some(NoteEvent::NoteOff { note: c4 })
    );
    assert!(!state.is_pressed(c4));
    assert!(!state.is_held_by(c4, midi));
}

#[test]
fn keyboard_state_mouse_and_midi_do_not_stick_when_midi_releases_first() {
    let mut state = KeyboardState::new();
    let c4 = note(60);
    let mouse = SourceId::pointer(7);
    let midi = midi_source(2, 9);

    assert_eq!(
        state.press(c4, midi, 40),
        Some(NoteEvent::NoteOn {
            note: c4,
            velocity: 40
        })
    );
    assert_eq!(state.press(c4, mouse, 92), None);

    assert_eq!(state.release(c4, midi), None);
    assert!(state.is_pressed(c4));

    assert_eq!(
        state.release(c4, mouse),
        Some(NoteEvent::NoteOff { note: c4 })
    );
    assert!(!state.is_pressed(c4));
}

#[test]
fn keyboard_state_supports_multiple_pointers_on_the_same_note() {
    let mut state = KeyboardState::new();
    let d4 = note(62);
    let first = SourceId::pointer(1);
    let second = SourceId::pointer(2);

    assert!(state.press(d4, first, 92).is_some());
    assert_eq!(state.press(d4, second, 64), None);

    assert_eq!(state.release(d4, first), None);
    assert_eq!(
        state.release(d4, second),
        Some(NoteEvent::NoteOff { note: d4 })
    );
}

#[test]
fn keyboard_state_ignores_auto_repeat_from_same_source() {
    let mut state = KeyboardState::new();
    let e4 = note(64);
    let key = SourceId::keyboard(0x12);

    assert_eq!(
        state.press(e4, key, 92),
        Some(NoteEvent::NoteOn {
            note: e4,
            velocity: 92
        })
    );
    assert_eq!(state.press(e4, key, 92), None);
    assert_eq!(state.press(e4, key, 1), None);
    assert!(state.is_pressed(e4));

    assert_eq!(
        state.release(e4, key),
        Some(NoteEvent::NoteOff { note: e4 })
    );
    assert_eq!(state.release(e4, key), None);
    assert!(!state.is_pressed(e4));
}

#[test]
fn keyboard_state_ignores_release_without_press() {
    let mut state = KeyboardState::new();
    let f4 = note(65);
    let key = SourceId::keyboard(0x21);
    let mouse = SourceId::pointer(3);

    assert_eq!(state.release(f4, key), None);
    assert!(!state.is_pressed(f4));

    assert!(state.press(f4, key, 92).is_some());
    assert_eq!(state.release(f4, mouse), None);
    assert!(state.is_pressed(f4));
    assert!(state.is_held_by(f4, key));
}

#[test]
fn keyboard_state_all_notes_off_releases_every_active_note_ascending() {
    let mut state = KeyboardState::new();
    let c4 = note(60);
    let g4 = note(67);
    let b5 = note(83);

    assert!(state.press(b5, SourceId::pointer(0), 92).is_some());
    assert!(state.press(c4, SourceId::keyboard(0x2C), 92).is_some());
    assert!(state.press(g4, SourceId::pointer(1), 92).is_some());
    assert_eq!(state.press(g4, midi_source(1, 4), 70), None);

    let released: Vec<NoteId> = state
        .all_notes_off()
        .map(|event| match event {
            NoteEvent::NoteOff { note } => note,
            other => panic!("expected NoteOff, got {other:?}"),
        })
        .collect();

    assert_eq!(released, vec![c4, g4, b5]);
    assert!(!state.is_pressed(c4));
    assert!(!state.is_pressed(g4));
    assert!(!state.is_pressed(b5));
    assert_eq!(state.all_notes_off().count(), 0);
}

#[test]
fn keyboard_state_event_order_is_deterministic() {
    fn simulate() -> Vec<NoteEvent> {
        let mut state = KeyboardState::new();
        let mut events = Vec::new();
        for (index, value) in [83u8, 60, 72, 64, 67].into_iter().enumerate() {
            let source = SourceId::pointer(index as u32);
            events.extend(state.press(note(value), source, 90));
            if value == 72 {
                events.extend(state.press(note(value), SourceId::keyboard(0x20), 90));
                events.extend(state.release(note(value), SourceId::keyboard(0x20)));
            }
        }
        events.extend(state.all_notes_off());
        events
    }

    let first = simulate();
    let second = simulate();

    assert_eq!(first, second);
    assert_eq!(first.len(), 10);
    assert_eq!(first.last(), Some(&NoteEvent::NoteOff { note: note(83) }));

    let released: Vec<NoteId> = first
        .iter()
        .filter_map(|event| match event {
            NoteEvent::NoteOff { note } => Some(*note),
            NoteEvent::NoteOn { .. } => None,
        })
        .collect();
    assert_eq!(
        released,
        vec![note(60), note(64), note(67), note(72), note(83)]
    );
}

#[test]
fn keyboard_state_promotes_silent_velocity_and_clamps_high_velocity() {
    let mut state = KeyboardState::new();
    let a4 = note(69);

    assert_eq!(
        state.press(a4, SourceId::pointer(0), 0),
        Some(NoteEvent::NoteOn {
            note: a4,
            velocity: 1
        })
    );
    assert_eq!(
        state.release(a4, SourceId::pointer(0)),
        Some(NoteEvent::NoteOff { note: a4 })
    );

    assert_eq!(
        state.press(a4, SourceId::pointer(0), 200),
        Some(NoteEvent::NoteOn {
            note: a4,
            velocity: 127
        })
    );
}

#[test]
fn keyboard_state_ignores_midi_channel_out_of_range() {
    assert_eq!(SourceId::midi(0, 16), None);
    assert_eq!(
        SourceId::midi(0, 15),
        Some(SourceId::Midi {
            device: 0,
            channel: 15
        })
    );
}

#[test]
fn velocity_curve_is_monotonic_and_bounded() {
    for curve in [
        VelocityCurve::Soft,
        VelocityCurve::Linear,
        VelocityCurve::Hard,
    ] {
        let mut previous = 0;
        for step in 0..=1000 {
            let value = curve.to_midi(step as f32 / 1000.0);
            assert!((1..=127).contains(&value), "{curve:?} menghasilkan {value}");
            assert!(value >= previous, "{curve:?} turun pada step {step}");
            previous = value;
        }
        assert_eq!(curve.to_midi(0.0), 1);
        assert_eq!(curve.to_midi(1.0), 127);
        assert_eq!(curve.to_midi(-1.0), 1);
        assert_eq!(curve.to_midi(2.0), 127);
        assert_eq!(curve.to_midi(f32::NAN), 1);
    }
}

#[test]
fn velocity_curve_orders_soft_linear_hard() {
    for raw in [0.25, 0.5, 0.72] {
        let soft = VelocityCurve::Soft.to_midi(raw);
        let linear = VelocityCurve::Linear.to_midi(raw);
        let hard = VelocityCurve::Hard.to_midi(raw);
        assert!(
            soft > linear,
            "soft {soft} harus > linear {linear} pada {raw}"
        );
        assert!(
            linear > hard,
            "linear {linear} harus > hard {hard} pada {raw}"
        );
    }
}

#[test]
fn velocity_config_defaults_to_092_and_clamps() {
    let mut config = VelocityConfig::default();
    assert_eq!(config.curve(), VelocityCurve::Linear);
    assert!((config.velocity() - 0.72).abs() < f32::EPSILON);
    assert_eq!(config.midi_velocity(), 92);

    config.set_velocity(0.0);
    assert!((config.velocity() - 0.1).abs() < 1e-6);
    config.set_velocity(3.0);
    assert!((config.velocity() - 1.0).abs() < 1e-6);
    assert_eq!(config.midi_velocity(), 127);

    config.set_velocity(f32::NAN);
    assert!((config.velocity() - 0.72).abs() < f32::EPSILON);

    config.set_curve(VelocityCurve::Soft);
    assert_eq!(config.curve(), VelocityCurve::Soft);
    assert!((1..=127).contains(&config.midi_velocity()));

    let clamped = VelocityConfig::new(VelocityCurve::Hard, 0.0);
    assert!((clamped.velocity() - 0.1).abs() < 1e-6);
}

#[test]
fn velocity_curve_maps_raw_midi_velocity() {
    for raw in 1..=127u8 {
        assert_eq!(VelocityCurve::Linear.map_midi(raw), raw);
    }

    for curve in [
        VelocityCurve::Soft,
        VelocityCurve::Linear,
        VelocityCurve::Hard,
    ] {
        let mut previous = 0;
        for raw in 1..=127u8 {
            let mapped = curve.map_midi(raw);
            assert!((1..=127).contains(&mapped));
            assert!(mapped >= previous, "{curve:?} turun pada velocity {raw}");
            previous = mapped;
        }
        assert_eq!(curve.map_midi(1), 1);
        assert_eq!(curve.map_midi(127), 127);
        assert_eq!(curve.map_midi(0), 1);
        assert_eq!(curve.map_midi(128), 127);
        assert_eq!(curve.map_midi(255), 127);
    }

    for raw in 1..=127u8 {
        let soft = VelocityCurve::Soft.map_midi(raw);
        let linear = VelocityCurve::Linear.map_midi(raw);
        let hard = VelocityCurve::Hard.map_midi(raw);
        assert!(soft >= linear, "soft {soft} < linear {linear} pada {raw}");
        assert!(linear >= hard, "linear {linear} < hard {hard} pada {raw}");
    }
    for raw in [2u8, 32, 63, 64, 96] {
        let soft = VelocityCurve::Soft.map_midi(raw);
        let linear = VelocityCurve::Linear.map_midi(raw);
        let hard = VelocityCurve::Hard.map_midi(raw);
        assert!(
            soft > linear,
            "soft {soft} harus > linear {linear} pada {raw}"
        );
        assert!(
            linear > hard,
            "linear {linear} harus > hard {hard} pada {raw}"
        );
    }
}

#[test]
fn keyboard_state_release_all_from_source_only_releases_that_source() {
    let mut state = KeyboardState::new();
    let c4 = note(60);
    let d4 = note(62);
    let e4 = note(64);
    let f4 = note(65);
    let g4 = note(67);
    let midi_ch0 = midi_source(0, 0);
    let midi_ch1 = midi_source(0, 1);
    let other_device = midi_source(1, 0);
    let mouse = SourceId::pointer(0);

    assert!(state.press(c4, midi_ch0, 100).is_some());
    assert_eq!(state.press(c4, mouse, 92), None);
    assert!(state.press(g4, midi_ch0, 60).is_some());
    assert!(state.press(d4, midi_ch0, 70).is_some());
    assert!(state.press(e4, midi_ch1, 80).is_some());
    assert!(state.press(f4, other_device, 90).is_some());

    let released: Vec<NoteId> = state
        .release_all_from_source(midi_ch0)
        .map(|event| match event {
            NoteEvent::NoteOff { note } => note,
            other => panic!("expected NoteOff, got {other:?}"),
        })
        .collect();
    assert_eq!(released, vec![d4, g4]);

    assert!(!state.is_held_by(c4, midi_ch0));
    assert!(state.is_held_by(c4, mouse));
    assert!(state.is_pressed(c4));
    assert!(!state.is_pressed(d4));
    assert!(!state.is_pressed(g4));
    assert!(state.is_held_by(e4, midi_ch1));
    assert!(state.is_held_by(f4, other_device));
    assert_eq!(state.release_all_from_source(midi_ch0).count(), 0);

    assert_eq!(
        state.release(c4, mouse),
        Some(NoteEvent::NoteOff { note: c4 })
    );
}

#[test]
fn keyboard_state_release_all_from_device_releases_all_channels_and_keeps_other_sources() {
    let mut state = KeyboardState::new();
    let c4 = note(60);
    let d4 = note(62);
    let e4 = note(64);
    let f4 = note(65);
    let g4 = note(67);
    let dev0_ch0 = midi_source(0, 0);
    let dev0_ch15 = midi_source(0, 15);
    let dev1_ch0 = midi_source(1, 0);
    let mouse = SourceId::pointer(2);

    assert!(state.press(e4, dev1_ch0, 90).is_some());
    assert!(state.press(c4, dev0_ch0, 100).is_some());
    assert_eq!(state.press(c4, dev1_ch0, 80), None);
    assert!(state.press(d4, dev0_ch15, 70).is_some());
    assert!(state.press(f4, mouse, 92).is_some());
    assert!(state.press(g4, dev0_ch0, 60).is_some());
    assert_eq!(state.press(g4, mouse, 92), None);

    let released: Vec<NoteId> = state
        .release_all_from_device(0)
        .map(|event| match event {
            NoteEvent::NoteOff { note } => note,
            other => panic!("expected NoteOff, got {other:?}"),
        })
        .collect();
    assert_eq!(released, vec![d4]);

    assert!(!state.is_held_by(c4, dev0_ch0));
    assert!(state.is_held_by(c4, dev1_ch0));
    assert!(state.is_pressed(c4));
    assert!(!state.is_pressed(d4));
    assert!(state.is_held_by(e4, dev1_ch0));
    assert!(state.is_held_by(f4, mouse));
    assert!(!state.is_held_by(g4, dev0_ch0));
    assert!(state.is_held_by(g4, mouse));
    assert!(state.is_pressed(g4));

    let released: Vec<NoteId> = state
        .release_all_from_device(1)
        .map(|event| match event {
            NoteEvent::NoteOff { note } => note,
            other => panic!("expected NoteOff, got {other:?}"),
        })
        .collect();
    assert_eq!(released, vec![c4, e4]);

    assert!(!state.is_pressed(c4));
    assert!(!state.is_pressed(e4));
    assert!(state.is_pressed(f4));
    assert!(state.is_pressed(g4));
    assert_eq!(state.release_all_from_device(1).count(), 0);
}

#[test]
fn keyboard_state_release_iterators_clean_state_even_if_not_exhausted() {
    let mut state = KeyboardState::new();
    let c4 = note(60);
    let e4 = note(64);
    let g4 = note(67);
    let source = midi_source(3, 7);
    let other_device = midi_source(4, 0);
    let device = 5u16;
    let dev_ch0 = midi_source(device, 0);
    let dev_ch2 = midi_source(device, 2);

    assert!(state.press(c4, source, 100).is_some());
    assert!(state.press(g4, source, 100).is_some());
    let first = state.release_all_from_source(source).next();
    assert_eq!(first, Some(NoteEvent::NoteOff { note: c4 }));
    assert!(!state.is_pressed(c4));
    assert!(!state.is_pressed(g4));
    assert!(!state.is_held_by(g4, source));
    assert_eq!(state.release_all_from_source(source).count(), 0);

    assert!(state.press(c4, dev_ch0, 100).is_some());
    assert!(state.press(g4, dev_ch2, 100).is_some());
    assert!(state.press(e4, other_device, 100).is_some());
    let _iterator = state.release_all_from_device(device);
    assert!(!state.is_pressed(c4));
    assert!(!state.is_pressed(g4));
    assert!(state.is_held_by(e4, other_device));
    assert_eq!(state.release_all_from_device(device).count(), 0);
}
