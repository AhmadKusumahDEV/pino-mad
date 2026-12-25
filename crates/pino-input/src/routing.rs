//! Perutean gabungan input UI dan MIDI menjadi event engine.
//!
//! Seluruh UI (pointer, keyboard komputer, Spasi) dihitung sebagai satu sumber,
//! sedangkan setiap channel MIDI pada perangkat aktif adalah sumber tersendiri.
//! NoteOn keluar hanya saat sumber pertama menekan dan NoteOff hanya saat
//! sumber terakhir melepas; sustain digabung OR. Modul ini murni dan tidak
//! mengenal thread, audio, atau perangkat nyata.

use pino_core::{natural_14, NoteId};

use crate::state::{KeyboardState, NoteEvent, SourceId};
use crate::sustain::{SustainSource, SustainState};
use crate::velocity::VelocityCurve;

/// Sumber tunggal untuk seluruh input UI di perutean ini.
pub const UI_SOURCE: SourceId = SourceId::pointer(0);
/// Sumber sustain untuk status gabungan UI.
pub const UI_SUSTAIN_SOURCE: SustainSource = SustainSource::Space;
/// Jumlah perangkat MIDI yang diingat untuk pelepasan massal.
pub const MAX_REMEMBERED_DEVICES: usize = 8;

/// Event kecil yang siap dikirim ke engine audio.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoutedEvent {
    /// Nada mulai berbunyi dengan velocity MIDI 1–127.
    NoteOn { note: NoteId, velocity: u8 },
    /// Nada berhenti berbunyi.
    NoteOff { note: NoteId },
    /// Status sustain gabungan berubah.
    Sustain(bool),
    /// Seluruh nada harus dihentikan.
    AllNotesOff,
}

impl From<NoteEvent> for RoutedEvent {
    fn from(event: NoteEvent) -> Self {
        match event {
            NoteEvent::NoteOn { note, velocity } => Self::NoteOn { note, velocity },
            NoteEvent::NoteOff { note } => Self::NoteOff { note },
        }
    }
}

/// Kumpulan event hasil pelepasan massal tanpa alokasi heap.
#[derive(Clone, Debug)]
pub struct RoutedEvents {
    notes: [bool; 128],
    sustain: Option<bool>,
    all_notes_off: bool,
    index: usize,
}

impl RoutedEvents {
    fn new() -> Self {
        Self {
            notes: [false; 128],
            sustain: None,
            all_notes_off: false,
            index: 0,
        }
    }

    fn push_notes(&mut self, events: impl Iterator<Item = NoteEvent>) {
        for event in events {
            if let NoteEvent::NoteOff { note } = event {
                self.notes[usize::from(note.value())] = true;
            }
        }
    }
}

impl Iterator for RoutedEvents {
    type Item = RoutedEvent;

    fn next(&mut self) -> Option<Self::Item> {
        while self.index < 128 {
            let index = self.index;
            self.index += 1;
            if !self.notes[index] {
                continue;
            }
            if let Some(note) = NoteId::new(index as u8) {
                return Some(RoutedEvent::NoteOff { note });
            }
        }
        if let Some(active) = self.sustain.take() {
            return Some(RoutedEvent::Sustain(active));
        }
        if self.all_notes_off {
            self.all_notes_off = false;
            return Some(RoutedEvent::AllNotesOff);
        }
        None
    }
}

/// Penggabung state keyboard dan sustain untuk UI dan MIDI aktif.
#[derive(Clone, Debug)]
pub struct InputRouter {
    keyboard: KeyboardState,
    sustain: SustainState,
    curve: VelocityCurve,
    active_device: Option<u16>,
    known_devices: [Option<u16>; MAX_REMEMBERED_DEVICES],
    known_next: usize,
    out_of_range_note_on: u64,
}

impl InputRouter {
    /// Router kosong dengan kurva linear dan tanpa perangkat aktif.
    pub fn new() -> Self {
        Self {
            keyboard: KeyboardState::new(),
            sustain: SustainState::new(),
            curve: VelocityCurve::default(),
            active_device: None,
            known_devices: [None; MAX_REMEMBERED_DEVICES],
            known_next: 0,
            out_of_range_note_on: 0,
        }
    }

    /// Mengganti kurva velocity untuk pemetaan MIDI berikutnya.
    pub fn set_velocity_curve(&mut self, curve: VelocityCurve) {
        self.curve = curve;
    }

    /// Kurva velocity yang sedang dipakai untuk MIDI.
    pub const fn velocity_curve(&self) -> VelocityCurve {
        self.curve
    }

    /// Jumlah NoteOn MIDI di luar Natural 14 yang diabaikan.
    pub const fn out_of_range_note_on(&self) -> u64 {
        self.out_of_range_note_on
    }

    /// Menandai device MIDI aktif; event dari nomor lain diabaikan.
    pub fn set_active_device(&mut self, device: Option<u16>) {
        self.active_device = device;
        if let Some(device) = device {
            self.remember_device(device);
        }
    }

    /// Nomor device MIDI yang event-nya sedang diterima.
    pub const fn active_device(&self) -> Option<u16> {
        self.active_device
    }

    fn remember_device(&mut self, device: u16) {
        if self.known_devices.contains(&Some(device)) {
            return;
        }
        self.known_devices[self.known_next] = Some(device);
        self.known_next = (self.known_next + 1) % MAX_REMEMBERED_DEVICES;
    }

    fn device_active(&self, device: u16) -> bool {
        self.active_device == Some(device)
    }

    /// NoteOn dari UI; velocity sudah dihitung controller UI.
    pub fn ui_note_on(&mut self, note: NoteId, velocity: u8) -> Option<RoutedEvent> {
        self.keyboard
            .press(note, UI_SOURCE, velocity)
            .map(RoutedEvent::from)
    }

    /// NoteOff dari UI.
    pub fn ui_note_off(&mut self, note: NoteId) -> Option<RoutedEvent> {
        self.keyboard
            .release(note, UI_SOURCE)
            .map(RoutedEvent::from)
    }

    /// Status sustain gabungan UI (Spasi).
    pub fn ui_sustain(&mut self, active: bool) -> Option<RoutedEvent> {
        let change = if active {
            self.sustain.press(UI_SUSTAIN_SOURCE)
        } else {
            self.sustain.release(UI_SUSTAIN_SOURCE)
        };
        change.map(RoutedEvent::Sustain)
    }

    /// All-notes-off dari UI: melepas semua nada dan sustain termasuk MIDI.
    pub fn ui_all_notes_off(&mut self) -> RoutedEvents {
        let mut events = RoutedEvents::new();
        events.push_notes(self.keyboard.all_notes_off());
        if let Some(active) = self.sustain.release_all() {
            events.sustain = Some(active);
        }
        events.all_notes_off = true;
        events
    }

    /// NoteOn MIDI untuk device/channel aktif.
    ///
    /// Nada di luar Natural 14 diabaikan dan dihitung di counter. Velocity
    /// dipetakan melalui kurva yang sedang dipakai.
    pub fn midi_note_on(
        &mut self,
        device: u16,
        channel: u8,
        note: NoteId,
        velocity: u8,
    ) -> Option<RoutedEvent> {
        if !self.device_active(device) {
            return None;
        }
        if !natural_14().contains(&note) {
            self.out_of_range_note_on = self.out_of_range_note_on.saturating_add(1);
            return None;
        }
        let source = SourceId::midi(device, channel)?;
        let velocity = self.curve.map_midi(velocity);
        self.keyboard
            .press(note, source, velocity)
            .map(RoutedEvent::from)
    }

    /// NoteOff MIDI; selalu diproses untuk nada apa pun pada device aktif.
    pub fn midi_note_off(&mut self, device: u16, channel: u8, note: NoteId) -> Option<RoutedEvent> {
        if !self.device_active(device) {
            return None;
        }
        let source = SourceId::midi(device, channel)?;
        self.keyboard.release(note, source).map(RoutedEvent::from)
    }

    /// CC64 untuk satu device dan channel.
    pub fn midi_sustain(&mut self, device: u16, channel: u8, active: bool) -> Option<RoutedEvent> {
        if !self.device_active(device) {
            return None;
        }
        let source = SustainSource::midi(device, channel)?;
        let change = if active {
            self.sustain.press(source)
        } else {
            self.sustain.release(source)
        };
        change.map(RoutedEvent::Sustain)
    }

    /// CC123: melepas nada dan sustain channel itu saja.
    pub fn midi_all_notes_off(&mut self, device: u16, channel: u8) -> RoutedEvents {
        let mut events = RoutedEvents::new();
        if !self.device_active(device) {
            return events;
        }
        let Some(source) = SourceId::midi(device, channel) else {
            return events;
        };
        events.push_notes(self.keyboard.release_all_from_source(source));
        if let Some(sustain_source) = SustainSource::midi(device, channel) {
            if let Some(active) = self.sustain.release(sustain_source) {
                events.sustain = Some(active);
            }
        }
        events
    }

    /// Perangkat terputus: lepas semua nada dan sustain device tersebut.
    pub fn disconnect_device(&mut self, device: u16) -> RoutedEvents {
        let mut events = RoutedEvents::new();
        events.push_notes(self.keyboard.release_all_from_device(device));
        if let Some(active) = self.sustain.release_all_from_device(device) {
            events.sustain = Some(active);
        }
        if self.active_device == Some(device) {
            self.active_device = None;
        }
        events
    }

    /// Overflow channel MIDI: lepas seluruh nada dan sustain MIDI, UI tetap.
    pub fn release_all_midi(&mut self) -> RoutedEvents {
        let mut events = RoutedEvents::new();
        let was_sustain = self.sustain.is_active();
        for index in 0..MAX_REMEMBERED_DEVICES {
            let Some(device) = self.known_devices[index] else {
                continue;
            };
            events.push_notes(self.keyboard.release_all_from_device(device));
            self.sustain.release_all_from_device(device);
        }
        if was_sustain && !self.sustain.is_active() {
            events.sustain = Some(false);
        }
        events
    }

    /// Overflow channel UI: lepas nada dan sustain UI, MIDI tetap.
    pub fn release_all_ui(&mut self) -> RoutedEvents {
        let mut events = RoutedEvents::new();
        events.push_notes(self.keyboard.release_all_from_source(UI_SOURCE));
        if let Some(active) = self.sustain.release(UI_SUSTAIN_SOURCE) {
            events.sustain = Some(active);
        }
        events
    }

    /// Mengosongkan state nada dan sustain tanpa mengubah device aktif.
    pub fn clear_state(&mut self) {
        let _ = self.keyboard.all_notes_off();
        let _ = self.sustain.release_all();
    }

    /// `true` bila minimal satu sumber menahan nada ini.
    pub fn is_pressed(&self, note: NoteId) -> bool {
        self.keyboard.is_pressed(note)
    }

    /// `true` bila sustain gabungan sedang aktif.
    pub fn is_sustain_active(&self) -> bool {
        self.sustain.is_active()
    }

    /// `true` bila minimal satu pedal MIDI sedang aktif (tanpa Spasi).
    pub fn midi_sustain_active(&self) -> bool {
        self.sustain.has_midi_source()
    }

    /// State keyboard gabungan (dipakai test dan diagnosa).
    pub const fn keyboard_state(&self) -> &KeyboardState {
        &self.keyboard
    }

    /// State sustain gabungan (dipakai test dan diagnosa).
    pub const fn sustain_state(&self) -> &SustainState {
        &self.sustain
    }

    /// Snapshot bit 128 nada yang sedang ditekan untuk tampilan.
    pub fn pressed_bits(&self) -> [u64; 2] {
        let mut bits = [0u64; 2];
        for raw in 0..128u8 {
            let Some(note) = NoteId::new(raw) else {
                continue;
            };
            if self.keyboard.is_pressed(note) {
                bits[usize::from(raw / 64)] |= 1u64 << (raw % 64);
            }
        }
        bits
    }
}

impl Default for InputRouter {
    fn default() -> Self {
        Self::new()
    }
}
