//! Model pitch Pino.
//!
//! Sumber kebenaran pitch adalah nomor nada MIDI (`NoteId`). Nama nada, oktaf,
//! dan warna tuts selalu diturunkan dari nomor itu dan tidak pernah disimpan.

use std::fmt;

/// Nomor nada MIDI yang tervalidasi (0–127).
///
/// Konvensi oktaf notasi ilmiah: MIDI 60 = C4 (middle C).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NoteId(u8);

impl NoteId {
    /// Nomor MIDI terendah yang valid.
    pub const MIN: u8 = 0;
    /// Nomor MIDI tertinggi yang valid.
    pub const MAX: u8 = 127;
    /// Middle C (C4 = MIDI 60).
    pub const MIDDLE_C: NoteId = NoteId(60);

    /// Membuat `NoteId` dari nomor MIDI; `None` bila di luar 0–127.
    pub const fn new(value: u8) -> Option<Self> {
        if value <= Self::MAX {
            Some(Self(value))
        } else {
            None
        }
    }

    /// Nomor MIDI mentah.
    pub const fn value(self) -> u8 {
        self.0
    }

    /// Kelas nada 0–11, dengan 0 = C.
    pub const fn pitch_class(self) -> u8 {
        self.0 % 12
    }

    /// Oktaf notasi ilmiah: MIDI 60 = C4, MIDI 0 = C-1, MIDI 127 = G9.
    pub const fn octave(self) -> i8 {
        (self.0 / 12) as i8 - 1
    }

    /// `true` untuk kelas nada kres (C#, D#, F#, G#, A#).
    pub const fn is_black(self) -> bool {
        matches!(self.pitch_class(), 1 | 3 | 6 | 8 | 10)
    }

    /// Nama kelas nada tanpa oktaf, mis. `C` atau `F#`.
    pub const fn pitch_name(self) -> &'static str {
        PITCH_NAMES[self.pitch_class() as usize]
    }
}

impl From<NoteId> for u8 {
    fn from(id: NoteId) -> Self {
        id.value()
    }
}

/// Nama kelas nada, diindeks dengan `NoteId::pitch_class`. Ejaan memakai kres.
const PITCH_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

impl fmt::Display for NoteId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.pitch_name(), self.octave())
    }
}

/// Nama nada dalam notasi ilmiah, mis. `C4` atau `F#5`.
pub fn note_name(id: NoteId) -> String {
    id.to_string()
}

/// Natural 14 bawaan MVP: C4–B5 tanpa kres, urut menaik.
const NATURAL_14: [NoteId; 14] = [
    NoteId(60), // C4
    NoteId(62), // D4
    NoteId(64), // E4
    NoteId(65), // F4
    NoteId(67), // G4
    NoteId(69), // A4
    NoteId(71), // B4
    NoteId(72), // C5
    NoteId(74), // D5
    NoteId(76), // E5
    NoteId(77), // F5
    NoteId(79), // G5
    NoteId(81), // A5
    NoteId(83), // B5
];

/// Daftar eksplisit Natural 14 (MIDI 60–83, hanya tuts putih), urut menaik.
pub const fn natural_14() -> [NoteId; 14] {
    NATURAL_14
}
