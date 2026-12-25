//! Inti worker audio murni: routing gabungan UI/MIDI, urutan volume/sustain,
//! gate audio siap, dan penundaan nada MIDI selama ramp volume.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use pino_audio_io::AudioCommand;
use pino_core::settings::{DEFAULT_MASTER_DB, DEFAULT_REVERB, MIN_MASTER_DB};
use pino_core::NoteId;
use pino_input::{InputRouter, MidiEvent, RoutedEvent, RoutedEvents, VelocityCurve};
use pino_ui::{AudioMessage, PressedNotes};

/// Lama tahan nada MIDI untuk volume/reverb non-default selain mute.
pub(crate) const VOLUME_RAMP_SETTLE: Duration = Duration::from_millis(100);
/// Lama tahan nada MIDI saat target mute (-60 dB) sampai smoothing tepat 0.
pub(crate) const MUTE_RAMP_SETTLE: Duration = Duration::from_millis(250);

/// Lama ramp yang harus dilewati sebelum nada MIDI boleh berbunyi.
///
/// Engine mulai dari master -6 dB dan reverb 0,18. Bila target pengguna sama
/// persis, tidak ada ramp. Untuk target lain, 100 ms (5τ) membuat sisa perubahan
/// tidak terdengar. Pada target mute (-60 dB), smoothing baru snap ke 0 setelah
/// sekitar 217 ms (τ 20 ms dari 0,501 ke ambang 1e-5), jadi dipakai 250 ms agar
/// keluaran benar-benar 0 sejak sampel pertama.
pub(crate) fn volume_ramp_duration(master_db: f32, reverb_mix: f32) -> Duration {
    if master_db.to_bits() == DEFAULT_MASTER_DB.to_bits()
        && reverb_mix.to_bits() == DEFAULT_REVERB.to_bits()
    {
        Duration::ZERO
    } else if master_db <= MIN_MASTER_DB {
        MUTE_RAMP_SETTLE
    } else {
        VOLUME_RAMP_SETTLE
    }
}

/// Event kecil Copy dari UI atau callback MIDI menuju worker audio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum WorkerEvent {
    Ui(AudioMessage),
    Midi { device: u16, event: MidiEvent },
    MidiDisconnected { device: u16 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EventOrigin {
    Ui,
    Midi,
    MidiControl,
}

/// Snapshot bit 128 nada dengan seqlock atomik tanpa lock.
#[derive(Default)]
pub(crate) struct PressedSnapshot {
    version: AtomicU64,
    low: AtomicU64,
    high: AtomicU64,
}

impl PressedSnapshot {
    pub(crate) fn store(&self, bits: [u64; 2]) {
        let version = self.version.load(Ordering::Relaxed);
        self.version
            .store(version.wrapping_add(1), Ordering::Release);
        self.low.store(bits[0], Ordering::Relaxed);
        self.high.store(bits[1], Ordering::Relaxed);
        self.version
            .store(version.wrapping_add(2), Ordering::Release);
    }

    pub(crate) fn load(&self) -> PressedNotes {
        loop {
            let before = self.version.load(Ordering::Acquire);
            if before & 1 != 0 {
                std::hint::spin_loop();
                continue;
            }
            let low = self.low.load(Ordering::Relaxed);
            let high = self.high.load(Ordering::Relaxed);
            let after = self.version.load(Ordering::Acquire);
            if before == after && after & 1 == 0 {
                return PressedNotes::from_bits([low, high]);
            }
        }
    }
}

/// Gerbang audio siap: nada sebelum siap tidak dibunyikan terlambat dan
/// pelepasannya tidak dikirim; nada MIDI ditahan selama ramp volume, dan nada
/// UI ikut ditahan hanya saat target volume mute.
struct EngineGate {
    ready: bool,
    midi_ready: bool,
    ui_ready: bool,
    sounding: [u64; 2],
}

impl EngineGate {
    const fn new() -> Self {
        Self {
            ready: false,
            midi_ready: false,
            ui_ready: false,
            sounding: [0; 2],
        }
    }

    fn set_ready(&mut self, ready: bool) {
        self.ready = ready;
        self.midi_ready = false;
        self.ui_ready = false;
        self.sounding = [0; 2];
    }

    fn start_ramp(&mut self, hold_ui: bool) {
        self.midi_ready = false;
        self.ui_ready = !hold_ui;
    }

    fn finish_ramp(&mut self) {
        if self.ready {
            self.midi_ready = true;
            self.ui_ready = true;
        }
    }

    fn note_on(&mut self, note: NoteId, velocity: u8, origin: EventOrigin) -> Option<AudioCommand> {
        if !self.ready {
            return None;
        }
        if origin == EventOrigin::Midi && !self.midi_ready {
            return None;
        }
        if origin == EventOrigin::Ui && !self.ui_ready {
            return None;
        }
        let raw = usize::from(note.value());
        self.sounding[raw / 64] |= 1u64 << (raw % 64);
        Some(AudioCommand::NoteOn {
            note: note.value(),
            velocity,
        })
    }

    fn note_off(&mut self, note: NoteId) -> Option<AudioCommand> {
        if !self.ready {
            return None;
        }
        let raw = usize::from(note.value());
        let mask = 1u64 << (raw % 64);
        if self.sounding[raw / 64] & mask == 0 {
            return None;
        }
        self.sounding[raw / 64] &= !mask;
        Some(AudioCommand::NoteOff { note: note.value() })
    }

    fn sustain(&self, active: bool) -> Option<AudioCommand> {
        self.ready.then_some(AudioCommand::Sustain(active))
    }

    fn all_notes_off(&mut self) -> Option<AudioCommand> {
        if !self.ready {
            return None;
        }
        self.sounding = [0; 2];
        Some(AudioCommand::AllNotesOff)
    }
}

/// Inti worker murni: routing gabungan, gerbang audio, dan memory volume.
pub(crate) struct WorkerCore {
    router: InputRouter,
    gate: EngineGate,
    midi_note_events: u64,
    master_db: f32,
    reverb_mix: f32,
    midi_ramp_until: Option<Instant>,
}

impl WorkerCore {
    pub(crate) fn new(master_db: f32, reverb_mix: f32) -> Self {
        Self {
            router: InputRouter::new(),
            gate: EngineGate::new(),
            midi_note_events: 0,
            master_db,
            reverb_mix,
            midi_ramp_until: None,
        }
    }

    pub(crate) fn set_audio_ready(
        &mut self,
        ready: bool,
        now: Instant,
        emit: &mut impl FnMut(AudioCommand),
    ) {
        if self.gate.ready == ready {
            return;
        }
        self.gate.set_ready(ready);
        if ready {
            emit(AudioCommand::SetMasterGainDb(self.master_db));
            emit(AudioCommand::SetReverbMix(self.reverb_mix));
            emit(AudioCommand::Sustain(self.router.is_sustain_active()));
            let ramp = volume_ramp_duration(self.master_db, self.reverb_mix);
            if ramp.is_zero() {
                self.midi_ramp_until = None;
                self.gate.finish_ramp();
            } else {
                self.gate.start_ramp(self.master_db <= MIN_MASTER_DB);
                self.midi_ramp_until = Some(now + ramp);
            }
        } else {
            self.midi_ramp_until = None;
        }
    }

    pub(crate) fn poll_volume_ramp(&mut self, now: Instant) {
        if let Some(until) = self.midi_ramp_until {
            if now >= until {
                self.midi_ramp_until = None;
                self.gate.finish_ramp();
            }
        }
    }

    pub(crate) fn reset_state(&mut self) {
        self.router.clear_state();
        self.gate.set_ready(false);
        self.midi_ramp_until = None;
    }

    pub(crate) fn set_active_device(&mut self, device: Option<u16>) {
        self.router.set_active_device(device);
    }

    pub(crate) fn set_velocity_curve(&mut self, curve: VelocityCurve) {
        self.router.set_velocity_curve(curve);
    }

    pub(crate) fn set_master_gain_db(&mut self, db: f32, emit: &mut impl FnMut(AudioCommand)) {
        if self.master_db.to_bits() == db.to_bits() {
            return;
        }
        self.master_db = db;
        if self.gate.ready {
            emit(AudioCommand::SetMasterGainDb(db));
        }
    }

    pub(crate) fn set_reverb_mix(&mut self, mix: f32, emit: &mut impl FnMut(AudioCommand)) {
        if self.reverb_mix.to_bits() == mix.to_bits() {
            return;
        }
        self.reverb_mix = mix;
        if self.gate.ready {
            emit(AudioCommand::SetReverbMix(mix));
        }
    }

    pub(crate) fn handle_event(&mut self, event: WorkerEvent, emit: &mut impl FnMut(AudioCommand)) {
        match event {
            WorkerEvent::Ui(message) => self.handle_ui(message, emit),
            WorkerEvent::Midi { device, event } => self.handle_midi(device, event, emit),
            WorkerEvent::MidiDisconnected { device } => {
                let events = self.router.disconnect_device(device);
                self.emit_routed(events, EventOrigin::MidiControl, emit);
            }
        }
    }

    pub(crate) fn handle_midi_overflow(&mut self, emit: &mut impl FnMut(AudioCommand)) {
        let events = self.router.release_all_midi();
        self.emit_routed(events, EventOrigin::MidiControl, emit);
    }

    pub(crate) fn handle_ui_overflow(&mut self, emit: &mut impl FnMut(AudioCommand)) {
        let events = self.router.release_all_ui();
        self.emit_routed(events, EventOrigin::Ui, emit);
    }

    fn handle_ui(&mut self, message: AudioMessage, emit: &mut impl FnMut(AudioCommand)) {
        match message {
            AudioMessage::NoteOn { note, velocity } => {
                let event = self.router.ui_note_on(note, velocity);
                self.emit_one(event, EventOrigin::Ui, emit);
            }
            AudioMessage::NoteOff { note } => {
                let event = self.router.ui_note_off(note);
                self.emit_one(event, EventOrigin::Ui, emit);
            }
            AudioMessage::Sustain(active) => {
                let event = self.router.ui_sustain(active);
                self.emit_one(event, EventOrigin::Ui, emit);
            }
            AudioMessage::AllNotesOff => {
                let events = self.router.ui_all_notes_off();
                self.emit_routed(events, EventOrigin::Ui, emit);
            }
            AudioMessage::SetMasterGainDb(db) => self.set_master_gain_db(db, emit),
            AudioMessage::SetReverbMix(mix) => self.set_reverb_mix(mix, emit),
        }
    }

    fn handle_midi(&mut self, device: u16, event: MidiEvent, emit: &mut impl FnMut(AudioCommand)) {
        match event {
            MidiEvent::NoteOn {
                channel,
                note,
                velocity,
            } => {
                let routed = self.router.midi_note_on(device, channel, note, velocity);
                self.emit_one(routed, EventOrigin::Midi, emit);
            }
            MidiEvent::NoteOff { channel, note } => {
                let routed = self.router.midi_note_off(device, channel, note);
                self.emit_one(routed, EventOrigin::Midi, emit);
            }
            MidiEvent::Sustain { channel, active } => {
                let routed = self.router.midi_sustain(device, channel, active);
                self.emit_one(routed, EventOrigin::Midi, emit);
            }
            MidiEvent::AllNotesOff { channel } => {
                let events = self.router.midi_all_notes_off(device, channel);
                self.emit_routed(events, EventOrigin::Midi, emit);
            }
        }
    }

    fn emit_one(
        &mut self,
        event: Option<RoutedEvent>,
        origin: EventOrigin,
        emit: &mut impl FnMut(AudioCommand),
    ) {
        let Some(event) = event else {
            return;
        };
        match event {
            RoutedEvent::NoteOn { note, velocity } => {
                if let Some(command) = self.gate.note_on(note, velocity, origin) {
                    if origin == EventOrigin::Midi {
                        self.midi_note_events = self.midi_note_events.saturating_add(1);
                    }
                    emit(command);
                }
            }
            RoutedEvent::NoteOff { note } => {
                if let Some(command) = self.gate.note_off(note) {
                    emit(command);
                }
            }
            RoutedEvent::Sustain(active) => {
                if let Some(command) = self.gate.sustain(active) {
                    emit(command);
                }
            }
            RoutedEvent::AllNotesOff => {
                if let Some(command) = self.gate.all_notes_off() {
                    emit(command);
                }
            }
        }
    }

    fn emit_routed(
        &mut self,
        events: RoutedEvents,
        origin: EventOrigin,
        emit: &mut impl FnMut(AudioCommand),
    ) {
        for event in events {
            self.emit_one(Some(event), origin, emit);
        }
    }

    pub(crate) fn pressed_bits(&self) -> [u64; 2] {
        self.router.pressed_bits()
    }

    pub(crate) fn sustain_active(&self) -> bool {
        self.router.is_sustain_active()
    }

    pub(crate) fn midi_sustain_active(&self) -> bool {
        self.router.midi_sustain_active()
    }

    pub(crate) fn midi_note_events(&self) -> u64 {
        self.midi_note_events
    }

    #[cfg(test)]
    pub(crate) fn out_of_range_note_on(&self) -> u64 {
        self.router.out_of_range_note_on()
    }

    #[cfg(test)]
    pub(crate) fn master_gain_db(&self) -> f32 {
        self.master_db
    }

    #[cfg(test)]
    pub(crate) fn reverb_mix(&self) -> f32 {
        self.reverb_mix
    }
}

#[cfg(test)]
#[path = "worker_tests.rs"]
mod tests;
