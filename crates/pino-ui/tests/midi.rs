//! Test headless integrasi MIDI di UI: footer, snapshot tuts, onboarding, fokus, kurva.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use eframe::CreationContext;
use pino_core::settings::VelocityCurve as CoreCurve;
use pino_core::{NoteId, Theme as ThemePreference};
use pino_input::VelocityCurve as InputCurve;
use pino_ui::egui::{
    pos2, vec2, Color32, Context, Event, FontId, FullOutput, Id, Key, Modifiers, PointerButton,
    Pos2, RawInput, Rect, Vec2,
};
use pino_ui::keyboard::SIDE_MARGIN;
use pino_ui::settings_panel::{SETTINGS_BUTTON_ID, VOLUME_SLIDER_ID};
use pino_ui::{
    shell_layout, strings, AudioControl, AudioMessage, AudioStatus, InputController, InputEvent,
    KeyboardLayout, MidiStatus, PinoApp, PointerButton as InputPointerButton, PressedNotes,
    SettingsControl, SoundPreferences, UiPreferences, MOUSE_POINTER_ID,
};

#[derive(Clone, Debug)]
struct SharedSettings {
    prefs: UiPreferences,
    sound: SoundPreferences,
}

impl Default for SharedSettings {
    fn default() -> Self {
        Self {
            prefs: UiPreferences {
                theme: ThemePreference::Dark,
                onboarding_completed: true,
                ..UiPreferences::default()
            },
            sound: SoundPreferences::default(),
        }
    }
}

struct FakeSettings(Rc<RefCell<SharedSettings>>);

impl SettingsControl for FakeSettings {
    fn preferences(&self) -> UiPreferences {
        self.0.borrow().prefs
    }

    fn sound(&self) -> SoundPreferences {
        self.0.borrow().sound
    }

    fn is_read_only(&self) -> bool {
        false
    }

    fn set_onboarding_completed(&mut self, completed: bool) {
        self.0.borrow_mut().prefs.onboarding_completed = completed;
    }

    fn set_theme(&mut self, theme: ThemePreference) {
        self.0.borrow_mut().prefs.theme = theme;
    }

    fn set_show_note_labels(&mut self, _show: bool) {}
    fn set_show_key_labels(&mut self, _show: bool) {}
    fn set_master_db(&mut self, db: f32) {
        self.0.borrow_mut().sound.master_db = db;
    }
    fn set_reverb(&mut self, mix: f32) {
        self.0.borrow_mut().sound.reverb = mix;
    }
    fn set_velocity_curve(&mut self, curve: CoreCurve) {
        self.0.borrow_mut().sound.velocity_curve = curve;
    }
    fn set_computer_velocity(&mut self, velocity: f32) {
        self.0.borrow_mut().sound.computer_velocity = velocity;
    }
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
    pressed: PressedNotes,
    midi_status: MidiStatus,
    midi_note_count: u64,
    sustain_active: bool,
    midi_sustain_active: bool,
    curves: Vec<InputCurve>,
    scans: usize,
}

impl Default for SharedAudio {
    fn default() -> Self {
        Self {
            status: AudioStatus::Ready,
            messages: Vec::new(),
            retries: 0,
            stops: 0,
            pressed: PressedNotes::EMPTY,
            midi_status: MidiStatus::NoDevice,
            midi_note_count: 0,
            sustain_active: false,
            midi_sustain_active: false,
            curves: Vec::new(),
            scans: 0,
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

    fn pressed_notes(&self) -> PressedNotes {
        self.0.borrow().pressed
    }

    fn midi_status(&self) -> MidiStatus {
        self.0.borrow().midi_status.clone()
    }

    fn midi_note_count(&self) -> u64 {
        self.0.borrow().midi_note_count
    }

    fn sustain_active(&self) -> bool {
        self.0.borrow().sustain_active
    }

    fn midi_sustain_active(&self) -> bool {
        self.0.borrow().midi_sustain_active
    }

    fn set_velocity_curve(&mut self, curve: InputCurve) {
        self.0.borrow_mut().curves.push(curve);
    }

    fn request_midi_scan(&mut self) {
        self.0.borrow_mut().scans += 1;
    }
}

struct Harness {
    ctx: Context,
    app: PinoApp,
    settings: Rc<RefCell<SharedSettings>>,
    audio: Rc<RefCell<SharedAudio>>,
    size: Vec2,
    time: f64,
}

impl Harness {
    fn new(width: f32, height: f32, settings: SharedSettings, audio: SharedAudio) -> Self {
        let settings = Rc::new(RefCell::new(settings));
        let audio = Rc::new(RefCell::new(audio));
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

    fn ready(width: f32, height: f32) -> Self {
        Self::new(
            width,
            height,
            SharedSettings::default(),
            SharedAudio::default(),
        )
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

    fn frame(&mut self) -> FullOutput {
        self.frame_focused(true, Vec::new())
    }

    fn frame_with(&mut self, events: Vec<Event>) -> FullOutput {
        self.frame_focused(true, events)
    }

    fn click_at(&mut self, pos: Pos2) {
        self.frame_with(vec![Event::PointerMoved(pos), pointer_button(pos, true)]);
        self.frame_with(vec![pointer_button(pos, false)]);
    }
}

fn pointer_button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn output_text_rects(output: &FullOutput) -> Vec<(String, Rect)> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            pino_ui::egui::epaint::Shape::Text(text) => Some((
                text.galley.job.text.clone(),
                Rect::from_min_size(text.pos, text.galley.size()),
            )),
            _ => None,
        })
        .collect()
}

fn output_texts(output: &FullOutput) -> Vec<String> {
    output_text_rects(output)
        .into_iter()
        .map(|(text, _)| text)
        .collect()
}

fn note(value: u8) -> NoteId {
    NoteId::new(value).expect("nomor MIDI valid")
}

fn pressed_with(value: u8) -> PressedNotes {
    let mut notes = PressedNotes::EMPTY;
    notes.insert(note(value));
    notes
}

#[test]
fn retry_releases_all_notes_and_clears_pointer_bindings() {
    let layout =
        KeyboardLayout::from_area(Rect::from_min_size(pos2(0.0, 0.0), vec2(1400.0, 300.0)));
    let target = note(60);
    let center = layout.key(target).unwrap().rect.center();
    let mut input = InputController::new();
    assert_eq!(
        input
            .handle(
                InputEvent::PointerDown {
                    id: MOUSE_POINTER_ID,
                    button: InputPointerButton::Primary,
                    pos: center,
                },
                &layout,
                true,
            )
            .len(),
        1
    );
    assert!(input.is_pressed(target));

    let released = input.handle(InputEvent::FocusLost, &layout, false);
    assert!(released.contains(&AudioMessage::NoteOff { note: target }));
    assert!(released.contains(&AudioMessage::AllNotesOff));
    assert!(!input.is_pressed(target));
    assert_eq!(input.active_pointer_count(), 0);
    assert!(input
        .handle(
            InputEvent::PointerUp {
                id: MOUSE_POINTER_ID,
                button: InputPointerButton::Primary,
                pos: center,
            },
            &layout,
            true,
        )
        .is_empty());
}

#[test]
fn footer_midi_indicator_shows_device_name_disconnected_or_nothing() {
    let mut harness = Harness::ready(1280.0, 720.0);
    let output = harness.frame();
    let texts = output_texts(&output);
    assert!(!texts
        .iter()
        .any(|text| text == strings::FOOTER_MIDI_DISCONNECTED));
    assert!(!texts.iter().any(|text| text == "Keystation 49"));

    harness.audio.borrow_mut().midi_status = MidiStatus::Connected("Keystation 49".to_string());
    let output = harness.frame();
    assert!(output_texts(&output)
        .iter()
        .any(|text| text == "Keystation 49"));

    harness.audio.borrow_mut().midi_status = MidiStatus::Disconnected;
    let output = harness.frame();
    let texts = output_texts(&output);
    assert!(texts
        .iter()
        .any(|text| text == strings::FOOTER_MIDI_DISCONNECTED));
    assert!(!texts.iter().any(|text| text == "Keystation 49"));
}

#[test]
fn footer_long_midi_name_truncates_and_fits_1024_with_hint_and_sustain() {
    let long_name =
        "Roland FP-30 Digital Piano With A Very Long Device Name That Keeps Going Beyond Footer Width 0123456789";
    let mut harness = Harness::ready(1024.0, 640.0);
    harness.audio.borrow_mut().midi_status = MidiStatus::Connected(long_name.to_string());

    for sustain_active in [false, true] {
        harness.audio.borrow_mut().sustain_active = sustain_active;
        harness.audio.borrow_mut().midi_sustain_active = sustain_active;
        let output = harness.frame();
        let shapes = output_text_rects(&output);
        let center_text = if sustain_active {
            strings::FOOTER_SUSTAIN_MIDI_ACTIVE
        } else {
            strings::FOOTER_HINT
        };
        let center = shapes
            .iter()
            .find(|(text, _)| text == center_text)
            .unwrap_or_else(|| panic!("teks tengah {center_text} harus ada"));
        let indicator = shapes
            .iter()
            .find(|(text, _)| text.ends_with('…'))
            .unwrap_or_else(|| {
                panic!("nama MIDI panjang harus dipotong dengan elipsis: {shapes:?}")
            });
        assert!(indicator.0.len() < long_name.len());
        assert!(long_name.starts_with(indicator.0.trim_end_matches('…')));
        let footer = shell_layout(Rect::from_min_size(pos2(0.0, 0.0), harness.size)).footer;
        assert!(
            indicator.1.right() <= footer.right() - SIDE_MARGIN + 0.5,
            "indikator keluar footer: {:?}",
            indicator.1
        );
        assert!(
            indicator.1.left() > center.1.right() + 4.0,
            "indikator bertumpuk dengan teks tengah {} pada 1024: {:?} vs {:?}",
            center.0,
            indicator.1,
            center.1
        );
        assert!(center.1.left() >= footer.left());
        assert!(center.1.right() <= footer.right());
    }

    // Teks terputus juga muat dengan keterangan sustain pada 1024.
    harness.audio.borrow_mut().midi_status = MidiStatus::Disconnected;
    harness.audio.borrow_mut().sustain_active = true;
    harness.audio.borrow_mut().midi_sustain_active = true;
    let output = harness.frame();
    let shapes = output_text_rects(&output);
    let disconnected = shapes
        .iter()
        .find(|(text, _)| text == strings::FOOTER_MIDI_DISCONNECTED)
        .expect("keterangan terputus harus tampil");
    let center = shapes
        .iter()
        .find(|(text, _)| text == strings::FOOTER_SUSTAIN_MIDI_ACTIVE)
        .expect("keterangan sustain harus tampil");
    assert!(disconnected.1.left() > center.1.right() + 4.0);
    let footer = shell_layout(Rect::from_min_size(pos2(0.0, 0.0), harness.size)).footer;
    assert!(disconnected.1.right() <= footer.right() - SIDE_MARGIN + 0.5);
}

#[test]
fn midi_pressed_snapshot_lights_key_and_idle_does_not_repaint_continuously() {
    let mut harness = Harness::ready(1280.0, 720.0);
    let window = Rect::from_min_size(pos2(0.0, 0.0), harness.size);
    let keyboard = KeyboardLayout::from_area(shell_layout(window).keyboard_band);
    let key_rect = keyboard.key(note(60)).unwrap().rect;
    let pressed_color = pino_ui::Theme::dark().key_pressed;

    let idle = harness.frame();
    let count_pressed = |output: &FullOutput| {
        output
            .shapes
            .iter()
            .filter(|clipped| match &clipped.shape {
                pino_ui::egui::epaint::Shape::Rect(rect) => {
                    rect.fill == pressed_color && rect.rect.intersects(key_rect.expand(8.0))
                }
                _ => false,
            })
            .count()
    };
    assert_eq!(count_pressed(&idle), 0);

    harness.audio.borrow_mut().pressed = pressed_with(60);
    let output = harness.frame();
    assert!(
        count_pressed(&output) >= 1,
        "tuts C4 harus menyala dari snapshot MIDI"
    );

    harness.audio.borrow_mut().pressed = PressedNotes::EMPTY;
    let output = harness.frame();
    assert_eq!(count_pressed(&output), 0);

    // Tidak ada repaint terus-menerus saat diam.
    let mut settled = false;
    for _ in 0..10 {
        let output = harness.frame();
        let delay = output
            .viewport_output
            .values()
            .next()
            .map(|viewport| viewport.repaint_delay)
            .unwrap_or_default();
        if delay >= Duration::from_millis(200) {
            settled = true;
            break;
        }
    }
    assert!(settled, "UI idle tidak boleh meminta repaint terus-menerus");
}

#[test]
fn first_midi_note_count_closes_onboarding() {
    let settings = SharedSettings {
        prefs: UiPreferences {
            onboarding_completed: false,
            ..SharedSettings::default().prefs
        },
        ..SharedSettings::default()
    };
    let mut harness = Harness::new(1280.0, 720.0, settings, SharedAudio::default());
    let output = harness.frame();
    assert!(output_texts(&output)
        .iter()
        .any(|text| text == strings::ONBOARDING_TITLE));
    assert!(!harness.settings.borrow().prefs.onboarding_completed);

    harness.audio.borrow_mut().midi_note_count = 1;
    let output = harness.frame();
    assert!(!output_texts(&output)
        .iter()
        .any(|text| text == strings::ONBOARDING_TITLE));
    assert!(harness.settings.borrow().prefs.onboarding_completed);
}

#[test]
fn focus_regain_requests_rescan_only_when_not_connected() {
    let mut harness = Harness::ready(1280.0, 720.0);
    harness.frame();
    assert_eq!(harness.audio.borrow().scans, 0);

    harness.frame_focused(false, Vec::new());
    harness.frame();
    assert_eq!(
        harness.audio.borrow().scans,
        1,
        "fokus kembali meminta scan"
    );

    harness.audio.borrow_mut().midi_status = MidiStatus::Connected("Keystation 49".to_string());
    harness.frame();
    harness.frame_focused(false, Vec::new());
    harness.frame();
    assert_eq!(
        harness.audio.borrow().scans,
        1,
        "sambungan aktif tidak boleh memicu scan"
    );

    harness.audio.borrow_mut().midi_status = MidiStatus::Disconnected;
    harness.frame();
    harness.frame_focused(false, Vec::new());
    harness.frame();
    assert_eq!(harness.audio.borrow().scans, 2);
}

#[test]
fn velocity_curve_changes_are_forwarded_once() {
    let mut harness = Harness::ready(1280.0, 720.0);
    let initial = harness.audio.borrow().curves.clone();
    assert_eq!(initial, vec![InputCurve::Linear]);
    harness.frame();
    assert_eq!(
        harness.audio.borrow().curves.len(),
        1,
        "nilai sama tidak dikirim ulang"
    );

    harness.settings.borrow_mut().sound.velocity_curve = CoreCurve::Soft;
    harness.frame();
    assert_eq!(
        harness.audio.borrow().curves.last(),
        Some(&InputCurve::Soft)
    );
    let sent = harness.audio.borrow().curves.len();
    harness.frame();
    assert_eq!(harness.audio.borrow().curves.len(), sent);
}

fn space_event(pressed: bool) -> Event {
    Event::Key {
        key: Key::Space,
        physical_key: Some(Key::Space),
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn sustain_footer_text_names_only_the_active_source() {
    // Spasi saja.
    let mut harness = Harness::ready(1280.0, 720.0);
    harness.frame_with(vec![space_event(true)]);
    let output = harness.frame();
    let texts = output_texts(&output);
    assert!(texts
        .iter()
        .any(|text| text == strings::FOOTER_SUSTAIN_ACTIVE));
    assert!(!texts
        .iter()
        .any(|text| text == strings::FOOTER_SUSTAIN_MIDI_ACTIVE));
    assert!(!texts
        .iter()
        .any(|text| text == strings::FOOTER_SUSTAIN_BOTH_ACTIVE));

    // Pedal MIDI saja: tidak boleh menyebut Spasi.
    let mut harness = Harness::ready(1280.0, 720.0);
    harness.audio.borrow_mut().sustain_active = true;
    harness.audio.borrow_mut().midi_sustain_active = true;
    let output = harness.frame();
    let texts = output_texts(&output);
    assert!(texts
        .iter()
        .any(|text| text == strings::FOOTER_SUSTAIN_MIDI_ACTIVE));
    assert!(!texts.iter().any(|text| text.contains("Spasi")));
    assert!(!texts
        .iter()
        .any(|text| text == strings::FOOTER_SUSTAIN_ACTIVE));
    assert!(!texts
        .iter()
        .any(|text| text == strings::FOOTER_SUSTAIN_BOTH_ACTIVE));

    // Spasi dan pedal MIDI sekaligus.
    let mut harness = Harness::ready(1280.0, 720.0);
    harness.audio.borrow_mut().sustain_active = true;
    harness.audio.borrow_mut().midi_sustain_active = true;
    harness.frame_with(vec![space_event(true)]);
    let output = harness.frame();
    let texts = output_texts(&output);
    assert!(texts
        .iter()
        .any(|text| text == strings::FOOTER_SUSTAIN_BOTH_ACTIVE));
    assert!(strings::FOOTER_SUSTAIN_BOTH_ACTIVE.contains("Spasi"));
    assert!(strings::FOOTER_SUSTAIN_BOTH_ACTIVE.contains("pedal"));
    assert!(!texts
        .iter()
        .any(|text| text == strings::FOOTER_SUSTAIN_ACTIVE));
    assert!(!texts
        .iter()
        .any(|text| text == strings::FOOTER_SUSTAIN_MIDI_ACTIVE));
}

#[test]
fn ui_sends_volume_change_while_audio_is_loading() {
    let audio = SharedAudio {
        status: AudioStatus::Loading,
        ..SharedAudio::default()
    };
    let mut harness = Harness::new(1280.0, 720.0, SharedSettings::default(), audio);
    harness.frame();
    let settings_pos = harness
        .ctx
        .read_response(Id::unique(SETTINGS_BUTTON_ID))
        .expect("tombol Pengaturan")
        .rect
        .center();
    harness.click_at(settings_pos);
    harness.frame();
    assert!(harness.app.is_settings_open());
    harness.audio.borrow_mut().messages.clear();

    let volume_center = harness
        .ctx
        .read_response(Id::unique(VOLUME_SLIDER_ID))
        .expect("slider volume")
        .rect
        .center();
    harness.click_at(volume_center);
    let changed = harness.settings.borrow().sound.master_db;
    assert!(
        (changed + 30.0).abs() <= 1.0,
        "slider volume harus mengubah pengaturan: {changed}"
    );
    let messages = harness.audio.borrow().messages.clone();
    let sent_volume = messages.iter().any(
        |message| matches!(message, AudioMessage::SetMasterGainDb(db) if (db + 30.0).abs() <= 1.0),
    );
    assert!(
        sent_volume,
        "perubahan volume saat Memuat harus dikirim: {messages:?}"
    );
    assert!(!messages
        .iter()
        .any(|message| matches!(message, AudioMessage::NoteOn { .. })));
    let sent = harness.audio.borrow().messages.len();
    harness.frame();
    assert_eq!(
        harness.audio.borrow().messages.len(),
        sent,
        "nilai sama tidak dikirim ulang"
    );
}

#[test]
fn sustain_footer_strings_fit_1024() {
    let ctx = Context::default();
    let mut widths = Vec::new();
    let mut output = ctx.run_ui(RawInput::default(), |_ui| {
        ctx.fonts_mut(|fonts| {
            for text in [
                strings::FOOTER_HINT,
                strings::FOOTER_SUSTAIN_ACTIVE,
                strings::FOOTER_SUSTAIN_MIDI_ACTIVE,
                strings::FOOTER_SUSTAIN_BOTH_ACTIVE,
            ] {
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
}
