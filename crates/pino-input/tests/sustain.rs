//! Test state sustain (P3-004): OR sumber, pelepasan, dan kapasitas tetap.

use pino_input::{SustainSource, SustainState, MAX_SUSTAIN_SOURCES};

fn midi(device: u16, channel: u8) -> SustainSource {
    SustainSource::midi(device, channel).expect("channel MIDI valid")
}

#[test]
fn sustain_state_is_or_of_space_and_midi_sources() {
    let mut state = SustainState::new();
    assert!(!state.is_active());
    assert_eq!(state.press(SustainSource::Space), Some(true));
    assert!(state.is_active());
    assert!(!state.has_midi_source());
    assert_eq!(
        state.press(SustainSource::Space),
        None,
        "press berulang diabaikan"
    );
    assert_eq!(
        state.press(midi(0, 0)),
        None,
        "sumber kedua tidak mengubah gabungan"
    );
    assert!(state.has_midi_source());

    assert_eq!(
        state.release(SustainSource::Space),
        None,
        "melepas Spasi saat pedal MIDI aktif tidak mematikan sustain"
    );
    assert!(state.is_active());
    assert!(!state.contains(SustainSource::Space));
    assert!(state.contains(midi(0, 0)));

    assert_eq!(state.release(midi(0, 0)), Some(false));
    assert!(!state.is_active());
    assert!(!state.has_midi_source());
    assert_eq!(
        state.release(midi(0, 0)),
        None,
        "release tanpa press diabaikan"
    );
}

#[test]
fn sustain_state_midi_pedal_keeps_sustain_when_space_released_first_and_vice_versa() {
    let mut state = SustainState::new();
    assert_eq!(state.press(midi(1, 3)), Some(true));
    assert_eq!(state.press(SustainSource::Space), None);
    assert_eq!(
        state.release(midi(1, 3)),
        None,
        "Spasi masih menahan sustain"
    );
    assert!(state.is_active());
    assert_eq!(state.release(SustainSource::Space), Some(false));
    assert!(!state.is_active());
}

#[test]
fn sustain_state_release_all_device_removes_only_that_device() {
    let mut state = SustainState::new();
    assert_eq!(state.press(midi(0, 0)), Some(true));
    assert_eq!(state.press(midi(0, 15)), None);
    assert_eq!(state.press(midi(1, 0)), None);
    assert_eq!(state.press(SustainSource::Space), None);
    assert_eq!(state.active_sources(), 4);

    assert_eq!(state.release_all_from_device(0), None);
    assert!(!state.contains(midi(0, 0)));
    assert!(!state.contains(midi(0, 15)));
    assert!(state.contains(midi(1, 0)));
    assert!(state.contains(SustainSource::Space));
    assert!(state.is_active());
    assert_eq!(state.active_sources(), 2);

    assert_eq!(
        state.release_all_from_device(0),
        None,
        "device sudah tidak ada"
    );

    assert_eq!(state.release(SustainSource::Space), None);
    assert_eq!(state.release_all_from_device(1), Some(false));
    assert!(!state.is_active());
    assert_eq!(state.active_sources(), 0);
}

#[test]
fn sustain_state_release_all_clears_every_source_once() {
    let mut state = SustainState::new();
    assert_eq!(
        state.release_all(),
        None,
        "state kosong tidak mengeluarkan perubahan"
    );
    assert_eq!(state.press(SustainSource::Space), Some(true));
    assert_eq!(state.press(midi(2, 4)), None);
    assert_eq!(state.release_all(), Some(false));
    assert!(!state.is_active());
    assert_eq!(state.active_sources(), 0);
    assert!(!state.contains(SustainSource::Space));
    assert!(!state.contains(midi(2, 4)));
    assert_eq!(state.release_all(), None);
}

#[test]
fn sustain_state_full_capacity_never_sticks_active() {
    let mut state = SustainState::new();
    for index in 0..MAX_SUSTAIN_SOURCES {
        let source = midi((index / 16) as u16, (index % 16) as u8);
        let change = state.press(source);
        if index == 0 {
            assert_eq!(change, Some(true));
        } else {
            assert_eq!(change, None);
        }
    }
    assert_eq!(state.active_sources(), MAX_SUSTAIN_SOURCES);
    assert!(state.is_active());

    let extra = midi(99, 0);
    assert!(!state.contains(extra));
    assert_eq!(
        state.press(extra),
        None,
        "press saat kapasitas penuh diabaikan"
    );
    assert!(!state.contains(extra));

    let mut last_change = None;
    for index in 0..MAX_SUSTAIN_SOURCES {
        let source = midi((index / 16) as u16, (index % 16) as u8);
        last_change = state.release(source);
        if index + 1 < MAX_SUSTAIN_SOURCES {
            assert_eq!(last_change, None, "sumber lain masih aktif");
        }
    }
    assert_eq!(last_change, Some(false));
    assert!(!state.is_active());
    assert_eq!(
        state.release(extra),
        None,
        "sumber yang ditolak tidak bisa tersangkut"
    );
    assert_eq!(state.active_sources(), 0);
}

#[test]
fn sustain_source_validates_midi_channel() {
    assert_eq!(
        SustainSource::midi(0, 0),
        Some(SustainSource::Midi {
            device: 0,
            channel: 0
        })
    );
    assert_eq!(
        SustainSource::midi(7, 15),
        Some(SustainSource::Midi {
            device: 7,
            channel: 15
        })
    );
    assert_eq!(SustainSource::midi(0, 16), None);
    assert_eq!(SustainSource::space(), SustainSource::Space);
}
