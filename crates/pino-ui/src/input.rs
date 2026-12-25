//! Input pointer dan keyboard komputer untuk keyboard Natural 14.
//!
//! Bagian murni menerima event sederhana (pointer down/move/up/cancel, key
//! down/up, Escape dengan waktu, dan focus lost) lalu menghasilkan pesan audio
//! lewat [`KeyboardState`] milik `pino-input`. Penerjemah egui terpisah
//! mengubah event egui menjadi event sederhana tanpa membutuhkan window.

use eframe::egui::{
    Event, Key, Modifiers, PointerButton as EguiPointerButton, Pos2, TouchId, TouchPhase,
};
use pino_core::NoteId;
use pino_input::{
    KeyboardState, NoteEvent, PhysicalKey, SourceId, SustainSource, SustainState, VelocityConfig,
};

use crate::keyboard::KeyboardLayout;

/// Jumlah pointer aktif maksimum (FR-KEY-002: hingga 10 nada bersamaan).
pub const MAX_POINTERS: usize = 10;

/// Rentang waktu dua kali Escape untuk panic/all-notes-off (FR-KEY-004).
pub const ESCAPE_WINDOW_SECONDS: f64 = 1.0;

/// Id pointer tetap untuk mouse; touch memakai id 1 + touch id.
pub const MOUSE_POINTER_ID: u32 = 0;

/// Tombol pointer yang dikenal lapisan input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerButton {
    Primary,
    Secondary,
    Middle,
    Other,
}

/// Modifier yang membatalkan note-on keyboard komputer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyModifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub win: bool,
}

impl KeyModifiers {
    /// `true` bila kombinasi tombol tidak boleh memicu nada.
    pub const fn blocks_note(self) -> bool {
        self.ctrl || self.alt || self.win
    }
}

/// Event input sederhana yang bebas dari state egui.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InputEvent {
    PointerDown {
        id: u32,
        button: PointerButton,
        pos: Pos2,
    },
    PointerMove {
        id: u32,
        pos: Pos2,
    },
    PointerUp {
        id: u32,
        button: PointerButton,
        pos: Pos2,
    },
    PointerCancel {
        id: u32,
    },
    KeyDown {
        key: PhysicalKey,
        repeat: bool,
        modifiers: KeyModifiers,
    },
    KeyUp {
        key: PhysicalKey,
    },
    SustainDown {
        repeat: bool,
        modifiers: KeyModifiers,
    },
    SustainUp,
    Escape {
        time: f64,
    },
    FocusLost,
}

/// Pesan audio kecil yang dihasilkan input atau panel pengaturan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AudioMessage {
    NoteOn { note: NoteId, velocity: u8 },
    NoteOff { note: NoteId },
    Sustain(bool),
    AllNotesOff,
    SetMasterGainDb(f32),
    SetReverbMix(f32),
}

impl From<NoteEvent> for AudioMessage {
    fn from(event: NoteEvent) -> Self {
        match event {
            NoteEvent::NoteOn { note, velocity } => Self::NoteOn { note, velocity },
            NoteEvent::NoteOff { note } => Self::NoteOff { note },
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct PointerBinding {
    id: u32,
    note: NoteId,
}

/// Controller input murni untuk pointer dan keyboard komputer.
#[derive(Clone, Debug)]
pub struct InputController {
    state: KeyboardState,
    sustain: SustainState,
    velocity: VelocityConfig,
    pointers: [Option<PointerBinding>; MAX_POINTERS],
    last_escape: Option<f64>,
    closed: bool,
}

impl InputController {
    /// Controller baru tanpa nada aktif.
    pub fn new() -> Self {
        Self {
            state: KeyboardState::new(),
            sustain: SustainState::new(),
            velocity: VelocityConfig::default(),
            pointers: [None; MAX_POINTERS],
            last_escape: None,
            closed: false,
        }
    }

    /// `true` bila nada sedang ditekan oleh sumber mana pun.
    pub fn is_pressed(&self, note: NoteId) -> bool {
        self.state.is_pressed(note)
    }

    /// `true` bila sustain sedang aktif dari sumber mana pun.
    pub fn is_sustain_active(&self) -> bool {
        self.sustain.is_active()
    }

    /// State keyboard internal (dipakai test dan tampilan).
    pub const fn keyboard_state(&self) -> &KeyboardState {
        &self.state
    }

    /// Jumlah pointer yang sedang memegang nada.
    pub fn active_pointer_count(&self) -> usize {
        self.pointers.iter().flatten().count()
    }

    /// Konfigurasi velocity untuk pointer dan keyboard komputer.
    pub const fn velocity_config(&self) -> VelocityConfig {
        self.velocity
    }

    /// Mengganti kurva velocity tanpa mengubah state nada aktif.
    pub fn set_velocity_curve(&mut self, curve: pino_input::VelocityCurve) {
        self.velocity.set_curve(curve);
    }

    /// Mengganti kekuatan tekan untuk mouse dan keyboard komputer.
    pub fn set_computer_velocity(&mut self, velocity: f32) {
        self.velocity.set_velocity(velocity);
    }

    /// Memproses satu event input dan mengembalikan pesan audio yang dihasilkan.
    ///
    /// `keyboard_enabled` hanya membatasi KeyDown keyboard komputer (mis. saat
    /// widget lain memegang fokus); pointer dan key-up tetap diproses agar
    /// nada tidak tersangkut.
    pub fn handle(
        &mut self,
        event: InputEvent,
        layout: &KeyboardLayout,
        keyboard_enabled: bool,
    ) -> Vec<AudioMessage> {
        if self.closed {
            return Vec::new();
        }
        match event {
            InputEvent::PointerDown { id, button, pos } => {
                if button != PointerButton::Primary {
                    return Vec::new();
                }
                if self
                    .pointers
                    .iter()
                    .flatten()
                    .any(|binding| binding.id == id)
                {
                    return Vec::new();
                }
                let Some(note) = layout.hit_test(pos) else {
                    return Vec::new();
                };
                let Some(slot) = self.pointers.iter_mut().find(|slot| slot.is_none()) else {
                    return Vec::new();
                };
                *slot = Some(PointerBinding { id, note });
                self.press(note, SourceId::pointer(id))
            }
            InputEvent::PointerMove { .. } => Vec::new(),
            InputEvent::PointerUp { id, button, .. } => {
                if button != PointerButton::Primary {
                    return Vec::new();
                }
                self.release_pointer(id)
            }
            InputEvent::PointerCancel { id } => self.release_pointer(id),
            InputEvent::KeyDown {
                key,
                repeat,
                modifiers,
            } => {
                if !keyboard_enabled || repeat || modifiers.blocks_note() {
                    return Vec::new();
                }
                self.press(key.note(), key.source())
            }
            InputEvent::KeyUp { key } => match self.state.release(key.note(), key.source()) {
                Some(event) => vec![event.into()],
                None => Vec::new(),
            },
            InputEvent::SustainDown { repeat, modifiers } => {
                if !keyboard_enabled || repeat || modifiers.blocks_note() {
                    return Vec::new();
                }
                match self.sustain.press(SustainSource::Space) {
                    Some(active) => vec![AudioMessage::Sustain(active)],
                    None => Vec::new(),
                }
            }
            InputEvent::SustainUp => match self.sustain.release(SustainSource::Space) {
                Some(active) => vec![AudioMessage::Sustain(active)],
                None => Vec::new(),
            },
            InputEvent::Escape { time } => {
                let is_double = matches!(
                    self.last_escape,
                    Some(previous)
                        if time >= previous && time - previous <= ESCAPE_WINDOW_SECONDS
                );
                if is_double {
                    self.last_escape = None;
                    self.release_all()
                } else {
                    self.last_escape = Some(time);
                    Vec::new()
                }
            }
            InputEvent::FocusLost => {
                self.last_escape = None;
                self.release_all()
            }
        }
    }

    /// Menghentikan penerimaan input baru dan melepas seluruh nada.
    pub fn stop(&mut self) -> Vec<AudioMessage> {
        if self.closed {
            return Vec::new();
        }
        self.closed = true;
        self.last_escape = None;
        self.release_all()
    }

    fn press(&mut self, note: NoteId, source: SourceId) -> Vec<AudioMessage> {
        let velocity = self.velocity.midi_velocity();
        match self.state.press(note, source, velocity) {
            Some(event) => vec![event.into()],
            None => Vec::new(),
        }
    }

    fn release_pointer(&mut self, id: u32) -> Vec<AudioMessage> {
        let binding = {
            let Some(slot) = self
                .pointers
                .iter_mut()
                .find(|slot| slot.is_some_and(|binding| binding.id == id))
            else {
                return Vec::new();
            };
            let Some(binding) = slot.take() else {
                return Vec::new();
            };
            binding
        };
        match self
            .state
            .release(binding.note, SourceId::pointer(binding.id))
        {
            Some(event) => vec![event.into()],
            None => Vec::new(),
        }
    }

    fn release_all(&mut self) -> Vec<AudioMessage> {
        self.pointers = [None; MAX_POINTERS];
        let mut messages: Vec<AudioMessage> =
            self.state.all_notes_off().map(AudioMessage::from).collect();
        if let Some(active) = self.sustain.release_all() {
            messages.push(AudioMessage::Sustain(active));
        }
        messages.push(AudioMessage::AllNotesOff);
        messages
    }
}

impl Default for InputController {
    fn default() -> Self {
        Self::new()
    }
}

/// Menerjemahkan event egui satu frame menjadi event input sederhana.
///
/// Touch dan pointer emulasi egui datang dalam frame yang sama; bila frame
/// memuat event touch, event pointer mouse pada frame itu dilewati agar satu
/// sentuhan tidak menghasilkan note-on/note-off ganda.
pub fn translate_egui_events(events: &[Event], time: f64) -> Vec<InputEvent> {
    let has_touch = events
        .iter()
        .any(|event| matches!(event, Event::Touch { .. }));
    let mut translated = Vec::new();

    for event in events {
        match event {
            Event::Touch { id, phase, pos, .. } => {
                let Some(pointer_id) = touch_pointer_id(*id) else {
                    continue;
                };
                match phase {
                    TouchPhase::Start => translated.push(InputEvent::PointerDown {
                        id: pointer_id,
                        button: PointerButton::Primary,
                        pos: *pos,
                    }),
                    TouchPhase::Move => translated.push(InputEvent::PointerMove {
                        id: pointer_id,
                        pos: *pos,
                    }),
                    TouchPhase::End => translated.push(InputEvent::PointerUp {
                        id: pointer_id,
                        button: PointerButton::Primary,
                        pos: *pos,
                    }),
                    TouchPhase::Cancel => {
                        translated.push(InputEvent::PointerCancel { id: pointer_id })
                    }
                }
            }
            Event::PointerMoved(pos) if !has_touch => translated.push(InputEvent::PointerMove {
                id: MOUSE_POINTER_ID,
                pos: *pos,
            }),
            Event::PointerButton {
                pos,
                button,
                pressed,
                ..
            } if !has_touch => {
                let button = translate_pointer_button(*button);
                if *pressed {
                    translated.push(InputEvent::PointerDown {
                        id: MOUSE_POINTER_ID,
                        button,
                        pos: *pos,
                    });
                } else {
                    translated.push(InputEvent::PointerUp {
                        id: MOUSE_POINTER_ID,
                        button,
                        pos: *pos,
                    });
                }
            }
            Event::Key {
                key,
                physical_key,
                pressed,
                repeat,
                modifiers,
            } => {
                let modifiers = translate_modifiers(*modifiers);
                if *key == Key::Escape && *pressed {
                    if !*repeat && !modifiers.blocks_note() {
                        translated.push(InputEvent::Escape { time });
                    }
                    continue;
                }
                if *physical_key == Some(Key::Space) {
                    if *pressed {
                        translated.push(InputEvent::SustainDown {
                            repeat: *repeat,
                            modifiers,
                        });
                    } else {
                        translated.push(InputEvent::SustainUp);
                    }
                    continue;
                }
                let Some(physical) = (*physical_key).and_then(physical_key_from_egui) else {
                    continue;
                };
                if *pressed {
                    translated.push(InputEvent::KeyDown {
                        key: physical,
                        repeat: *repeat,
                        modifiers,
                    });
                } else {
                    translated.push(InputEvent::KeyUp { key: physical });
                }
            }
            _ => {}
        }
    }

    translated
}

fn touch_pointer_id(id: TouchId) -> Option<u32> {
    u32::try_from(id.0).ok()?.checked_add(1)
}

fn translate_pointer_button(button: EguiPointerButton) -> PointerButton {
    match button {
        EguiPointerButton::Primary => PointerButton::Primary,
        EguiPointerButton::Secondary => PointerButton::Secondary,
        EguiPointerButton::Middle => PointerButton::Middle,
        EguiPointerButton::Extra1 | EguiPointerButton::Extra2 => PointerButton::Other,
    }
}

fn translate_modifiers(modifiers: Modifiers) -> KeyModifiers {
    KeyModifiers {
        ctrl: modifiers.ctrl || modifiers.command,
        alt: modifiers.alt,
        win: modifiers.mac_cmd,
    }
}

fn physical_key_from_egui(key: Key) -> Option<PhysicalKey> {
    Some(match key {
        Key::Z => PhysicalKey::Z,
        Key::X => PhysicalKey::X,
        Key::C => PhysicalKey::C,
        Key::V => PhysicalKey::V,
        Key::B => PhysicalKey::B,
        Key::N => PhysicalKey::N,
        Key::M => PhysicalKey::M,
        Key::Q => PhysicalKey::Q,
        Key::W => PhysicalKey::W,
        Key::E => PhysicalKey::E,
        Key::R => PhysicalKey::R,
        Key::T => PhysicalKey::T,
        Key::Y => PhysicalKey::Y,
        Key::U => PhysicalKey::U,
        _ => return None,
    })
}
