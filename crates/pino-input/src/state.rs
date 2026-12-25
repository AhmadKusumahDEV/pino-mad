//! State keyboard berbasis himpunan sumber input.
//!
//! Satu nada dapat ditahan beberapa sumber sekaligus (pointer, keyboard
//! komputer, MIDI). State pressed ditentukan oleh himpunan sumber, bukan
//! counter; note-on keluar hanya saat sumber pertama menekan dan note-off hanya
//! saat sumber terakhir melepas. Tidak ada alokasi heap per event: seluruh
//! state disimpan dalam array tetap untuk 128 nada.

use pino_core::NoteId;

use crate::velocity::{MAX_MIDI_VELOCITY, MIN_MIDI_VELOCITY};

/// Jumlah nada MIDI yang dilacak.
const NOTE_COUNT: usize = 128;

/// Kapasitas sumber aktif per nada.
///
/// Cukup untuk 10 pointer touch, keyboard komputer, dan beberapa device MIDI
/// pada nada yang sama. Bila penuh, press baru diabaikan sehingga nada tetap
/// pressed oleh sumber lama dan tidak pernah stuck.
const MAX_SOURCES_PER_NOTE: usize = 16;

/// Identitas unik satu sumber input.
///
/// Kunci mengikuti docs/02 §4.2: `mouse:pointer_id`, `key:scan_code`, dan
/// `midi:device_id:channel`. Bentuknya `Copy` dan bebas alokasi.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SourceId {
    /// Mouse atau pointer touch dengan id dari UI.
    Pointer(u32),
    /// Keyboard komputer berdasarkan scan code fisik, bukan karakter layout.
    Keyboard(u32),
    /// Device MIDI dan channel-nya.
    Midi { device: u16, channel: u8 },
}

impl SourceId {
    /// Sumber pointer (mouse atau touch).
    pub const fn pointer(pointer_id: u32) -> Self {
        Self::Pointer(pointer_id)
    }

    /// Sumber keyboard komputer berdasarkan scan code fisik.
    pub const fn keyboard(scan_code: u32) -> Self {
        Self::Keyboard(scan_code)
    }

    /// Sumber MIDI; `None` bila channel di luar 0–15.
    pub const fn midi(device: u16, channel: u8) -> Option<Self> {
        if channel < 16 {
            Some(Self::Midi { device, channel })
        } else {
            None
        }
    }
}

/// Event musik yang dapat dikirim ke antrean audio.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteEvent {
    /// Nada mulai berbunyi; velocity selalu 1–127.
    NoteOn { note: NoteId, velocity: u8 },
    /// Nada berhenti berbunyi.
    NoteOff { note: NoteId },
}

impl NoteEvent {
    /// Nada yang dirujuk event ini.
    pub fn note(self) -> NoteId {
        match self {
            Self::NoteOn { note, .. } | Self::NoteOff { note } => note,
        }
    }
}

/// Himpunan sumber aktif untuk satu nada.
#[derive(Clone, Copy, Debug)]
struct NoteSources {
    entries: [Option<SourceId>; MAX_SOURCES_PER_NOTE],
}

impl NoteSources {
    const EMPTY: Self = Self {
        entries: [None; MAX_SOURCES_PER_NOTE],
    };

    fn contains(&self, source: SourceId) -> bool {
        self.entries.contains(&Some(source))
    }

    fn is_empty(&self) -> bool {
        self.entries.iter().all(Option::is_none)
    }

    fn len(&self) -> usize {
        self.entries.iter().flatten().count()
    }

    /// Menambah sumber; `false` bila sudah ada atau kapasitas penuh.
    fn insert(&mut self, source: SourceId) -> bool {
        if self.contains(source) {
            return false;
        }
        match self.entries.iter().position(Option::is_none) {
            Some(index) => {
                self.entries[index] = Some(source);
                true
            }
            None => false,
        }
    }

    /// Menghapus sumber; `false` bila sumber tidak sedang menekan nada ini.
    fn remove(&mut self, source: SourceId) -> bool {
        match self.entries.iter().position(|entry| *entry == Some(source)) {
            Some(index) => {
                self.entries[index] = None;
                true
            }
            None => false,
        }
    }

    /// Menghapus seluruh sumber MIDI dari device tertentu; `true` bila ada
    /// entri yang dihapus.
    fn remove_device(&mut self, device: u16) -> bool {
        let mut removed = false;
        for entry in &mut self.entries {
            if matches!(*entry, Some(SourceId::Midi { device: d, .. }) if d == device) {
                *entry = None;
                removed = true;
            }
        }
        removed
    }
}

impl Default for NoteSources {
    fn default() -> Self {
        Self::EMPTY
    }
}

/// State pressed untuk seluruh 128 nada.
#[derive(Clone, Copy, Debug)]
pub struct KeyboardState {
    notes: [NoteSources; NOTE_COUNT],
}

impl KeyboardState {
    /// State kosong: tidak ada nada yang ditekan.
    pub const fn new() -> Self {
        Self {
            notes: [NoteSources::EMPTY; NOTE_COUNT],
        }
    }

    /// Mencatat press dari satu sumber.
    ///
    /// Mengembalikan `NoteOn` hanya bila ini sumber pertama untuk nada
    /// tersebut. Press berulang dari sumber yang sama (auto-repeat) diabaikan.
    /// Velocity 0 dipromosikan ke 1 dan nilai di atas 127 dijepit.
    pub fn press(&mut self, note: NoteId, source: SourceId, velocity: u8) -> Option<NoteEvent> {
        let sources = &mut self.notes[usize::from(note.value())];
        if !sources.insert(source) {
            return None;
        }
        if sources.len() != 1 {
            return None;
        }
        let velocity = velocity.clamp(MIN_MIDI_VELOCITY, MAX_MIDI_VELOCITY);
        Some(NoteEvent::NoteOn { note, velocity })
    }

    /// Mencatat release dari satu sumber.
    ///
    /// Mengembalikan `NoteOff` hanya bila ini sumber terakhir yang melepas.
    /// Release dari sumber yang tidak menekan nada ini diabaikan.
    pub fn release(&mut self, note: NoteId, source: SourceId) -> Option<NoteEvent> {
        let sources = &mut self.notes[usize::from(note.value())];
        if !sources.remove(source) {
            return None;
        }
        if !sources.is_empty() {
            return None;
        }
        Some(NoteEvent::NoteOff { note })
    }

    /// `true` bila minimal satu sumber masih menahan nada ini.
    pub fn is_pressed(&self, note: NoteId) -> bool {
        !self.notes[usize::from(note.value())].is_empty()
    }

    /// `true` bila sumber tertentu sedang menahan nada ini.
    pub fn is_held_by(&self, note: NoteId, source: SourceId) -> bool {
        self.notes[usize::from(note.value())].contains(source)
    }

    /// Melepas seluruh nada (FR-KEY-004) dan mengosongkan state.
    ///
    /// Iterator mengeluarkan `NoteOff` untuk setiap nada yang aktif, urut
    /// menaik menurut `NoteId`, sehingga urutan event deterministik.
    pub fn all_notes_off(&mut self) -> AllNotesOff {
        let mut pending = [false; NOTE_COUNT];
        for (index, sources) in self.notes.iter_mut().enumerate() {
            if !sources.is_empty() {
                pending[index] = true;
                *sources = NoteSources::EMPTY;
            }
        }
        AllNotesOff { pending, index: 0 }
    }

    /// Melepas seluruh nada milik satu sumber (mis. CC123 untuk satu channel
    /// MIDI) tanpa alokasi.
    ///
    /// State langsung bersih walaupun iterator tidak dihabiskan. `NoteOff`
    /// hanya dikeluarkan untuk nada yang menjadi kosong, sehingga nada yang
    /// masih ditahan sumber lain tetap berbunyi.
    pub fn release_all_from_source(&mut self, source: SourceId) -> AllNotesOff {
        let mut pending = [false; NOTE_COUNT];
        for (index, sources) in self.notes.iter_mut().enumerate() {
            if sources.remove(source) && sources.is_empty() {
                pending[index] = true;
            }
        }
        AllNotesOff { pending, index: 0 }
    }

    /// Melepas seluruh nada milik satu device MIDI di semua channel (mis.
    /// perangkat dicabut) tanpa alokasi.
    ///
    /// State langsung bersih walaupun iterator tidak dihabiskan. Nada yang
    /// masih ditahan sumber lain atau device lain tetap berbunyi.
    pub fn release_all_from_device(&mut self, device: u16) -> AllNotesOff {
        let mut pending = [false; NOTE_COUNT];
        for (index, sources) in self.notes.iter_mut().enumerate() {
            if sources.remove_device(device) && sources.is_empty() {
                pending[index] = true;
            }
        }
        AllNotesOff { pending, index: 0 }
    }
}

impl Default for KeyboardState {
    fn default() -> Self {
        Self::new()
    }
}

/// Iterator `NoteOff` urut menaik hasil pelepasan massal [`KeyboardState`].
#[derive(Clone, Debug)]
pub struct AllNotesOff {
    pending: [bool; NOTE_COUNT],
    index: usize,
}

impl Iterator for AllNotesOff {
    type Item = NoteEvent;

    fn next(&mut self) -> Option<Self::Item> {
        while self.index < NOTE_COUNT {
            let index = self.index;
            self.index += 1;
            if !self.pending[index] {
                continue;
            }
            if let Some(note) = NoteId::new(index as u8) {
                return Some(NoteEvent::NoteOff { note });
            }
        }
        None
    }
}
