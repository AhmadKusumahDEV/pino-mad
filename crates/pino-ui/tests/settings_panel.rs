//! Test headless panel pengaturan: layout, kontrol, audio, pointer, fokus, reset.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use eframe::CreationContext;
use pino_core::settings::VelocityCurve as CoreCurve;
use pino_input::VelocityCurve as InputCurve;
use pino_ui::egui::{
    pos2, vec2, Context, Event, Id, Key, Modifiers, MouseWheelSource, MouseWheelUnit,
    PointerButton as EguiPointerButton, Pos2, RawInput, Rect, TouchDeviceId, TouchId, TouchPhase,
    Vec2,
};
use pino_ui::settings_panel::{
    format_percent, format_volume_db, map_velocity_curve, outside_press_closes,
    plain_escape_pressed, settings_panel_layout, slider_value_from_x, top_bar_buttons,
    CLOSE_BUTTON_ID, CURVE_HARD_ID, CURVE_LINEAR_ID, CURVE_SOFT_ID, KEY_LABELS_ID, NOTE_LABELS_ID,
    RESET_BUTTON_ID, RESET_CANCEL_ID, RESET_CONFIRM_ID, REVERB_SLIDER_ID, SETTINGS_BUTTON_ID,
    SETTINGS_CONTENT_TOP_PADDING, SETTINGS_PANEL_WIDTH, THEME_DARK_ID, THEME_LIGHT_ID,
    THEME_SYSTEM_ID, VELOCITY_SLIDER_ID, VOLUME_SLIDER_ID,
};
use pino_ui::theme::{contrast_ratio, Theme};
use pino_ui::{
    shell_layout, strings, AudioControl, AudioMessage, AudioStatus, InputController, InputEvent,
    KeyboardLayout, PinoApp, PointerButton, SettingsControl, SoundPreferences, ThemePreference,
    UiPreferences,
};

const TALL: (f32, f32) = (1280.0, 1400.0);

fn window_rect(width: f32, height: f32) -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(width, height))
}

#[derive(Clone, Debug, PartialEq)]
struct SharedSettings {
    prefs: UiPreferences,
    sound: SoundPreferences,
    read_only: bool,
    changes: usize,
    setter_calls: usize,
}

impl Default for SharedSettings {
    fn default() -> Self {
        Self {
            prefs: UiPreferences {
                onboarding_completed: true,
                ..UiPreferences::default()
            },
            sound: SoundPreferences::default(),
            read_only: false,
            changes: 0,
            setter_calls: 0,
        }
    }
}

struct FakeSettings(Rc<RefCell<SharedSettings>>);

impl FakeSettings {
    fn update<T: PartialEq>(
        &self,
        value: T,
        get: impl FnOnce(&SharedSettings) -> T,
        set: impl FnOnce(&mut SharedSettings, T),
    ) {
        let mut state = self.0.borrow_mut();
        state.setter_calls += 1;
        if get(&state) != value {
            set(&mut state, value);
            state.changes += 1;
        }
    }
}

impl SettingsControl for FakeSettings {
    fn preferences(&self) -> UiPreferences {
        self.0.borrow().prefs
    }

    fn sound(&self) -> SoundPreferences {
        self.0.borrow().sound
    }

    fn is_read_only(&self) -> bool {
        self.0.borrow().read_only
    }

    fn set_onboarding_completed(&mut self, completed: bool) {
        self.update(
            completed,
            |s| s.prefs.onboarding_completed,
            |s, v| s.prefs.onboarding_completed = v,
        );
    }

    fn set_theme(&mut self, theme: ThemePreference) {
        self.update(theme, |s| s.prefs.theme, |s, v| s.prefs.theme = v);
    }

    fn set_show_note_labels(&mut self, show: bool) {
        self.update(
            show,
            |s| s.prefs.show_note_labels,
            |s, v| s.prefs.show_note_labels = v,
        );
    }

    fn set_show_key_labels(&mut self, show: bool) {
        self.update(
            show,
            |s| s.prefs.show_key_labels,
            |s, v| s.prefs.show_key_labels = v,
        );
    }

    fn set_master_db(&mut self, db: f32) {
        self.update(db, |s| s.sound.master_db, |s, v| s.sound.master_db = v);
    }

    fn set_reverb(&mut self, mix: f32) {
        self.update(mix, |s| s.sound.reverb, |s, v| s.sound.reverb = v);
    }

    fn set_velocity_curve(&mut self, curve: CoreCurve) {
        self.update(
            curve,
            |s| s.sound.velocity_curve,
            |s, v| s.sound.velocity_curve = v,
        );
    }

    fn set_computer_velocity(&mut self, velocity: f32) {
        self.update(
            velocity,
            |s| s.sound.computer_velocity,
            |s, v| s.sound.computer_velocity = v,
        );
    }

    fn reset_preferences(&mut self) {
        let mut state = self.0.borrow_mut();
        state.setter_calls += 1;
        let before = (state.sound, state.prefs.theme);
        state.sound = SoundPreferences::default();
        state.prefs.theme = ThemePreference::System;
        if (state.sound, state.prefs.theme) != before {
            state.changes += 1;
        }
    }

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

    fn tall(settings: SharedSettings, audio: SharedAudio) -> Self {
        Self::new(TALL.0, TALL.1, settings, audio)
    }

    fn frame_with(&mut self, events: Vec<Event>) -> pino_ui::egui::FullOutput {
        self.time += 1.0 / 60.0;
        let input = RawInput {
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

    fn rect_of(&self, id: &str) -> Rect {
        self.ctx
            .read_response(Id::unique(id))
            .unwrap_or_else(|| panic!("widget {id} tidak ditemukan"))
            .rect
    }

    fn click_at(&mut self, pos: Pos2) {
        self.frame_with(vec![
            Event::PointerMoved(pos),
            pointer_button(pos, EguiPointerButton::Primary, true),
        ]);
        self.frame_with(vec![pointer_button(pos, EguiPointerButton::Primary, false)]);
    }

    fn click_id(&mut self, id: &str) {
        let pos = self.rect_of(id).center();
        self.click_at(pos);
    }

    fn open_panel(&mut self) {
        self.frame();
        let button = self.rect_of(SETTINGS_BUTTON_ID);
        self.click_at(button.center());
        self.frame();
        assert!(self.app.is_settings_open(), "panel harus terbuka");
    }

    fn messages(&self) -> Vec<AudioMessage> {
        self.audio.borrow().messages.clone()
    }

    fn clear_messages(&self) {
        self.audio.borrow_mut().messages.clear();
    }

    fn key(&mut self, key: Key, physical: Option<Key>, pressed: bool) {
        self.frame_with(vec![Event::Key {
            key,
            physical_key: physical,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
    }

    fn note_key_down(&mut self) {
        self.key(Key::Z, Some(Key::Z), true);
    }

    fn note_key_up(&mut self) {
        self.key(Key::Z, Some(Key::Z), false);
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

fn note(value: u8) -> pino_core::NoteId {
    pino_core::NoteId::new(value).expect("midi valid")
}

#[test]
fn panel_layout_is_right_sheet_and_full_overlay_when_narrow() {
    for (width, height) in [(1024.0, 640.0), (1280.0, 720.0), (1440.0, 900.0)] {
        let window = window_rect(width, height);
        let shell = shell_layout(window);
        let layout = settings_panel_layout(window, shell.top_bar);
        assert!(!layout.full_overlay);
        assert!((layout.panel.width() - SETTINGS_PANEL_WIDTH).abs() < 0.01);
        assert!((layout.panel.right() - window.right()).abs() < 0.01);
        assert!((layout.panel.bottom() - window.bottom()).abs() < 0.01);
        assert!((layout.panel.top() - shell.top_bar.bottom()).abs() < 0.01);
        assert!((layout.backdrop.top() - shell.top_bar.bottom()).abs() < 0.01);
        assert_eq!(layout.backdrop.right(), window.right());
        assert!(layout.header.contains_rect(layout.close_button));
        assert!(layout.panel.contains_rect(layout.content));
        assert!(layout.content.width() > 280.0);
        assert!(layout.content.height() > 400.0);
        assert!(layout.close_button.width() >= 24.0);
    }
    for (width, height) in [(400.0, 640.0), (360.0, 520.0), (320.0, 480.0)] {
        let window = window_rect(width, height);
        let shell = shell_layout(window);
        let layout = settings_panel_layout(window, shell.top_bar);
        assert!(layout.full_overlay, "window {width} harus overlay penuh");
        assert_eq!(layout.panel, window);
        assert_eq!(layout.backdrop, window);
        assert!(layout.panel.contains_rect(layout.close_button));
        assert!(layout.panel.contains_rect(layout.content));
        assert!(layout.content.width() > 0.0);
        assert!(layout.content.height() > 0.0);
    }
}

#[test]
fn top_bar_settings_button_matches_help_style_and_layout() {
    let window = window_rect(1280.0, 720.0);
    let shell = shell_layout(window);
    let buttons = top_bar_buttons(shell.top_bar, 1000.0);
    assert_eq!(buttons.settings.height(), buttons.help.height());
    assert!(buttons.settings.right() < buttons.help.left());
    assert!(shell.top_bar.contains_rect(buttons.settings));
    assert!(shell.top_bar.contains_rect(buttons.help));
    assert_eq!(strings::SETTINGS_BUTTON, "Pengaturan");
    assert_eq!(strings::HELP_BUTTON, "Bantuan");
    // Panel tidak pernah menutupi tombol Pengaturan pada layout sheet normal.
    let panel = settings_panel_layout(window, shell.top_bar);
    assert!(!panel.panel.intersects(buttons.settings));
    assert!(!panel.backdrop.intersects(buttons.settings));
}

#[test]
fn value_formatting_and_slider_mapping() {
    assert_eq!(format_volume_db(-60.0), "Bisu");
    assert_eq!(format_volume_db(-59.7), "Bisu");
    assert_eq!(format_volume_db(-6.0), "-6 dB");
    assert_eq!(format_volume_db(0.0), "0 dB");
    assert_eq!(format_volume_db(f32::NAN), "-6 dB");
    assert_eq!(format_percent(0.18), "18%");
    assert_eq!(format_percent(0.0), "0%");
    assert_eq!(format_percent(1.0), "100%");
    assert_eq!(format_percent(0.72), "72%");
    assert_eq!(format_percent(f32::NAN), "0%");
    assert_eq!(map_velocity_curve(CoreCurve::Soft), InputCurve::Soft);
    assert_eq!(map_velocity_curve(CoreCurve::Linear), InputCurve::Linear);
    assert_eq!(map_velocity_curve(CoreCurve::Hard), InputCurve::Hard);

    let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(200.0, 26.0));
    assert_eq!(
        slider_value_from_x(rect, rect.left(), -60.0, 0.0, 1.0),
        -60.0
    );
    assert_eq!(
        slider_value_from_x(rect, rect.right(), -60.0, 0.0, 1.0),
        0.0
    );
    let mid = slider_value_from_x(rect, rect.center().x, -60.0, 0.0, 1.0);
    assert!((mid + 30.0).abs() <= 1.0, "mid {mid}");
    assert_eq!(
        slider_value_from_x(rect, rect.center().x, 0.1, 1.0, 0.01),
        0.55
    );
}

#[test]
fn velocity_curve_and_press_strength_drive_input_controller() {
    let layout = KeyboardLayout::from_area(window_rect(1400.0, 300.0));
    let center = layout.key(note(60)).unwrap().rect.center();
    let cases = [
        (CoreCurve::Soft, 0.5, InputCurve::Soft.to_midi(0.5)),
        (CoreCurve::Linear, 0.72, InputCurve::Linear.to_midi(0.72)),
        (CoreCurve::Hard, 1.0, InputCurve::Hard.to_midi(1.0)),
    ];
    for (core, strength, expected_velocity) in cases {
        let mut input = InputController::new();
        input.set_velocity_curve(map_velocity_curve(core));
        input.set_computer_velocity(strength);
        let messages = input.handle(
            InputEvent::PointerDown {
                id: 0,
                button: PointerButton::Primary,
                pos: center,
            },
            &layout,
            true,
        );
        assert_eq!(
            messages,
            vec![AudioMessage::NoteOn {
                note: note(60),
                velocity: expected_velocity
            }]
        );
    }
}

#[test]
fn each_panel_control_changes_settings_once_and_same_value_is_ignored() {
    let mut harness = Harness::tall(SharedSettings::default(), SharedAudio::default());
    harness.open_panel();
    harness.clear_messages();
    assert_eq!(harness.settings.borrow().changes, 0);

    // Volume: tekan di tengah mengubah -6 dB ke -30 dB sekali.
    let volume = harness.rect_of(VOLUME_SLIDER_ID);
    let pos = volume.center();
    harness.frame_with(vec![
        Event::PointerMoved(pos),
        pointer_button(pos, EguiPointerButton::Primary, true),
    ]);
    assert_eq!(harness.settings.borrow().changes, 1);
    assert!((harness.settings.borrow().sound.master_db + 30.0).abs() <= 1.0);
    harness.frame_with(vec![pointer_button(pos, EguiPointerButton::Primary, false)]);
    assert_eq!(
        harness.settings.borrow().changes,
        1,
        "release tidak boleh mengubah lagi"
    );
    let sent: Vec<_> = harness.messages();
    assert_eq!(
        sent,
        vec![AudioMessage::SetMasterGainDb(
            harness.settings.borrow().sound.master_db
        )]
    );

    // Nilai sama: klik di posisi sama tidak menandai kotor / mengirim perintah.
    harness.clear_messages();
    harness.click_at(pos);
    assert_eq!(harness.settings.borrow().changes, 1);
    assert!(
        harness.messages().is_empty(),
        "nilai sama tidak boleh mengirim audio"
    );

    // Reverb.
    let reverb = harness.rect_of(REVERB_SLIDER_ID);
    harness.click_at(reverb.center());
    assert_eq!(harness.settings.borrow().changes, 2);
    assert!((harness.settings.borrow().sound.reverb - 0.5).abs() < 0.02);
    assert!(harness.messages().contains(&AudioMessage::SetReverbMix(
        harness.settings.borrow().sound.reverb
    )));

    // Kekuatan tekan.
    let velocity = harness.rect_of(VELOCITY_SLIDER_ID);
    harness.click_at(pos2(velocity.right() - 2.0, velocity.center().y));
    assert_eq!(harness.settings.borrow().changes, 3);
    assert!((harness.settings.borrow().sound.computer_velocity - 1.0).abs() < 0.02);

    // Kurva velocity: pilih Soft sekali, klik Soft lagi tidak mengubah.
    harness.click_id(CURVE_SOFT_ID);
    assert_eq!(harness.settings.borrow().changes, 4);
    assert_eq!(
        harness.settings.borrow().sound.velocity_curve,
        CoreCurve::Soft
    );
    harness.click_id(CURVE_SOFT_ID);
    assert_eq!(harness.settings.borrow().changes, 4);
    harness.click_id(CURVE_HARD_ID);
    assert_eq!(harness.settings.borrow().changes, 5);
    assert_eq!(
        harness.settings.borrow().sound.velocity_curve,
        CoreCurve::Hard
    );
    harness.click_id(CURVE_LINEAR_ID);
    assert_eq!(harness.settings.borrow().changes, 6);

    // Tema: pilih Gelap sekali, klik Gelap lagi tidak mengubah.
    harness.click_id(THEME_DARK_ID);
    assert_eq!(harness.settings.borrow().changes, 7);
    assert_eq!(harness.settings.borrow().prefs.theme, ThemePreference::Dark);
    harness.click_id(THEME_DARK_ID);
    assert_eq!(harness.settings.borrow().changes, 7);
    harness.click_id(THEME_LIGHT_ID);
    assert_eq!(harness.settings.borrow().changes, 8);
    harness.click_id(THEME_SYSTEM_ID);
    assert_eq!(harness.settings.borrow().changes, 9);

    // Label nada dan label tombol.
    harness.click_id(NOTE_LABELS_ID);
    assert!(!harness.settings.borrow().prefs.show_note_labels);
    assert_eq!(harness.settings.borrow().changes, 10);
    harness.click_id(KEY_LABELS_ID);
    assert!(!harness.settings.borrow().prefs.show_key_labels);
    assert_eq!(harness.settings.borrow().changes, 11);
}

#[test]
fn reset_panel_is_two_step_and_preserves_labels_and_onboarding() {
    let state = SharedSettings {
        prefs: UiPreferences {
            theme: ThemePreference::Dark,
            show_note_labels: false,
            onboarding_completed: true,
            ..UiPreferences::default()
        },
        sound: SoundPreferences {
            master_db: -20.0,
            reverb: 0.7,
            velocity_curve: CoreCurve::Hard,
            computer_velocity: 0.4,
        },
        ..SharedSettings::default()
    };
    let mut harness = Harness::tall(state, SharedAudio::default());
    harness.open_panel();
    harness.clear_messages();
    let changes_before = harness.settings.borrow().changes;

    harness.click_id(RESET_BUTTON_ID);
    harness.frame();
    assert_eq!(
        harness.settings.borrow().changes,
        changes_before,
        "klik pertama hanya meminta konfirmasi"
    );
    assert!(harness.rect_of(RESET_CONFIRM_ID).width() > 0.0);
    harness.click_id(RESET_CONFIRM_ID);
    harness.frame();
    assert_eq!(harness.settings.borrow().changes, changes_before + 1);
    let after = harness.settings.borrow().clone();
    assert_eq!(after.sound, SoundPreferences::default());
    assert_eq!(after.prefs.theme, ThemePreference::System);
    assert!(!after.prefs.show_note_labels, "label tidak di-reset");
    assert!(after.prefs.show_key_labels);
    assert!(
        after.prefs.onboarding_completed,
        "onboarding tidak muncul lagi karena reset"
    );
    assert!(harness.messages().contains(&AudioMessage::SetMasterGainDb(
        SoundPreferences::default().master_db
    )));
    assert!(harness.messages().contains(&AudioMessage::SetReverbMix(
        SoundPreferences::default().reverb
    )));

    // Batal tidak mengubah apa pun.
    harness.click_id(THEME_LIGHT_ID);
    let changes = harness.settings.borrow().changes;
    harness.click_id(RESET_BUTTON_ID);
    harness.frame();
    harness.click_id(RESET_CANCEL_ID);
    harness.frame();
    assert_eq!(harness.settings.borrow().changes, changes);
    assert_eq!(
        harness.settings.borrow().prefs.theme,
        ThemePreference::Light
    );
    assert!(harness.settings.borrow().prefs.onboarding_completed);
}

#[test]
fn read_only_panel_controls_still_work_and_show_note() {
    let state = SharedSettings {
        read_only: true,
        ..SharedSettings::default()
    };
    let mut harness = Harness::tall(state, SharedAudio::default());
    harness.open_panel();
    harness.click_id(THEME_DARK_ID);
    harness.click_id(CURVE_SOFT_ID);
    let volume = harness.rect_of(VOLUME_SLIDER_ID);
    harness.click_at(volume.center());
    assert_eq!(harness.settings.borrow().prefs.theme, ThemePreference::Dark);
    assert_eq!(
        harness.settings.borrow().sound.velocity_curve,
        CoreCurve::Soft
    );
    assert!(harness.settings.borrow().sound.master_db > -60.0);
    assert_eq!(harness.settings.borrow().changes, 3);
    let output = harness.frame_with(Vec::new());
    let texts = output_texts(&output);
    assert!(
        texts
            .iter()
            .any(|text| text == strings::SETTINGS_READ_ONLY_NOTE),
        "panel harus menampilkan keterangan read-only: {texts:?}"
    );
}

fn output_texts(output: &pino_ui::egui::FullOutput) -> Vec<String> {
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
fn startup_applies_volume_reverb_and_velocity_before_first_note() {
    let state = SharedSettings {
        sound: SoundPreferences {
            master_db: -18.0,
            reverb: 0.4,
            velocity_curve: CoreCurve::Soft,
            computer_velocity: 0.5,
        },
        ..SharedSettings::default()
    };
    let mut harness = Harness::tall(state, SharedAudio::default());
    harness.frame_with(vec![Event::Key {
        key: Key::Z,
        physical_key: Some(Key::Z),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    let messages = harness.messages();
    let expected_velocity = InputCurve::Soft.to_midi(0.5);
    assert_eq!(
        messages,
        vec![
            AudioMessage::SetMasterGainDb(-18.0),
            AudioMessage::SetReverbMix(0.4),
            AudioMessage::Sustain(false),
            AudioMessage::NoteOn {
                note: note(60),
                velocity: expected_velocity
            },
        ]
    );
    harness.clear_messages();
    harness.frame();
    assert!(
        harness.messages().is_empty(),
        "tidak boleh mengirim ulang saat idle"
    );
}

#[test]
fn pending_note_during_loading_is_sent_after_volume_and_reverb_when_ready() {
    let state = SharedSettings {
        sound: SoundPreferences {
            master_db: -12.0,
            reverb: 0.25,
            ..SoundPreferences::default()
        },
        ..SharedSettings::default()
    };
    let audio = SharedAudio {
        status: AudioStatus::Loading,
        ..SharedAudio::default()
    };
    let mut harness = Harness::tall(state, audio);
    harness.frame();
    assert!(harness.messages().is_empty());
    harness.note_key_down();
    assert!(
        harness.messages().is_empty(),
        "nada harus tertunda selama Memuat"
    );
    harness.audio.borrow_mut().status = AudioStatus::Ready;
    harness.frame();
    assert_eq!(
        harness.messages(),
        vec![
            AudioMessage::SetMasterGainDb(-12.0),
            AudioMessage::SetReverbMix(0.25),
            AudioMessage::Sustain(false),
            AudioMessage::NoteOn {
                note: note(60),
                velocity: 92
            },
        ]
    );

    // Retry/ready ulang harus menerapkan ulang volume dan reverb sebelum nada tertunda.
    harness.note_key_up();
    harness.clear_messages();
    harness.audio.borrow_mut().status = AudioStatus::Failed("speaker dicabut".into());
    harness.frame();
    harness.audio.borrow_mut().status = AudioStatus::Loading;
    harness.frame();
    harness.clear_messages();
    harness.note_key_down();
    assert!(harness.messages().is_empty());
    harness.audio.borrow_mut().status = AudioStatus::Ready;
    harness.frame();
    let messages = harness.messages();
    assert!(matches!(
        messages.first(),
        Some(AudioMessage::SetMasterGainDb(-12.0))
    ));
    assert!(matches!(
        messages.get(1),
        Some(AudioMessage::SetReverbMix(0.25))
    ));
    assert!(matches!(
        messages.get(2),
        Some(AudioMessage::Sustain(false))
    ));
    assert!(
        matches!(messages.get(3), Some(AudioMessage::NoteOn { note: n, .. }) if *n == note(60))
    );
}

#[test]
fn opening_panel_pointer_filtering_close_and_reclick() {
    let mut harness = Harness::new(
        1280.0,
        720.0,
        SharedSettings::default(),
        SharedAudio::default(),
    );
    harness.open_panel();
    harness.clear_messages();

    let window = window_rect(1280.0, 720.0);
    let shell = shell_layout(window);
    let layout = settings_panel_layout(window, shell.top_bar);
    let keyboard = KeyboardLayout::from_area(shell.keyboard_band);
    let right_key = keyboard.keys().last().unwrap();
    let left_key = keyboard.keys()[0];
    assert!(layout.panel.contains(right_key.rect.center()));

    // Klik di panel yang menutupi tuts tidak membunyikan nada.
    harness.click_at(right_key.rect.center());
    assert!(harness.app.is_settings_open());
    assert!(
        !harness
            .messages()
            .iter()
            .any(|m| matches!(m, AudioMessage::NoteOn { .. })),
        "klik di panel tidak boleh membunyikan nada"
    );

    // Klik di luar panel pada tuts menutup panel tanpa nada, lalu tuts langsung bisa diklik.
    harness.click_at(left_key.rect.center());
    assert!(!harness.app.is_settings_open());
    assert!(
        !harness
            .messages()
            .iter()
            .any(|m| matches!(m, AudioMessage::NoteOn { .. })),
        "klik penutup panel tidak boleh membunyikan nada"
    );
    harness.clear_messages();
    harness.click_at(left_key.rect.center());
    assert!(
        harness
            .messages()
            .iter()
            .any(|m| matches!(m, AudioMessage::NoteOn { note: n, .. } if *n == left_key.note)),
        "setelah panel tertutup tuts harus bisa diklik lagi"
    );

    // Drag slider lalu lepas di luar panel tidak menutup panel.
    harness.open_panel();
    harness.clear_messages();
    let volume = harness.rect_of(VOLUME_SLIDER_ID);
    let start = volume.center();
    let outside = left_key.rect.center();
    harness.frame_with(vec![
        Event::PointerMoved(start),
        pointer_button(start, EguiPointerButton::Primary, true),
    ]);
    harness.frame_with(vec![Event::PointerMoved(outside)]);
    harness.frame_with(vec![pointer_button(
        outside,
        EguiPointerButton::Primary,
        false,
    )]);
    assert!(
        harness.app.is_settings_open(),
        "release di luar panel tidak boleh menutup"
    );
    assert!(harness
        .messages()
        .iter()
        .any(|m| matches!(m, AudioMessage::SetMasterGainDb(_))));
    assert!(!harness
        .messages()
        .iter()
        .any(|m| matches!(m, AudioMessage::NoteOn { .. })));

    // Scroll di panel tidak membunyikan nada.
    let before = harness.settings.borrow().changes;
    harness.frame_with(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, -120.0),
        phase: TouchPhase::Move,
        source: MouseWheelSource::Unknown,
        modifiers: Modifiers::NONE,
    }]);
    assert!(!harness
        .messages()
        .iter()
        .any(|m| matches!(m, AudioMessage::NoteOn { .. })));
    let _ = before;

    // Tutup lewat tombol Pengaturan lagi.
    harness.frame();
    let button = harness.rect_of(SETTINGS_BUTTON_ID);
    harness.click_at(button.center());
    assert!(!harness.app.is_settings_open());
}

#[test]
fn panel_open_releases_notes_and_z_u_still_plays_until_tab_focuses_control() {
    let mut harness = Harness::new(
        1280.0,
        720.0,
        SharedSettings::default(),
        SharedAudio::default(),
    );
    harness.frame();
    harness.clear_messages();
    harness.note_key_down();
    assert!(harness
        .messages()
        .iter()
        .any(|m| matches!(m, AudioMessage::NoteOn { note: n, .. } if *n == note(60))));
    let button = harness.rect_of(SETTINGS_BUTTON_ID);
    harness.click_at(button.center());
    assert!(harness.app.is_settings_open());
    assert!(harness
        .messages()
        .contains(&AudioMessage::NoteOff { note: note(60) }));
    assert!(harness.messages().contains(&AudioMessage::AllNotesOff));
    harness.clear_messages();
    harness.note_key_up();
    assert!(harness.messages().is_empty());

    // Z-U tetap berbunyi saat panel terbuka (tanpa kontrol terfokus).
    harness.clear_messages();
    harness.note_key_down();
    assert!(harness
        .messages()
        .iter()
        .any(|m| matches!(m, AudioMessage::NoteOn { note: n, .. } if *n == note(60))));
    harness.note_key_up();

    // Klik kontrol dengan mouse tidak menahan fokus; Z-U langsung bisa dimainkan.
    harness.click_id(THEME_LIGHT_ID);
    let focused = harness.ctx.memory(|m| m.focused());
    assert!(
        focused.is_none(),
        "kontrol tidak boleh menahan fokus setelah mouse: {focused:?}"
    );
    harness.clear_messages();
    harness.note_key_down();
    assert!(harness
        .messages()
        .iter()
        .any(|m| matches!(m, AudioMessage::NoteOn { .. })));
    harness.note_key_up();

    // Tab memfokuskan kontrol panel: Z-U harus diam.
    let tab_event = |pressed: bool| Event::Key {
        key: Key::Tab,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    harness.frame_with(vec![tab_event(true)]);
    harness.frame_with(vec![tab_event(false)]);
    let focused = harness
        .ctx
        .memory(|m| m.focused())
        .expect("Tab harus memfokuskan kontrol");
    let panel_ids = [
        CLOSE_BUTTON_ID,
        VOLUME_SLIDER_ID,
        REVERB_SLIDER_ID,
        CURVE_SOFT_ID,
        CURVE_LINEAR_ID,
        CURVE_HARD_ID,
        VELOCITY_SLIDER_ID,
        THEME_SYSTEM_ID,
        THEME_LIGHT_ID,
        THEME_DARK_ID,
        NOTE_LABELS_ID,
        KEY_LABELS_ID,
        RESET_BUTTON_ID,
    ];
    assert!(
        panel_ids.iter().any(|id| Id::unique(*id) == focused),
        "fokus Tab harus pada kontrol panel: {focused:?}"
    );
    harness.clear_messages();
    harness.note_key_down();
    assert!(
        !harness
            .messages()
            .iter()
            .any(|m| matches!(m, AudioMessage::NoteOn { .. })),
        "fokus Tab pada kontrol harus memblokir Z-U"
    );
    harness.note_key_up();

    // Menutup panel lewat X menghapus fokus panel dan tuts langsung bisa diklik.
    harness.click_id(CLOSE_BUTTON_ID);
    assert!(!harness.app.is_settings_open());
    assert!(harness.ctx.memory(|m| m.focused()).is_none());
    let keyboard =
        KeyboardLayout::from_area(shell_layout(window_rect(1280.0, 720.0)).keyboard_band);
    let c4 = keyboard.keys()[0].rect.center();
    harness.clear_messages();
    harness.click_at(c4);
    assert!(harness
        .messages()
        .iter()
        .any(|m| matches!(m, AudioMessage::NoteOn { note: n, .. } if *n == note(60))));
}

#[test]
fn theme_change_applies_while_panel_open() {
    let mut harness = Harness::tall(SharedSettings::default(), SharedAudio::default());
    harness.open_panel();
    harness.click_id(THEME_LIGHT_ID);
    harness.frame();
    assert_eq!(
        harness.settings.borrow().prefs.theme,
        ThemePreference::Light
    );
    assert_eq!(harness.ctx.theme(), pino_ui::egui::Theme::Light);
    harness.click_id(THEME_DARK_ID);
    harness.frame();
    assert_eq!(harness.ctx.theme(), pino_ui::egui::Theme::Dark);
}

#[test]
fn escape_closes_panel_without_closing_onboarding() {
    let state = SharedSettings {
        prefs: UiPreferences {
            onboarding_completed: false,
            ..UiPreferences::default()
        },
        ..SharedSettings::default()
    };
    let mut harness = Harness::tall(state, SharedAudio::default());
    harness.open_panel();
    assert!(!harness.settings.borrow().prefs.onboarding_completed);
    let escape = |pressed: bool| Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    harness.frame_with(vec![escape(true)]);
    assert!(!harness.app.is_settings_open(), "Escape menutup panel");
    assert!(
        !harness.settings.borrow().prefs.onboarding_completed,
        "Escape pertama tidak boleh sekaligus menutup onboarding"
    );
    harness.frame_with(vec![escape(false)]);
}

#[test]
fn double_escape_releases_notes_after_panel_closes() {
    let mut harness = Harness::tall(SharedSettings::default(), SharedAudio::default());
    harness.open_panel();
    harness.clear_messages();
    harness.note_key_down();
    assert!(harness
        .messages()
        .iter()
        .any(|m| matches!(m, AudioMessage::NoteOn { .. })));
    harness.clear_messages();

    let escape = |pressed: bool| Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    harness.frame_with(vec![escape(true)]);
    assert!(!harness.app.is_settings_open(), "Escape menutup panel");
    harness.frame_with(vec![escape(false)]);
    assert!(harness
        .messages()
        .iter()
        .all(|m| !matches!(m, AudioMessage::NoteOff { .. } | AudioMessage::AllNotesOff)));

    harness.frame_with(vec![escape(true)]);
    assert!(harness
        .messages()
        .contains(&AudioMessage::NoteOff { note: note(60) }));
    assert!(harness.messages().contains(&AudioMessage::AllNotesOff));
    harness.frame_with(vec![escape(false)]);
    harness.note_key_up();
}

#[test]
fn escape_while_control_focused_and_panel_close_clears_focus() {
    let mut harness = Harness::tall(SharedSettings::default(), SharedAudio::default());
    harness.open_panel();
    let tab_event = |pressed: bool| Event::Key {
        key: Key::Tab,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    harness.frame_with(vec![tab_event(true)]);
    harness.frame_with(vec![tab_event(false)]);
    assert!(harness.ctx.memory(|m| m.focused()).is_some());
    let escape = |pressed: bool| Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    harness.frame_with(vec![escape(true)]);
    harness.frame_with(vec![escape(false)]);
    assert!(!harness.app.is_settings_open());
    assert!(harness.ctx.memory(|m| m.focused()).is_none());
}

#[test]
fn touch_on_key_released_cleanly_when_panel_opens() {
    let mut harness = Harness::new(
        1280.0,
        720.0,
        SharedSettings::default(),
        SharedAudio::default(),
    );
    harness.frame();
    harness.clear_messages();
    let window = window_rect(1280.0, 720.0);
    let shell = shell_layout(window);
    let layout = KeyboardLayout::from_area(shell.keyboard_band);
    let c4 = layout.keys()[0].rect.center();
    let touch = |phase: TouchPhase| Event::Touch {
        device_id: TouchDeviceId(0),
        id: TouchId(0),
        phase,
        pos: c4,
        force: None,
    };
    harness.frame_with(vec![touch(TouchPhase::Start)]);
    assert!(harness
        .messages()
        .iter()
        .any(|m| matches!(m, AudioMessage::NoteOn { .. })));
    let button = harness.rect_of(SETTINGS_BUTTON_ID);
    harness.click_at(button.center());
    assert!(harness.app.is_settings_open());
    assert!(harness.messages().contains(&AudioMessage::AllNotesOff));
    harness.clear_messages();
    harness.frame_with(vec![touch(TouchPhase::End)]);
    assert!(
        harness.messages().is_empty(),
        "lepas touch tidak boleh menggantung atau retrigger"
    );
}

#[test]
fn panel_text_and_contrast_fit_both_themes() {
    for theme in [Theme::dark(), Theme::light()] {
        for bg in [
            theme.panel_bg,
            theme.panel_section_bg,
            theme.control_bg,
            theme.control_active_bg,
            theme.control_hover_bg,
        ] {
            assert!(contrast_ratio(theme.text_primary, bg) >= 4.5);
            assert!(contrast_ratio(theme.text_secondary, bg) >= 4.5);
            assert!(contrast_ratio(theme.control_border, bg) >= 3.0);
        }
        assert!(contrast_ratio(theme.accent, theme.panel_section_bg) >= 4.5);
    }

    let ctx = Context::default();
    let mut widths = Vec::new();
    let mut heights = Vec::new();
    let mut output = ctx.run_ui(RawInput::default(), |_ui| {
        ctx.fonts_mut(|fonts| {
            for text in [
                strings::SETTINGS_VOLUME_LABEL,
                strings::SETTINGS_REVERB_LABEL,
                strings::SETTINGS_PRESS_STRENGTH_LABEL,
                strings::SETTINGS_CURVE_LABEL,
                strings::SETTINGS_CURVE_SOFT,
                strings::SETTINGS_CURVE_LINEAR,
                strings::SETTINGS_CURVE_HARD,
                strings::SETTINGS_THEME_LABEL,
                strings::SETTINGS_THEME_SYSTEM,
                strings::SETTINGS_THEME_LIGHT,
                strings::SETTINGS_THEME_DARK,
            ] {
                let galley = fonts.layout_no_wrap(
                    text.to_owned(),
                    pino_ui::egui::FontId::proportional(13.5),
                    pino_ui::egui::Color32::WHITE,
                );
                widths.push(galley.size().x);
            }
            for text in [
                strings::SETTINGS_CURVE_SOFT_DESC,
                strings::SETTINGS_CURVE_LINEAR_DESC,
                strings::SETTINGS_CURVE_HARD_DESC,
                strings::SETTINGS_PRESS_STRENGTH_DESC,
                strings::SETTINGS_RESET_CONFIRM,
                strings::SETTINGS_READ_ONLY_NOTE,
                strings::SETTINGS_SAMPLE_NAME,
                strings::SETTINGS_SAMPLE_CREDIT,
                strings::SETTINGS_SAMPLE_SOURCE,
            ] {
                let galley = fonts.layout(
                    text.to_owned(),
                    pino_ui::egui::FontId::proportional(12.0),
                    pino_ui::egui::Color32::WHITE,
                    246.0,
                );
                heights.push(galley.size().y);
                assert!(galley.size().x <= 246.5, "teks terpotong: {text}");
            }
        });
    });
    output.textures_delta.clear();
    for width in widths {
        assert!(width <= 246.0, "label kontrol terlalu lebar: {width}");
    }
    for height in heights {
        assert!(height > 0.0);
    }
}

#[test]
fn settings_panel_stays_clickable_through_scroll_at_1024x640() {
    let mut harness = Harness::new(
        1024.0,
        640.0,
        SharedSettings::default(),
        SharedAudio::default(),
    );
    harness.open_panel();
    harness.frame();
    let window = window_rect(1024.0, 640.0);
    let shell = shell_layout(window);
    let layout = settings_panel_layout(window, shell.top_bar);
    let reset_before = harness.rect_of(RESET_BUTTON_ID);
    assert!(
        reset_before.top() > layout.content.bottom(),
        "reset harus di bawah viewport dan dapat di-scroll"
    );
    // Scroll ke bawah di area panel sampai reset terlihat.
    for _ in 0..8 {
        harness.frame_with(vec![
            Event::PointerMoved(layout.content.center()),
            Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(0.0, -160.0),
                phase: TouchPhase::Move,
                source: MouseWheelSource::Unknown,
                modifiers: Modifiers::NONE,
            },
        ]);
    }
    let reset_after = harness.rect_of(RESET_BUTTON_ID);
    assert!(reset_after.top() >= layout.content.top());
    assert!(
        reset_after.bottom() <= layout.content.bottom() + 1.0,
        "reset harus terjangkau setelah scroll: {:?} vs {:?}",
        reset_after,
        layout.content
    );
    harness.click_at(reset_after.center());
    harness.frame();
    assert!(harness.rect_of(RESET_CONFIRM_ID).width() > 0.0);
}

#[test]
fn panel_shows_value_texts_including_bisu_db_and_percent() {
    let state = SharedSettings {
        sound: SoundPreferences {
            master_db: -60.0,
            reverb: 0.18,
            computer_velocity: 0.72,
            ..SoundPreferences::default()
        },
        ..SharedSettings::default()
    };
    let mut harness = Harness::tall(state, SharedAudio::default());
    harness.open_panel();
    let output = harness.frame_with(Vec::new());
    let texts = output_texts(&output);
    for expected in [
        "Bisu",
        "18%",
        "72%",
        strings::SETTINGS_GROUP_SOUND,
        strings::SETTINGS_GROUP_APPEARANCE,
        strings::SETTINGS_GROUP_ABOUT,
        strings::SETTINGS_CURVE_SOFT,
        strings::SETTINGS_CURVE_LINEAR,
        strings::SETTINGS_CURVE_HARD,
        strings::SETTINGS_THEME_SYSTEM,
        strings::SETTINGS_THEME_LIGHT,
        strings::SETTINGS_THEME_DARK,
        strings::SETTINGS_RESET_BUTTON,
        strings::SETTINGS_SAMPLE_NAME,
        strings::SETTINGS_SAMPLE_CREDIT,
        strings::SETTINGS_SAMPLE_SOURCE,
    ] {
        assert!(
            texts.iter().any(|text| text == expected),
            "teks hilang: {expected}"
        );
    }
    let volume = harness.rect_of(VOLUME_SLIDER_ID);
    harness.click_at(pos2(volume.right() - 2.0, volume.center().y));
    let output = harness.frame_with(Vec::new());
    let texts = output_texts(&output);
    assert!(
        texts.iter().any(|text| text == "0 dB"),
        "nilai dB harus terbaca: {texts:?}"
    );
}

#[test]
fn retry_button_reapplies_volume_and_reverb_before_pending_note() {
    let state = SharedSettings {
        sound: SoundPreferences {
            master_db: -15.0,
            reverb: 0.3,
            ..SoundPreferences::default()
        },
        ..SharedSettings::default()
    };
    let audio = SharedAudio {
        status: AudioStatus::Failed("speaker dicabut".into()),
        ..SharedAudio::default()
    };
    let mut harness = Harness::tall(state, audio);
    harness.frame();
    let retry_id = harness
        .ctx
        .viewport_id()
        .root_ui_id()
        .with("pino-audio-retry");
    let retry = harness
        .ctx
        .read_response(retry_id)
        .expect("tombol Coba lagi harus ada")
        .rect;
    harness.click_at(retry.center());
    assert_eq!(harness.audio.borrow().retries, 1);
    assert_eq!(harness.audio.borrow().status, AudioStatus::Loading);
    harness.clear_messages();
    harness.note_key_down();
    assert!(harness.messages().is_empty());
    harness.audio.borrow_mut().status = AudioStatus::Ready;
    harness.frame();
    assert_eq!(
        harness.messages(),
        vec![
            AudioMessage::SetMasterGainDb(-15.0),
            AudioMessage::SetReverbMix(0.3),
            AudioMessage::Sustain(false),
            AudioMessage::NoteOn {
                note: note(60),
                velocity: 92
            },
        ]
    );
}

#[test]
fn panel_idle_does_not_request_continuous_repaint() {
    let mut harness = Harness::tall(SharedSettings::default(), SharedAudio::default());
    harness.open_panel();
    let mut settled = false;
    for _ in 0..40 {
        let output = harness.frame_with(Vec::new());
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
    assert!(
        settled,
        "panel terbuka tidak boleh repaint terus-menerus saat idle"
    );
}

fn wheel_event(delta_y: f32) -> Event {
    Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, delta_y),
        phase: TouchPhase::Move,
        source: MouseWheelSource::Unknown,
        modifiers: Modifiers::NONE,
    }
}

fn scroll_panel_to_bottom(harness: &mut Harness, content: Rect) {
    for _ in 0..40 {
        let reset = harness.rect_of(RESET_BUTTON_ID);
        if reset.bottom() <= content.bottom() + 1.0 {
            break;
        }
        harness.frame_with(vec![
            Event::PointerMoved(content.center()),
            wheel_event(-200.0),
        ]);
    }
    harness.frame();
}

#[test]
fn reset_confirm_buttons_auto_scroll_fully_visible_at_both_sizes() {
    for (width, height) in [(1280.0, 720.0), (1024.0, 640.0)] {
        let mut harness = Harness::new(
            width,
            height,
            SharedSettings::default(),
            SharedAudio::default(),
        );
        harness.open_panel();
        let window = window_rect(width, height);
        let shell = shell_layout(window);
        let layout = settings_panel_layout(window, shell.top_bar);
        scroll_panel_to_bottom(&mut harness, layout.content);
        let reset = harness.rect_of(RESET_BUTTON_ID);
        assert!(
            reset.bottom() <= layout.content.bottom() + 1.0,
            "reset belum terlihat penuh pada {width}x{height}: {reset:?} vs {:?}",
            layout.content
        );
        harness.click_at(reset.center());
        harness.frame();
        harness.frame();
        harness.frame();
        let confirm = harness.rect_of(RESET_CONFIRM_ID);
        let cancel = harness.rect_of(RESET_CANCEL_ID);
        for rect in [confirm, cancel] {
            assert!(
                rect.top() >= layout.content.top() - 0.5,
                "tombol di atas area gulir pada {width}x{height}: {rect:?}"
            );
            assert!(
                rect.bottom() <= layout.content.bottom() + 0.5,
                "tombol terpotong bawah pada {width}x{height}: {rect:?} vs {:?}",
                layout.content
            );
            assert!(rect.left() >= layout.content.left() - 0.5);
            assert!(rect.right() <= layout.content.right() + 0.5);
        }
        // Setelah auto-scroll sekali, pengguna tetap bisa menggulir sendiri.
        let before = harness.rect_of(RESET_CONFIRM_ID).top();
        for _ in 0..6 {
            harness.frame_with(vec![
                Event::PointerMoved(layout.content.center()),
                wheel_event(160.0),
            ]);
        }
        harness.frame();
        harness.frame();
        let after = harness.rect_of(RESET_CONFIRM_ID).top();
        assert!(
            after > before + 5.0,
            "pengguna harus tetap bisa menggulir setelah auto-scroll pada {width}x{height}"
        );
    }
}

#[test]
fn panel_content_has_top_padding_below_header() {
    let mut harness = Harness::tall(SharedSettings::default(), SharedAudio::default());
    harness.open_panel();
    let window = window_rect(TALL.0, TALL.1);
    let shell = shell_layout(window);
    let layout = settings_panel_layout(window, shell.top_bar);
    let output = harness.frame_with(Vec::new());
    let first_heading_y = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            pino_ui::egui::epaint::Shape::Text(text)
                if text.galley.job.text == strings::SETTINGS_GROUP_SOUND =>
            {
                Some(text.pos.y)
            }
            _ => None,
        });
    assert!(
        first_heading_y.expect("judul Suara harus ada")
            >= layout.content.top() + SETTINGS_CONTENT_TOP_PADDING,
        "judul Suara menempel ke header"
    );
}

#[test]
fn panel_event_helpers_match_escape_and_outside_rules() {
    let events = vec![Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }];
    assert!(plain_escape_pressed(&events));
    let panel = Rect::from_min_size(pos2(920.0, 52.0), vec2(360.0, 668.0));
    let button = Rect::from_min_size(pos2(700.0, 11.0), vec2(94.0, 30.0));
    assert!(!outside_press_closes(
        &[pointer_button(
            pos2(950.0, 100.0),
            EguiPointerButton::Primary,
            true
        )],
        panel,
        button
    ));
    assert!(!outside_press_closes(
        &[pointer_button(
            button.center(),
            EguiPointerButton::Primary,
            true
        )],
        panel,
        button
    ));
    assert!(outside_press_closes(
        &[pointer_button(
            pos2(100.0, 400.0),
            EguiPointerButton::Primary,
            true
        )],
        panel,
        button
    ));
}
