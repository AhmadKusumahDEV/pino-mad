//! Test headless sustain di UI: Spasi, fokus, footer, pending audio, dan all-notes-off.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use eframe::CreationContext;
use pino_core::settings::VelocityCurve as CoreCurve;
use pino_core::Theme as ThemePreference;
use pino_ui::egui::{
    pos2, vec2, Color32, Context, Event, FontId, FullOutput, Key, Modifiers,
    PointerButton as EguiPointerButton, Pos2, RawInput, Rect, Vec2,
};
use pino_ui::settings_panel::SETTINGS_BUTTON_ID;
use pino_ui::{
    shell_layout, strings, AudioControl, AudioMessage, AudioStatus, KeyboardLayout, PinoApp,
    SettingsControl, SoundPreferences, UiPreferences, SIDE_MARGIN,
};

struct FakeSettings(Rc<RefCell<UiPreferences>>);

impl SettingsControl for FakeSettings {
    fn preferences(&self) -> UiPreferences {
        *self.0.borrow()
    }

    fn sound(&self) -> SoundPreferences {
        SoundPreferences::default()
    }

    fn is_read_only(&self) -> bool {
        false
    }

    fn set_onboarding_completed(&mut self, completed: bool) {
        self.0.borrow_mut().onboarding_completed = completed;
    }

    fn set_theme(&mut self, _theme: ThemePreference) {}
    fn set_show_note_labels(&mut self, _show: bool) {}
    fn set_show_key_labels(&mut self, _show: bool) {}
    fn set_master_db(&mut self, _db: f32) {}
    fn set_reverb(&mut self, _mix: f32) {}
    fn set_velocity_curve(&mut self, _curve: CoreCurve) {}
    fn set_computer_velocity(&mut self, _velocity: f32) {}
    fn reset_preferences(&mut self) {}
    fn notice(&self) -> Option<String> {
        None
    }
    fn dismiss_notice(&mut self) {}
    fn poll(&mut self) {}
    fn flush(&mut self) {}
}

#[derive(Clone, Debug)]
struct SharedAudio {
    status: AudioStatus,
    messages: Vec<AudioMessage>,
    retries: usize,
    stops: usize,
}

impl Default for SharedAudio {
    fn default() -> Self {
        Self {
            status: AudioStatus::Ready,
            messages: Vec::new(),
            retries: 0,
            stops: 0,
        }
    }
}

struct FakeAudio(Rc<RefCell<SharedAudio>>);

impl AudioControl for FakeAudio {
    fn status(&self) -> AudioStatus {
        self.0.borrow().status.clone()
    }

    fn send(&mut self, message: AudioMessage) {
        self.0.borrow_mut().messages.push(message);
    }

    fn retry(&mut self) {
        let mut state = self.0.borrow_mut();
        state.retries += 1;
        if state.status.is_failed() {
            state.status = AudioStatus::Loading;
        }
    }

    fn stop(&mut self) {
        self.0.borrow_mut().stops += 1;
    }
}

struct Harness {
    ctx: Context,
    app: PinoApp,
    settings: Rc<RefCell<UiPreferences>>,
    audio: Rc<RefCell<SharedAudio>>,
    size: Vec2,
    time: f64,
}

impl Harness {
    fn new(width: f32, height: f32, onboarding_completed: bool, status: AudioStatus) -> Self {
        let settings = Rc::new(RefCell::new(UiPreferences {
            onboarding_completed,
            ..UiPreferences::default()
        }));
        let audio = Rc::new(RefCell::new(SharedAudio {
            status,
            ..SharedAudio::default()
        }));
        let ctx = Context::default();
        let cc = CreationContext::_new_kittest(ctx.clone());
        let app = PinoApp::new(
            &cc,
            Box::new(FakeAudio(audio.clone())),
            Box::new(FakeSettings(settings.clone())),
        );
        Self {
            ctx,
            app,
            settings,
            audio,
            size: vec2(width, height),
            time: 0.0,
        }
    }

    fn ready() -> Self {
        Self::new(1280.0, 720.0, true, AudioStatus::Ready)
    }

    fn frame_focused(&mut self, focused: bool, events: Vec<Event>) -> FullOutput {
        self.time += 1.0 / 60.0;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), self.size)),
            time: Some(self.time),
            events,
            focused,
            ..Default::default()
        };
        let ctx = self.ctx.clone();
        let app = &mut self.app;
        let mut output = ctx.run_ui(input, |ui| app.draw(ui));
        output.textures_delta.clear();
        output
    }

    fn frame_with(&mut self, events: Vec<Event>) -> FullOutput {
        self.frame_focused(true, events)
    }

    fn frame_close_requested(&mut self, events: Vec<Event>) -> FullOutput {
        self.time += 1.0 / 60.0;
        let root = pino_ui::egui::ViewportId::ROOT;
        let mut info = pino_ui::egui::ViewportInfo::default();
        info.events.push(pino_ui::egui::ViewportEvent::Close);
        let input = RawInput {
            viewport_id: root,
            viewports: std::iter::once((root, info)).collect(),
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), self.size)),
            time: Some(self.time),
            events,
            focused: true,
            ..Default::default()
        };
        let ctx = self.ctx.clone();
        let app = &mut self.app;
        let mut output = ctx.run_ui(input, |ui| app.draw(ui));
        output.textures_delta.clear();
        output
    }

    fn frame(&mut self) {
        let _ = self.frame_with(Vec::new());
    }

    fn messages(&self) -> Vec<AudioMessage> {
        self.audio.borrow().messages.clone()
    }

    fn clear_messages(&self) {
        self.audio.borrow_mut().messages.clear();
    }

    fn set_status(&mut self, status: AudioStatus) {
        self.audio.borrow_mut().status = status;
    }

    fn click_at(&mut self, pos: Pos2) {
        self.frame_with(vec![
            Event::PointerMoved(pos),
            pointer_button(pos, EguiPointerButton::Primary, true),
        ]);
        self.frame_with(vec![pointer_button(pos, EguiPointerButton::Primary, false)]);
    }

    fn rect_of_id(&self, id: &str) -> Rect {
        self.ctx
            .read_response(pino_ui::egui::Id::unique(id))
            .unwrap_or_else(|| panic!("widget {id} tidak ditemukan"))
            .rect
    }

    fn click_settings_button(&mut self) {
        let pos = self.rect_of_id(SETTINGS_BUTTON_ID).center();
        self.click_at(pos);
        self.frame();
        assert!(self.app.is_settings_open(), "panel harus terbuka");
    }

    fn click_retry_button(&mut self) {
        let retry_id = self.ctx.viewport_id().root_ui_id().with("pino-audio-retry");
        let rect = self
            .ctx
            .read_response(retry_id)
            .expect("tombol Coba lagi harus ada")
            .rect;
        self.click_at(rect.center());
    }
}

fn pointer_button(pos: Pos2, button: EguiPointerButton, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn space_event(pressed: bool, repeat: bool, modifiers: Modifiers) -> Event {
    Event::Key {
        key: Key::Space,
        physical_key: Some(Key::Space),
        pressed,
        repeat,
        modifiers,
    }
}

fn space_down() -> Event {
    space_event(true, false, Modifiers::NONE)
}

fn space_up() -> Event {
    space_event(false, false, Modifiers::NONE)
}

fn z_event(pressed: bool) -> Event {
    Event::Key {
        key: Key::Z,
        physical_key: Some(Key::Z),
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

fn escape_event(pressed: bool) -> Event {
    Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

fn output_texts(output: &FullOutput) -> Vec<String> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            pino_ui::egui::epaint::Shape::Text(text) => Some(text.galley.job.text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn space_toggles_sustain_without_playing_and_footer_shows_state() {
    let mut harness = Harness::ready();
    harness.frame();
    harness.clear_messages();

    let _ = harness.frame_with(vec![space_down()]);
    assert_eq!(harness.messages(), vec![AudioMessage::Sustain(true)]);
    assert!(
        !harness
            .messages()
            .iter()
            .any(|m| matches!(m, AudioMessage::NoteOn { .. })),
        "Spasi tidak boleh membunyikan nada"
    );

    let output = harness.frame_with(Vec::new());
    let texts = output_texts(&output);
    assert!(
        texts
            .iter()
            .any(|text| text == strings::FOOTER_SUSTAIN_ACTIVE),
        "footer harus menampilkan keterangan sustain aktif: {texts:?}"
    );

    harness.clear_messages();
    let _ = harness.frame_with(vec![space_up()]);
    assert_eq!(harness.messages(), vec![AudioMessage::Sustain(false)]);
    let output = harness.frame_with(Vec::new());
    let texts = output_texts(&output);
    assert!(texts.iter().any(|text| text == strings::FOOTER_HINT));
    assert!(!texts
        .iter()
        .any(|text| text == strings::FOOTER_SUSTAIN_ACTIVE));

    // Spasi tanpa physical_key dan ulangan otomatis diabaikan.
    harness.clear_messages();
    harness.frame_with(vec![Event::Key {
        key: Key::Space,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    harness.frame_with(vec![space_event(true, true, Modifiers::NONE)]);
    assert!(harness.messages().is_empty());
}

#[test]
fn space_sustain_and_note_events_keep_their_order() {
    let mut harness = Harness::ready();
    harness.frame();
    harness.clear_messages();

    harness.frame_with(vec![space_down()]);
    harness.frame_with(vec![z_event(true)]);
    harness.frame_with(vec![z_event(false)]);
    harness.frame_with(vec![space_up()]);
    assert_eq!(
        harness.messages(),
        vec![
            AudioMessage::Sustain(true),
            AudioMessage::NoteOn {
                note: pino_core::NoteId::new(60).unwrap(),
                velocity: 92,
            },
            AudioMessage::NoteOff {
                note: pino_core::NoteId::new(60).unwrap(),
            },
            AudioMessage::Sustain(false),
        ]
    );
}

#[test]
fn space_is_sustain_on_piano_focus_but_not_on_panel_control_focus() {
    let mut harness = Harness::ready();
    harness.frame();
    let window = Rect::from_min_size(pos2(0.0, 0.0), harness.size);
    let shell = shell_layout(window);
    let keyboard = KeyboardLayout::from_area(shell.keyboard_band);
    let c4 = keyboard.keys()[0].rect.center();

    harness.click_at(c4);
    harness.frame();
    assert!(
        harness.ctx.memory(|memory| memory.focused()).is_some(),
        "klik tuts harus memberi fokus pada tuts"
    );
    harness.clear_messages();
    harness.frame_with(vec![space_down()]);
    assert_eq!(harness.messages(), vec![AudioMessage::Sustain(true)]);
    harness.frame_with(vec![space_up()]);
    assert_eq!(
        harness.messages().last(),
        Some(&AudioMessage::Sustain(false))
    );

    harness.click_settings_button();
    let tab_down = Event::Key {
        key: Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let tab_up = Event::Key {
        key: Key::Tab,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    harness.frame_with(vec![tab_down]);
    harness.frame_with(vec![tab_up]);
    assert!(
        harness.ctx.memory(|memory| memory.focused()).is_some(),
        "Tab harus memfokuskan kontrol panel"
    );

    harness.clear_messages();
    harness.frame_with(vec![space_down()]);
    assert!(
        !harness
            .messages()
            .iter()
            .any(|message| matches!(message, AudioMessage::Sustain(_))),
        "Spasi pada kontrol panel tidak boleh mengaktifkan sustain"
    );
    harness.frame_with(vec![space_up()]);
    assert!(!harness
        .messages()
        .iter()
        .any(|message| matches!(message, AudioMessage::Sustain(_))));
}

#[test]
fn space_sustain_does_not_complete_onboarding() {
    let mut harness = Harness::new(1280.0, 720.0, false, AudioStatus::Ready);
    let output = harness.frame_with(Vec::new());
    assert!(output_texts(&output)
        .iter()
        .any(|text| text == strings::ONBOARDING_TITLE));
    harness.clear_messages();

    let _ = harness.frame_with(vec![space_down()]);
    assert_eq!(harness.messages(), vec![AudioMessage::Sustain(true)]);
    let output = harness.frame_with(Vec::new());
    assert!(
        output_texts(&output)
            .iter()
            .any(|text| text == strings::ONBOARDING_TITLE),
        "Spasi tidak boleh menutup kartu onboarding"
    );
    assert!(!harness.settings.borrow().onboarding_completed);

    harness.frame_with(vec![space_up()]);
    assert!(!harness.settings.borrow().onboarding_completed);
}

#[test]
fn sustain_during_loading_survives_pending_expiry_and_precedes_pending_note() {
    let mut harness = Harness::new(1280.0, 720.0, true, AudioStatus::Loading);
    harness.frame();
    harness.clear_messages();

    harness.frame_with(vec![space_down()]);
    assert!(harness.messages().is_empty());
    std::thread::sleep(Duration::from_millis(550));
    harness.frame();
    assert!(harness.messages().is_empty());

    harness.set_status(AudioStatus::Ready);
    harness.frame();
    let messages = harness.messages();
    assert_eq!(messages.len(), 3, "{messages:?}");
    assert!(matches!(messages[0], AudioMessage::SetMasterGainDb(_)));
    assert!(matches!(messages[1], AudioMessage::SetReverbMix(_)));
    assert_eq!(messages[2], AudioMessage::Sustain(true));

    harness.clear_messages();
    harness.frame_with(vec![space_up()]);
    assert_eq!(harness.messages(), vec![AudioMessage::Sustain(false)]);

    // Urutan saat siap: volume/reverb, sustain, lalu nada tertunda.
    let mut harness = Harness::new(1280.0, 720.0, true, AudioStatus::Loading);
    harness.frame();
    harness.clear_messages();
    harness.frame_with(vec![z_event(true)]);
    harness.frame_with(vec![space_down()]);
    assert!(harness.messages().is_empty());
    harness.set_status(AudioStatus::Ready);
    harness.frame();
    let messages = harness.messages();
    assert_eq!(messages.len(), 4, "{messages:?}");
    assert!(matches!(messages[0], AudioMessage::SetMasterGainDb(_)));
    assert!(matches!(messages[1], AudioMessage::SetReverbMix(_)));
    assert_eq!(messages[2], AudioMessage::Sustain(true));
    assert!(matches!(
        messages[3],
        AudioMessage::NoteOn { note, .. } if note.value() == 60
    ));
}

#[test]
fn sustain_released_during_loading_sends_only_current_status_when_ready() {
    let mut harness = Harness::new(1280.0, 720.0, true, AudioStatus::Loading);
    harness.frame();
    harness.clear_messages();
    harness.frame_with(vec![space_down()]);
    harness.frame_with(vec![space_up()]);
    assert!(harness.messages().is_empty());

    harness.set_status(AudioStatus::Ready);
    harness.frame();
    let messages = harness.messages();
    assert_eq!(messages.len(), 3, "{messages:?}");
    assert!(matches!(messages[0], AudioMessage::SetMasterGainDb(_)));
    assert!(matches!(messages[1], AudioMessage::SetReverbMix(_)));
    assert_eq!(messages[2], AudioMessage::Sustain(false));
}

#[test]
fn retry_releases_sustain_and_resends_status_before_pending_note() {
    let mut harness = Harness::ready();
    harness.frame();
    harness.frame_with(vec![space_down()]);
    harness.frame_with(vec![z_event(true)]);
    harness.clear_messages();

    harness.set_status(AudioStatus::Failed("speaker dicabut".into()));
    harness.frame();
    harness.click_retry_button();
    assert_eq!(harness.audio.borrow().retries, 1);
    assert_eq!(harness.audio.borrow().status, AudioStatus::Loading);
    let released = harness.messages();
    assert!(
        released.contains(&AudioMessage::Sustain(false)),
        "{released:?}"
    );
    assert!(
        released.contains(&AudioMessage::AllNotesOff),
        "{released:?}"
    );

    harness.clear_messages();
    // Spasi dan Z yang masih tertahan setelah FocusLost/Tab tidak boleh
    // menyalakan ulang sustain; pengguna harus melepas lalu menekan ulang.
    harness.frame_with(vec![space_up()]);
    harness.frame_with(vec![z_event(false)]);
    assert!(harness.messages().is_empty());
    harness.frame_with(vec![space_down()]);
    harness.frame_with(vec![z_event(true)]);
    assert!(harness.messages().is_empty());

    harness.set_status(AudioStatus::Ready);
    harness.frame();
    let messages = harness.messages();
    assert_eq!(messages.len(), 4, "{messages:?}");
    assert!(matches!(messages[0], AudioMessage::SetMasterGainDb(_)));
    assert!(matches!(messages[1], AudioMessage::SetReverbMix(_)));
    assert_eq!(messages[2], AudioMessage::Sustain(true));
    assert!(matches!(
        messages[3],
        AudioMessage::NoteOn { note, .. } if note.value() == 60
    ));
}

#[test]
fn focus_lost_panel_open_and_double_escape_clear_sustain_and_ignore_held_repeat() {
    // Fokus window hilang.
    let mut harness = Harness::ready();
    harness.frame();
    harness.frame_with(vec![space_down()]);
    harness.frame_with(vec![z_event(true)]);
    harness.clear_messages();
    harness.frame_focused(false, Vec::new());
    let released = harness.messages();
    assert!(
        released.contains(&AudioMessage::Sustain(false)),
        "{released:?}"
    );
    assert!(
        released.contains(&AudioMessage::AllNotesOff),
        "{released:?}"
    );
    let output = harness.frame_focused(true, Vec::new());
    assert!(output_texts(&output)
        .iter()
        .any(|text| text == strings::FOOTER_HINT));
    harness.clear_messages();
    harness.frame_with(vec![space_event(true, true, Modifiers::NONE)]);
    harness.frame_with(vec![space_up()]);
    assert!(harness.messages().is_empty());
    harness.frame_with(vec![space_down()]);
    assert_eq!(harness.messages(), vec![AudioMessage::Sustain(true)]);

    // Panel dibuka.
    let mut harness = Harness::ready();
    harness.frame();
    harness.frame_with(vec![space_down()]);
    harness.frame_with(vec![z_event(true)]);
    harness.clear_messages();
    harness.click_settings_button();
    let released = harness.messages();
    assert!(
        released.contains(&AudioMessage::Sustain(false)),
        "{released:?}"
    );
    assert!(
        released.contains(&AudioMessage::AllNotesOff),
        "{released:?}"
    );
    harness.clear_messages();
    harness.frame_with(vec![space_event(true, true, Modifiers::NONE)]);
    assert!(!harness
        .messages()
        .iter()
        .any(|message| matches!(message, AudioMessage::Sustain(_))));

    // Escape dua kali.
    let mut harness = Harness::ready();
    harness.frame();
    harness.frame_with(vec![space_down()]);
    harness.clear_messages();
    harness.frame_with(vec![escape_event(true)]);
    harness.frame_with(vec![escape_event(false)]);
    assert!(harness.messages().is_empty());
    harness.frame_with(vec![escape_event(true)]);
    let released = harness.messages();
    assert!(
        released.contains(&AudioMessage::Sustain(false)),
        "{released:?}"
    );
    assert!(
        released.contains(&AudioMessage::AllNotesOff),
        "{released:?}"
    );
}

#[test]
fn window_close_releases_sustain_and_notes() {
    let mut harness = Harness::ready();
    harness.frame();
    harness.frame_with(vec![space_down()]);
    harness.frame_with(vec![z_event(true)]);
    harness.clear_messages();

    let _ = harness.frame_close_requested(Vec::new());
    let released = harness.messages();
    assert!(
        released.contains(&AudioMessage::NoteOff {
            note: pino_core::NoteId::new(60).unwrap()
        }),
        "{released:?}"
    );
    assert!(
        released.contains(&AudioMessage::Sustain(false)),
        "{released:?}"
    );
    assert!(
        released.contains(&AudioMessage::AllNotesOff),
        "{released:?}"
    );
}

#[test]
fn footer_strings_fit_1024_and_are_textually_distinct() {
    let ctx = Context::default();
    let mut widths = Vec::new();
    let mut output = ctx.run_ui(RawInput::default(), |_ui| {
        ctx.fonts_mut(|fonts| {
            for text in [strings::FOOTER_HINT, strings::FOOTER_SUSTAIN_ACTIVE] {
                let galley = fonts.layout_no_wrap(
                    text.to_owned(),
                    FontId::proportional(12.0),
                    Color32::WHITE,
                );
                widths.push(galley.size().x);
            }
        });
    });
    output.textures_delta.clear();
    let available = 1024.0 - 2.0 * SIDE_MARGIN;
    for width in widths {
        assert!(
            width <= available,
            "teks footer terlalu lebar: {width} > {available}"
        );
    }
    assert!(strings::FOOTER_HINT.contains("Spasi"));
    assert!(strings::FOOTER_HINT.to_lowercase().contains("sustain"));
    assert!(strings::FOOTER_SUSTAIN_ACTIVE.contains("Sustain aktif"));
    assert_ne!(strings::FOOTER_HINT, strings::FOOTER_SUSTAIN_ACTIVE);
}
