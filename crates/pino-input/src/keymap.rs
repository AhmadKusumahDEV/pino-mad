//! Pemetaan tombol fisik keyboard komputer ke Natural 14 (FR-KEY-003).
//!
//! Posisi tombol memakai kode usage USB HID sehingga tidak bergantung pada
//! layout karakter atau egui. Lapisan UI menerjemahkan `physical_key` egui ke
//! [`PhysicalKey`], lalu memakai [`PhysicalKey::note`] dan
//! [`PhysicalKey::source`] untuk state keyboard.

use pino_core::{natural_14, NoteId};

use crate::state::SourceId;

const NATURAL_14_NOTES: [NoteId; 14] = natural_14();

/// Tombol fisik yang dipetakan ke Natural 14, urut C4–B5.
///
/// Nilai diskriminan adalah kode usage USB HID (halaman Keyboard/Keypad),
/// bukan karakter hasil layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u32)]
pub enum PhysicalKey {
    Z = 0x1D,
    X = 0x1B,
    C = 0x06,
    V = 0x19,
    B = 0x05,
    N = 0x11,
    M = 0x10,
    Q = 0x14,
    W = 0x1A,
    E = 0x08,
    R = 0x15,
    T = 0x17,
    Y = 0x1C,
    U = 0x18,
}

impl PhysicalKey {
    /// Empat belas tombol terpeta, urut C4–B5.
    pub const ALL: [Self; 14] = [
        Self::Z,
        Self::X,
        Self::C,
        Self::V,
        Self::B,
        Self::N,
        Self::M,
        Self::Q,
        Self::W,
        Self::E,
        Self::R,
        Self::T,
        Self::Y,
        Self::U,
    ];

    /// Nada Natural 14 yang dipicu tombol ini.
    pub const fn note(self) -> NoteId {
        match self {
            Self::Z => NATURAL_14_NOTES[0],
            Self::X => NATURAL_14_NOTES[1],
            Self::C => NATURAL_14_NOTES[2],
            Self::V => NATURAL_14_NOTES[3],
            Self::B => NATURAL_14_NOTES[4],
            Self::N => NATURAL_14_NOTES[5],
            Self::M => NATURAL_14_NOTES[6],
            Self::Q => NATURAL_14_NOTES[7],
            Self::W => NATURAL_14_NOTES[8],
            Self::E => NATURAL_14_NOTES[9],
            Self::R => NATURAL_14_NOTES[10],
            Self::T => NATURAL_14_NOTES[11],
            Self::Y => NATURAL_14_NOTES[12],
            Self::U => NATURAL_14_NOTES[13],
        }
    }

    /// Kode fisik stabil untuk [`SourceId::Keyboard`].
    pub const fn scan_code(self) -> u32 {
        self as u32
    }

    /// Sumber input keyboard untuk tombol fisik ini.
    pub const fn source(self) -> SourceId {
        SourceId::keyboard(self.scan_code())
    }
}

/// Nada untuk tombol fisik yang dikenal.
pub const fn note_for(key: PhysicalKey) -> NoteId {
    key.note()
}
