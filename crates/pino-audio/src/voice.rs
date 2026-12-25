//! Voice playback dan lifecycle.
//! Tanpa alokasi saat render; voice hanya membaca data dari SampleBank.

use pino_core::NoteId;

use crate::envelope::{Envelope, EnvelopeConfig};
use crate::sample::{SampleBank, Zone};

pub const MAX_VOICES: usize = 32;
pub const STEAL_FADE_MS: f32 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoiceState {
    Idle,
    Playing,
    Releasing,
    Stealing,
}

#[derive(Clone, Copy)]
struct PendingStart {
    note: NoteId,
    zone: Zone,
    gain: f32,
    held: bool,
}

pub struct Voice {
    state: VoiceState,
    note: Option<NoteId>,
    zone: Option<Zone>,
    pending: Option<PendingStart>,
    position: f64,
    step: f64,
    gain: f32,
    envelope: Envelope,
    steal_len: u32,
    steal_remaining: u32,
    steal_amp: f32,
    age: u64,
    held: bool,
}

impl Voice {
    pub fn new() -> Self {
        Self {
            state: VoiceState::Idle,
            note: None,
            zone: None,
            pending: None,
            position: 0.0,
            step: 1.0,
            gain: 0.0,
            envelope: Envelope::new(EnvelopeConfig::default()),
            steal_len: 0,
            steal_remaining: 0,
            steal_amp: 0.0,
            age: 0,
            held: false,
        }
    }

    pub fn state(&self) -> VoiceState {
        self.state
    }

    pub fn note(&self) -> Option<NoteId> {
        self.note
    }

    pub fn gain(&self) -> f32 {
        match self.state {
            VoiceState::Idle => 0.0,
            VoiceState::Stealing => {
                self.steal_amp * (self.steal_remaining as f32 / self.steal_len.max(1) as f32)
            }
            _ => self.gain * self.envelope.level(),
        }
    }

    pub fn age(&self) -> u64 {
        self.age
    }

    pub fn is_active(&self) -> bool {
        !matches!(self.state, VoiceState::Idle)
    }

    pub(crate) fn start(
        &mut self,
        note: NoteId,
        zone: Zone,
        gain: f32,
        age: u64,
        sample_rate: u32,
    ) {
        self.state = VoiceState::Playing;
        self.note = Some(note);
        self.zone = Some(zone);
        self.pending = None;
        self.position = 0.0;
        self.step = step_for(zone.semitones);
        self.gain = gain;
        self.envelope.note_on(sample_rate);
        self.steal_len = 0;
        self.steal_remaining = 0;
        self.steal_amp = 0.0;
        self.age = age;
        self.held = false;
    }

    pub(crate) fn release(&mut self, sample_rate: u32) {
        if !matches!(self.state, VoiceState::Playing) {
            return;
        }
        self.held = false;
        self.state = VoiceState::Releasing;
        self.envelope.note_off(sample_rate);
        if !self.envelope.is_active() {
            self.stop();
        }
    }

    /// Menahan voice Playing setelah note-off selama sustain aktif.
    pub(crate) fn hold(&mut self) {
        if matches!(self.state, VoiceState::Playing) {
            self.held = true;
        }
    }

    /// Menahan nada baru yang masih menunggu fade stealing.
    pub(crate) fn hold_pending(&mut self, note: NoteId) {
        if matches!(self.state, VoiceState::Stealing) {
            if let Some(pending) = self.pending.as_mut() {
                if pending.note == note {
                    pending.held = true;
                }
            }
        }
    }

    /// Melepas voice yang ditahan sustain dengan envelope release normal.
    /// Nada yang tombolnya masih ditekan tidak disentuh.
    pub(crate) fn release_sustain(&mut self, sample_rate: u32) {
        match self.state {
            VoiceState::Playing if self.held => self.release(sample_rate),
            VoiceState::Stealing if self.pending.as_ref().is_some_and(|pending| pending.held) => {
                self.pending = None;
            }
            _ => {}
        }
    }

    /// Melepas semua voice untuk all-notes-off: Playing masuk release, pending
    /// stealing dibatalkan.
    pub(crate) fn release_all(&mut self, sample_rate: u32) {
        match self.state {
            VoiceState::Playing => self.release(sample_rate),
            VoiceState::Stealing => self.pending = None,
            _ => {}
        }
    }

    pub(crate) fn is_held_playing(&self) -> bool {
        matches!(self.state, VoiceState::Playing) && self.held
    }

    pub(crate) fn steal(
        &mut self,
        note: NoteId,
        zone: Zone,
        gain: f32,
        sample_rate: u32,
        age: u64,
    ) {
        if !self.is_active() {
            self.start(note, zone, gain, age, sample_rate);
            return;
        }
        let current = match self.state {
            VoiceState::Stealing => {
                self.steal_amp * (self.steal_remaining as f32 / self.steal_len.max(1) as f32)
            }
            _ => self.gain * self.envelope.level(),
        };
        self.pending = Some(PendingStart {
            note,
            zone,
            gain,
            held: false,
        });
        self.note = Some(note);
        self.age = age;
        self.state = VoiceState::Stealing;
        self.steal_len = duration_samples(sample_rate, STEAL_FADE_MS);
        self.steal_remaining = self.steal_len;
        self.steal_amp = current;
        self.held = false;
    }

    pub(crate) fn cancel_pending(&mut self) {
        if matches!(self.state, VoiceState::Stealing) {
            self.pending = None;
        }
    }

    pub(crate) fn stop(&mut self) {
        *self = Self::new();
    }

    pub(crate) fn render(&mut self, bank: &SampleBank, output: &mut [f32]) {
        let sample_rate = bank.sample_rate();
        let (frames, _) = output.as_chunks_mut::<2>();
        for frame in frames {
            if matches!(self.state, VoiceState::Stealing) && self.steal_remaining == 0 {
                self.begin_pending(sample_rate);
            }
            if !self.is_active() {
                return;
            }

            let Some(zone) = self.zone else {
                self.stop();
                return;
            };
            let Some(sample) = bank.sample(zone.sample) else {
                self.stop();
                return;
            };

            let index = self.position as usize;
            if index + 1 >= sample.frames() {
                self.stop();
                return;
            }

            let data = sample.data();
            let frac = (self.position - index as f64) as f32;
            let left = data[2 * index] + (data[2 * index + 2] - data[2 * index]) * frac;
            let right = data[2 * index + 1] + (data[2 * index + 3] - data[2 * index + 1]) * frac;
            let amplitude = match self.state {
                VoiceState::Stealing => {
                    self.steal_amp * (self.steal_remaining as f32 / self.steal_len.max(1) as f32)
                }
                _ => {
                    let level = self.envelope.next_sample();
                    self.gain * level
                }
            };
            frame[0] += left * amplitude;
            frame[1] += right * amplitude;

            self.position += self.step;
            match self.state {
                VoiceState::Stealing => {
                    if self.steal_remaining > 0 {
                        self.steal_remaining -= 1;
                    }
                }
                VoiceState::Releasing if !self.envelope.is_active() => {
                    self.stop();
                    return;
                }
                _ => {}
            }
        }
    }

    fn begin_pending(&mut self, sample_rate: u32) {
        match self.pending.take() {
            Some(start) => {
                self.start(start.note, start.zone, start.gain, self.age, sample_rate);
                self.held = start.held;
            }
            None => self.stop(),
        }
    }
}

impl Default for Voice {
    fn default() -> Self {
        Self::new()
    }
}

fn step_for(semitones: i8) -> f64 {
    2f64.powf(f64::from(semitones) / 12.0)
}

fn duration_samples(sample_rate: u32, milliseconds: f32) -> u32 {
    let samples = f64::from(sample_rate) * f64::from(milliseconds) / 1000.0;
    samples.round().max(1.0) as u32
}
