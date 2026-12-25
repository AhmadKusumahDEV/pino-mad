//! Engine audio: pool voice tetap dan pencampuran ke buffer stereo.
//!
//! `Engine::process` aman untuk audio callback: tanpa alokasi, tanpa lock, dan
//! tanpa I/O. Bank sample dimuat di luar engine (thread loader).

use pino_core::NoteId;

use crate::mixer::{Mixer, VOICE_HEADROOM};
use crate::sample::{SampleBank, VelocityLayer};
use crate::voice::{Voice, VoiceState, MAX_VOICES};

/// Velocity tertinggi untuk layer lembut; di atas ini memakai layer keras.
pub const SOFT_LAYER_MAX_VELOCITY: u8 = 79;

/// Pemilik voice pool dan sample bank.
pub struct Engine {
    bank: SampleBank,
    voices: [Voice; MAX_VOICES],
    mixer: Mixer,
    next_age: u64,
    voice_drops: u32,
    sustain_active: bool,
}

impl Engine {
    /// Membuat engine dengan pool 32 voice kosong.
    pub fn new(bank: SampleBank) -> Self {
        let sample_rate = bank.sample_rate();
        Self {
            bank,
            voices: std::array::from_fn(|_| Voice::new()),
            mixer: Mixer::new(sample_rate),
            next_age: 0,
            voice_drops: 0,
            sustain_active: false,
        }
    }

    /// Sample rate bank, dipakai juga sebagai sample rate output.
    pub fn sample_rate(&self) -> u32 {
        self.bank.sample_rate()
    }

    /// Bank sample yang dipakai engine.
    pub fn bank(&self) -> &SampleBank {
        &self.bank
    }

    /// Mengeset master gain dalam dB (-60..0; -60 = mute).
    pub fn set_master_gain_db(&mut self, db: f32) {
        self.mixer.set_master_gain_db(db);
    }

    /// Master gain target dalam dB.
    pub fn master_gain_db(&self) -> f32 {
        self.mixer.master_gain_db()
    }

    /// Mengeset reverb wet 0..1 (0 = bypass).
    pub fn set_reverb_mix(&mut self, mix: f32) {
        self.mixer.set_reverb_mix(mix);
    }

    /// Reverb wet target 0..1.
    pub fn reverb_mix(&self) -> f32 {
        self.mixer.reverb_mix()
    }

    /// Jumlah voice yang sedang dipakai (playing, releasing, atau stealing).
    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.is_active()).count()
    }

    /// Jumlah note-on yang mengambil alih voice sejak engine dibuat.
    pub fn voice_drops(&self) -> u32 {
        self.voice_drops
    }

    /// `true` bila pedal sustain sedang aktif.
    pub fn sustain_active(&self) -> bool {
        self.sustain_active
    }

    /// Menyalakan atau mematikan sustain.
    ///
    /// Saat aktif, note-off menahan voice Playing sampai sustain dimatikan.
    /// Saat dimatikan, semua voice yang ditahan masuk release normal, sedangkan
    /// nada yang tombolnya masih ditekan tetap berbunyi. Nilai yang sama
    /// berulang kali tidak berefek.
    pub fn set_sustain(&mut self, active: bool) {
        if self.sustain_active == active {
            return;
        }
        self.sustain_active = active;
        if !active {
            let sample_rate = self.bank.sample_rate();
            for voice in &mut self.voices {
                voice.release_sustain(sample_rate);
            }
        }
    }

    /// Melepas semua voice dan mematikan sustain tanpa alokasi.
    pub fn all_notes_off(&mut self) {
        self.sustain_active = false;
        let sample_rate = self.bank.sample_rate();
        for voice in &mut self.voices {
            voice.release_all(sample_rate);
        }
    }

    /// Memulai nada. Velocity 0 diabaikan.
    pub fn note_on(&mut self, note: NoteId, velocity: u8) {
        if velocity == 0 {
            return;
        }
        let layer = if velocity <= SOFT_LAYER_MAX_VELOCITY {
            VelocityLayer::Soft
        } else {
            VelocityLayer::Hard
        };
        let Some(zone) = self.bank.zone(note, layer) else {
            return;
        };
        let gain = f32::from(velocity) / 127.0 * VOICE_HEADROOM;
        let age = self.next_age;
        self.next_age = self.next_age.wrapping_add(1);

        if let Some(index) = self.voices.iter().position(|v| !v.is_active()) {
            self.voices[index].start(note, zone, gain, age, self.bank.sample_rate());
        } else {
            let index = self.pick_victim();
            self.voices[index].steal(note, zone, gain, self.bank.sample_rate(), age);
            self.voice_drops = self.voice_drops.saturating_add(1);
        }

        // Versi lama nada yang sama dan sedang ditahan sustain masuk release
        // normal; voice yang tombolnya masih ditekan (tidak ditahan) tidak
        // disentuh.
        let sample_rate = self.bank.sample_rate();
        for voice in &mut self.voices {
            if voice.note() == Some(note) && voice.is_held_playing() {
                voice.release(sample_rate);
            }
        }
    }

    /// Melepas nada. Voice yang sudah diambil alih diabaikan dengan aman.
    ///
    /// Selama sustain aktif, voice Playing ditahan dan nada yang masih menunggu
    /// fade stealing tetap dimulai dalam keadaan ditahan. Voice Releasing tidak
    /// dihidupkan kembali.
    pub fn note_off(&mut self, note: NoteId) {
        let sample_rate = self.bank.sample_rate();
        for voice in &mut self.voices {
            if voice.note() != Some(note) {
                continue;
            }
            match voice.state() {
                VoiceState::Playing => {
                    if self.sustain_active {
                        voice.hold();
                    } else {
                        voice.release(sample_rate);
                    }
                }
                VoiceState::Stealing => {
                    if self.sustain_active {
                        voice.hold_pending(note);
                    } else {
                        voice.cancel_pending();
                    }
                }
                _ => {}
            }
        }
    }

    /// Mencampur semua voice ke bus dry, lalu master gain dan limiter (in-place).
    pub fn process(&mut self, output: &mut [f32]) {
        output.fill(0.0);
        let bank = &self.bank;
        for voice in &mut self.voices {
            if voice.is_active() {
                voice.render(bank, output);
            }
        }
        self.mixer.process(output);
    }

    /// Mengembalikan semua voice ke pool dan mereset mixer serta diagnostik.
    pub fn reset(&mut self) {
        for voice in &mut self.voices {
            voice.stop();
        }
        self.mixer.reset();
        self.next_age = 0;
        self.voice_drops = 0;
        self.sustain_active = false;
    }

    /// Pilih voice: release paling pelan, lalu playing tertua selain yang terbaru.
    fn pick_victim(&self) -> usize {
        if let Some((index, _)) = self
            .voices
            .iter()
            .enumerate()
            .filter(|(_, v)| matches!(v.state(), VoiceState::Releasing))
            .min_by(|(_, a), (_, b)| a.gain().total_cmp(&b.gain()))
        {
            return index;
        }

        let newest = self.voices.iter().map(Voice::age).max().unwrap_or(0);
        let mut oldest: Option<(usize, u64)> = None;
        for (index, voice) in self.voices.iter().enumerate() {
            if !matches!(voice.state(), VoiceState::Playing) || voice.age() == newest {
                continue;
            }
            let replace = match oldest {
                Some((_, age)) => voice.age() < age,
                None => true,
            };
            if replace {
                oldest = Some((index, voice.age()));
            }
        }
        if let Some((index, _)) = oldest {
            return index;
        }

        // Semua voice sedang stealing: ambil yang paling tua.
        self.voices
            .iter()
            .enumerate()
            .filter(|(_, v)| v.is_active())
            .min_by_key(|(_, v)| v.age())
            .map(|(index, _)| index)
            .unwrap_or(0)
    }
}
