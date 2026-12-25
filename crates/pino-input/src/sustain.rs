//! State sustain pedal berbasis himpunan sumber aktif.
//!
//! Spasi dan pedal MIDI (per device dan channel) digabung dengan logika OR:
//! sustain aktif selama minimal satu sumber aktif. Perubahan status gabungan
//! dikeluarkan hanya saat bernilai benar-benar berubah. Seluruh state disimpan
//! dalam array tetap tanpa alokasi heap.

/// Kapasitas sumber sustain aktif.
///
/// Cukup untuk Spasi dan 16 channel pada beberapa device MIDI. Bila penuh,
/// press baru diabaikan sehingga sumber yang tidak tercatat tidak pernah
/// membuat sustain tersangkut aktif.
pub const MAX_SUSTAIN_SOURCES: usize = 32;

/// Identitas satu sumber sustain.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SustainSource {
    /// Tombol Spasi pada keyboard komputer.
    Space,
    /// Pedal sustain MIDI untuk satu device dan channel.
    Midi { device: u16, channel: u8 },
}

impl SustainSource {
    /// Sumber pedal Spasi.
    pub const fn space() -> Self {
        Self::Space
    }

    /// Sumber pedal MIDI; `None` bila channel di luar 0–15.
    pub const fn midi(device: u16, channel: u8) -> Option<Self> {
        if channel < 16 {
            Some(Self::Midi { device, channel })
        } else {
            None
        }
    }
}

/// Himpunan sumber sustain aktif dengan status gabungan OR.
#[derive(Clone, Copy, Debug)]
pub struct SustainState {
    entries: [Option<SustainSource>; MAX_SUSTAIN_SOURCES],
}

impl SustainState {
    /// State kosong: sustain nonaktif.
    pub const fn new() -> Self {
        Self {
            entries: [None; MAX_SUSTAIN_SOURCES],
        }
    }

    /// `true` bila minimal satu sumber aktif.
    pub fn is_active(&self) -> bool {
        self.entries.iter().any(Option::is_some)
    }

    /// `true` bila sumber tertentu sedang aktif.
    pub fn contains(&self, source: SustainSource) -> bool {
        self.entries.contains(&Some(source))
    }

    /// Jumlah sumber aktif yang tercatat.
    pub fn active_sources(&self) -> usize {
        self.entries.iter().flatten().count()
    }

    /// `true` bila minimal satu sumber sustain berasal dari pedal MIDI.
    pub fn has_midi_source(&self) -> bool {
        self.entries
            .iter()
            .any(|entry| matches!(entry, Some(SustainSource::Midi { .. })))
    }

    /// Menekan sustain dari satu sumber.
    ///
    /// Mengembalikan `Some(true)` hanya saat status gabungan berubah dari
    /// nonaktif menjadi aktif. Press berulang, press saat sumber lain sudah
    /// aktif, atau press saat kapasitas penuh mengembalikan `None`.
    pub fn press(&mut self, source: SustainSource) -> Option<bool> {
        if self.contains(source) {
            return None;
        }
        let was_active = self.is_active();
        let slot = self.entries.iter_mut().find(|entry| entry.is_none())?;
        *slot = Some(source);
        if was_active {
            None
        } else {
            Some(true)
        }
    }

    /// Melepas sustain dari satu sumber.
    ///
    /// Mengembalikan `Some(false)` hanya saat sumber terakhir dilepas sehingga
    /// status gabungan menjadi nonaktif.
    pub fn release(&mut self, source: SustainSource) -> Option<bool> {
        let slot = self
            .entries
            .iter_mut()
            .find(|entry| **entry == Some(source))?;
        *slot = None;
        if self.is_active() {
            None
        } else {
            Some(false)
        }
    }

    /// Melepas semua sumber sustain milik satu device MIDI (semua channel).
    ///
    /// Mengembalikan `Some(false)` hanya bila pelepasan ini membuat status
    /// gabungan menjadi nonaktif.
    pub fn release_all_from_device(&mut self, device: u16) -> Option<bool> {
        let mut removed = false;
        for entry in &mut self.entries {
            if matches!(*entry, Some(SustainSource::Midi { device: d, .. }) if d == device) {
                *entry = None;
                removed = true;
            }
        }
        if removed && !self.is_active() {
            Some(false)
        } else {
            None
        }
    }

    /// Melepas seluruh sumber sustain.
    ///
    /// Mengembalikan `Some(false)` hanya bila sebelumnya sustain aktif.
    pub fn release_all(&mut self) -> Option<bool> {
        let was_active = self.is_active();
        self.entries = [None; MAX_SUSTAIN_SOURCES];
        if was_active {
            Some(false)
        } else {
            None
        }
    }
}

impl Default for SustainState {
    fn default() -> Self {
        Self::new()
    }
}
