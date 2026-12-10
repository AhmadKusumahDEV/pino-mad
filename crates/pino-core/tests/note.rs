use pino_core::{natural_14, note_name, NoteId};

fn note(value: u8) -> NoteId {
    NoteId::new(value).expect("nomor MIDI valid")
}

const NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

#[test]
fn c4_is_midi_60() {
    let c4 = note(60);
    assert_eq!(c4, NoteId::MIDDLE_C);
    assert_eq!(note_name(c4), "C4");
    assert_eq!(c4.octave(), 4);
    assert_eq!(c4.pitch_class(), 0);
    assert!(!c4.is_black());
}

#[test]
fn b5_is_midi_83() {
    let b5 = note(83);
    assert_eq!(note_name(b5), "B5");
    assert_eq!(b5.octave(), 5);
    assert!(!b5.is_black());
}

#[test]
fn names_sharps_as_black_keys() {
    let c_sharp = note(61);
    assert_eq!(note_name(c_sharp), "C#4");
    assert_eq!(c_sharp.pitch_name(), "C#");
    assert!(c_sharp.is_black());
    assert_eq!(note_name(note(78)), "F#5");
    assert!(note(78).is_black());
}

#[test]
fn accepts_full_midi_range() {
    for value in 0..=127u8 {
        let id = NoteId::new(value).expect("0–127 harus valid");
        assert_eq!(id.value(), value);
        assert_eq!(u8::from(id), value);
    }
}

#[test]
fn rejects_values_above_127() {
    for value in 128..=255u8 {
        assert!(NoteId::new(value).is_none(), "{value} harus ditolak");
    }
}

#[test]
fn names_all_128_midi_notes() {
    for value in 0..=127u8 {
        let id = note(value);
        let octave = i32::from(value / 12) - 1;
        let expected = format!("{}{}", NAMES[usize::from(value % 12)], octave);
        assert_eq!(note_name(id), expected, "MIDI {value}");
        assert_eq!(id.to_string(), expected);
        let black = NAMES[usize::from(value % 12)].ends_with('#');
        assert_eq!(id.is_black(), black, "MIDI {value}");
    }
    assert_eq!(note_name(note(0)), "C-1");
    assert_eq!(note_name(note(127)), "G9");
}

#[test]
fn natural_14_matches_spec() {
    let expected = [
        (60, "C4"),
        (62, "D4"),
        (64, "E4"),
        (65, "F4"),
        (67, "G4"),
        (69, "A4"),
        (71, "B4"),
        (72, "C5"),
        (74, "D5"),
        (76, "E5"),
        (77, "F5"),
        (79, "G5"),
        (81, "A5"),
        (83, "B5"),
    ];
    let notes = natural_14();
    assert_eq!(notes.len(), 14);
    for (id, (value, name)) in notes.iter().zip(expected) {
        assert_eq!(id.value(), value);
        assert_eq!(note_name(*id), name);
        assert!(!id.is_black(), "{name} harus tuts putih");
    }
}

#[test]
fn natural_14_is_strictly_ascending() {
    let notes = natural_14();
    assert!(notes.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(notes.first().map(|id| id.value()), Some(60));
    assert_eq!(notes.last().map(|id| id.value()), Some(83));
}

#[test]
fn natural_14_covers_every_white_key_in_range() {
    let whites: Vec<u8> = (60..=83u8).filter(|v| !note(*v).is_black()).collect();
    let naturals: Vec<u8> = natural_14().iter().map(|id| id.value()).collect();
    assert_eq!(naturals, whites);
}
