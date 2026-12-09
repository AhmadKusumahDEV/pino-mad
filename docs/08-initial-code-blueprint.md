# Blueprint Kode Awal — Pino

Dokumen ini adalah contoh struktur dan kontrak awal. Ini bukan implementasi final. Tujuannya memberi developer dan agent titik mulai yang konsisten dengan arsitektur.

## 1. Cargo workspace

~~~toml
[workspace]
resolver = "2"
members = [
    "crates/pino-core",
    "crates/pino-audio",
    "crates/pino-audio-io",
    "crates/pino-input",
    "crates/pino-storage",
    "crates/pino-ui",
    "crates/pino-app",
]

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "proprietary"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
tracing = "0.1"
~~~

Kalau tim hanya satu orang, mulai dengan satu crate dan modul. Workspace di atas adalah target saat batas antarmodul mulai terasa.

## 2. pino-core

~~~rust
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NoteId(u8);

impl NoteId {
    pub const MIN: u8 = 0;
    pub const MAX: u8 = 127;

    pub fn new(value: u8) -> Option<Self> {
        (Self::MIN..=Self::MAX).contains(&value).then_some(Self(value))
    }

    pub fn value(self) -> u8 { self.0 }
    pub fn is_black(self) -> bool {
        matches!(self.0 % 12, 1 | 3 | 6 | 8 | 10)
    }
    pub fn octave(self) -> i8 { (self.0 as i8 / 12) - 1 }
}

pub fn note_name(id: NoteId) -> String {
    const NAMES: [&str; 12] = ["C","C#","D","D#","E","F","F#","G","G#","A","A#","B"];
    format!("{}{}", NAMES[(id.0 % 12) as usize], id.octave())
}

pub struct NoteSet {
    pub id: String,
    pub name: String,
    pub notes: BTreeSet<NoteId>,
    pub built_in: bool,
}

pub fn natural_14() -> NoteSet {
    let notes = [60,62,64,65,67,69,71,72,74,76,77,79,81,83]
        .into_iter()
        .map(|n| NoteId::new(n).expect("valid MIDI"))
        .collect();
    NoteSet { id: "natural-14".into(), name: "Natural 14".into(), notes, built_in: true }
}
~~~

Aturan penting:

- Jangan menyimpan nama nada sebagai string di data persisten.
- Jangan memakai tipe u8 mentah di API publik jika bisa memakai NoteId.
- natural_14 harus diuji terhadap daftar eksplisit.

## 3. pino-audio

~~~rust
pub struct Voice {
    note: u8,
    sample: usize,
    position: f64,
    gain: f32,
    envelope: Envelope,
    state: VoiceState,
}

pub enum VoiceState { Attack, Sustain, Release, Free }

pub struct Engine {
    voices: [Voice; 32],
    sample_bank: SampleBank,
    master: SmoothedGain,
    reverb: Reverb,
}

impl Engine {
    pub fn handle(&mut self, cmd: AudioCommand) {
        match cmd {
            AudioCommand::NoteOn { note, velocity, .. } => self.note_on(note, velocity),
            AudioCommand::NoteOff { note, .. } => self.note_off(note),
            AudioCommand::AllNotesOff { fast } => self.all_notes_off(fast),
            AudioCommand::SetMasterGain(g) => self.master.set_target(g),
            _ => {}
        }
    }

    pub fn process(&mut self, out: &mut [f32], channels: usize) {
        out.fill(0.0);
        for voice in &mut self.voices {
            voice.render(out, channels, &self.sample_bank);
        }
        self.reverb.process(out, channels);
        self.master.apply(out);
    }
}
~~~

Catatan:

- Engine tidak boleh bergantung pada egui atau cpal.
- process harus dapat diuji dengan buffer biasa.
- Jangan mengalokasikan di handle atau process.

## 4. pino-audio-io

~~~rust
pub trait AudioBackend {
    fn devices(&self) -> Result<Vec<DeviceInfo>, AudioError>;
    fn start(&mut self, config: AudioConfig, engine: Engine) -> Result<(), AudioError>;
    fn stop(&mut self);
}

pub struct AudioConfig {
    pub device: Option<String>,
    pub sample_rate: u32,
    pub buffer_frames: u32,
}
~~~

Implementasi cpal berada di crate ini. UI hanya melihat AudioBackend dan DeviceInfo.

## 5. pino-input

~~~rust
pub enum InputEvent {
    NoteOn { note: NoteId, velocity: u8, source: SourceId },
    NoteOff { note: NoteId, source: SourceId },
    Sustain { down: bool, source: SourceId },
    AllNotesOff,
}

pub struct KeyboardMap {
    scan_to_note: [Option<NoteId>; 256],
    pressed: [Option<NoteId>; 256],
}
~~~

SourceId harus dapat membedakan mouse, setiap tombol keyboard, dan setiap perangkat MIDI.

## 6. pino-storage

~~~rust
pub fn load_settings() -> Settings;
pub fn save_settings(settings: &Settings) -> Result<(), StorageError>;

pub fn load_note_sets() -> Result<Vec<NoteSet>, StorageError>;
pub fn save_note_sets(sets: &[NoteSet]) -> Result<(), StorageError>;
~~~

Aturan:

- Lokasi path ditentukan di satu modul.
- File rusak dipindahkan, bukan dihapus.
- Tulis ke .tmp, lalu rename.
- Jangan memakai std::fs::write langsung ke file final.

## 7. pino-ui

~~~rust
pub struct UiState {
    pub active_note_set: NoteSet,
    pub pressed_notes: BTreeSet<NoteId>,
    pub settings_open: bool,
    pub onboarding_visible: bool,
    pub audio_status: AudioStatus,
}

pub fn draw_keyboard(ui: &mut egui::Ui, state: &mut UiState) -> Vec<InputEvent>;
~~~

Fungsi draw_keyboard mengembalikan event; ia tidak memanggil engine secara langsung.

## 8. pino-app

~~~rust
fn main() {
    let settings = storage::load_settings();
    let engine = audio::Engine::new(sample_bank, settings.audio.clone());
    let (tx, rx) = rtrb::RingBuffer::new(512);
    let audio_host = audio_io::start(engine, rx, settings.audio)?;
    ui::run(settings, tx, audio_host);
}
~~~

Ini adalah skeleton. Penanganan error, logging, dan shutdown harus ditambahkan sejak awal.

## 9. Urutan implementasi yang disarankan

1. pino-core: NoteId dan Natural 14.
2. pino-audio: sample loader, voice, envelope, offline test.
3. pino-audio-io: cpal.
4. pino-ui: keyboard dan input.
5. pino-storage: settings.
6. pino-input: MIDI.
7. pino-app: integrasi.

## 10. Aturan review

- Apakah ada alokasi di audio callback?
- Apakah ada lock di audio thread?
- Apakah note-off selalu mengirim event?
- Apakah semua gain berubah dengan ramp?
- Apakah error device dapat dipulihkan?
- Apakah test berjalan tanpa perangkat audio?
- Apakah UI tetap hidup saat audio gagal?
