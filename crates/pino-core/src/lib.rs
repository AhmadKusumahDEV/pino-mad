//! Tipe domain inti Pino.
//!
//! Semua pitch memakai MIDI note number (`NoteId`); nama nada adalah fungsi turunan.

use std::fmt;

/// Nomor nada MIDI yang tervalidasi (0–127).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NoteId(u8);

impl NoteId {
    pub const MIN: u8 = 0;
    pub const MAX: u8 = 127;

    /// Membuat `NoteId` dari nomor MIDI; `None` bila di luar 0–127.
    pub fn new(value: u8) -> Option<Self> {
        (Self::MIN..=Self::MAX)
            .contains(&value)
            .then_some(Self(value))
    }

    pub fn value(self) -> u8 {
        self.0
    }

    /// Kelas nada 0–11, dengan 0 = C.
    pub fn pitch_class(self) -> u8 {
        self.0 % 12
    }

    /// Oktaf notasi ilmiah: MIDI 60 = C4.
    pub fn octave(self) -> i8 {
        (self.0 / 12) as i8 - 1
    }

    pub fn is_black(self) -> bool {
        matches!(self.pitch_class(), 1 | 3 | 6 | 8 | 10)
    }
}

const NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

impl fmt::Display for NoteId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", NAMES[self.pitch_class() as usize], self.octave())
    }
}

/// Nama nada dalam notasi ilmiah, mis. `C4` atau `F#5`.
pub fn note_name(id: NoteId) -> String {
    id.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(value: u8) -> NoteId {
        NoteId::new(value).expect("nomor MIDI valid")
    }

    #[test]
    fn rejects_values_above_midi_range() {
        assert!(NoteId::new(127).is_some());
        assert!(NoteId::new(128).is_none());
        assert!(NoteId::new(255).is_none());
    }

    #[test]
    fn names_mvp_natural_range() {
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
        for (value, name) in expected {
            assert_eq!(note_name(note(value)), name);
            assert!(!note(value).is_black(), "{name} harus tuts putih");
        }
    }

    #[test]
    fn names_sharps_and_range_edges() {
        assert_eq!(note_name(note(61)), "C#4");
        assert_eq!(note_name(note(78)), "F#5");
        assert!(note(61).is_black());
        assert_eq!(note_name(note(0)), "C-1");
        assert_eq!(note_name(note(127)), "G9");
    }
}
