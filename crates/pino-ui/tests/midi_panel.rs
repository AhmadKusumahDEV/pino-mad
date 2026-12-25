//! Test headless grup MIDI di panel pengaturan dengan backend palsu.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use eframe::CreationContext;
use pino_core::settings::VelocityCurve as CoreCurve;
use pino_ui::egui::{
    pos2, vec2, Context, Event, FullOutput, Id, MouseWheelSource, MouseWheelUnit,
    PointerButton as EguiPointerButton, Pos2, RawInput, Rect, TouchPhase, Vec2,
};
use pino_ui::settings_panel::{
    midi_device_id, settings_panel_layout, MIDI_AUTO_ID, MIDI_RESCAN_ID, RESET_BUTTON_ID,
    RESET_CONFIRM_ID, SETTINGS_BUTTON_ID,
};
use pino_ui::theme::Theme;
use pino_ui::{
    shell_layout, strings, AudioControl, AudioMessage, AudioStatus, MidiSnapshot, MidiStatus,
    PinoApp, SettingsControl, SoundPreferences, ThemePreference, UiPreferences,
};

const TALL: (f32, f32) = (1280.0, 1600.0);

fn window_rect(width: f32, height: f32) -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(width, height))
}

#[derive(Clone, Debug, PartialEq)]
struct SharedSettings {
    prefs: UiPreferences,
    sound: SoundPreferences,
    read_only: bool,
    midi_device: Option<String>,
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
            midi_device: None,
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

    fn midi_device(&self) -> Option<String> {
        self.0.borrow().midi_device.clone()
    }

    fn set_midi_device(&mut self, device: Option<String>) {
        self.update(device, |s| s.midi_device.clone(), |s, v| s.midi_device = v);
    }

    fn reset_preferences(&mut self) {
        let mut state = self.0.borrow_mut();
        state.setter_calls += 1;
        let before = (state.sound, state.prefs.theme, state.midi_device.clone());
        state.sound = SoundPreferences::default();
        state.prefs.theme = ThemePreference::System;
        state.midi_device = None;
        if (state.sound, state.prefs.theme, state.midi_device.clone()) != before {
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
    midi_snapshot: MidiSnapshot,
    scans: usize,
    reconnects: usize,
    selections: Vec<Option<String>>,
}

impl Default for SharedAudio {
    fn default() -> Self {
        Self {
            status: AudioStatus::Ready,
            messages: Vec::new(),
            midi_snapshot: MidiSnapshot::default(),
            scans: 0,
            reconnects: 0,
            selections: Vec::new(),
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

    fn retry(&mut self) {}

    fn stop(&mut self) {}

    fn midi_snapshot(&self) -> MidiSnapshot {
        self.0.borrow().midi_snapshot.clone()
    }

    fn request_midi_scan(&mut self) {
        self.0.borrow_mut().scans += 1;
    }

    fn request_midi_reconnect(&mut self) {
        self.0.borrow_mut().reconnects += 1;
    }

    fn request_midi_select(&mut self, device: Option<String>) {
        self.0.borrow_mut().selections.push(device);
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

    fn frame_with(&mut self, events: Vec<Event>) -> FullOutput {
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

    fn frame(&mut self) -> FullOutput {
        self.frame_with(Vec::new())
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

    fn scroll_to(&mut self, id: &str, content: Rect) {
        for _ in 0..80 {
            let rect = self.rect_of(id);
            if rect.top() >= content.top() - 0.5 && rect.bottom() <= content.bottom() + 0.5 {
                self.frame();
                return;
            }
            let delta = if rect.bottom() > content.bottom() {
                -100.0
            } else {
                100.0
            };
            self.frame_with(vec![
                Event::PointerMoved(content.center()),
                wheel_event(delta),
            ]);
        }
        panic!("widget {id} tidak terjangkau setelah scroll");
    }
}

fn pointer_button(pos: Pos2, button: EguiPointerButton, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: pino_ui::egui::Modifiers::NONE,
    }
}

fn wheel_event(delta_y: f32) -> Event {
    Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, delta_y),
        phase: TouchPhase::Move,
        source: MouseWheelSource::Unknown,
        modifiers: pino_ui::egui::Modifiers::NONE,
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

fn repaint_delay(output: &FullOutput) -> Duration {
    output
        .viewport_output
        .values()
        .next()
        .map(|viewport| viewport.repaint_delay)
        .unwrap_or_default()
}

fn snapshot(
    status: MidiStatus,
    ports: &[&str],
    reconnecting: bool,
    open_failed: bool,
) -> MidiSnapshot {
    MidiSnapshot {
        status,
        ports: ports.iter().map(|port| (*port).to_string()).collect(),
        reconnecting,
        open_failed,
    }
}

#[test]
fn midi_group_sits_between_appearance_and_about_and_shows_status_texts() {
    let audio = SharedAudio {
        midi_snapshot: snapshot(
            MidiStatus::Connected("Keystation 49".to_string()),
            &["Keystation 49"],
            false,
            false,
        ),
        ..SharedAudio::default()
    };
    let mut harness = Harness::tall(SharedSettings::default(), audio);
    harness.open_panel();
    let output = harness.frame();
    let shapes = output_text_rects(&output);
    let y_of = |text: &str| {
        shapes
            .iter()
            .find(|(shape_text, _)| shape_text == text)
            .unwrap_or_else(|| panic!("teks {text} tidak ditemukan"))
            .1
            .center()
            .y
    };
    assert!(y_of(strings::SETTINGS_GROUP_APPEARANCE) < y_of(strings::SETTINGS_GROUP_MIDI));
    assert!(y_of(strings::SETTINGS_GROUP_MIDI) < y_of(strings::SETTINGS_GROUP_ABOUT));
    let texts = output_texts(&output);
    for expected in [
        format!(
            "{}{}",
            strings::SETTINGS_MIDI_CONNECTED_PREFIX,
            "Keystation 49"
        ),
        strings::SETTINGS_MIDI_AUTO.to_string(),
        strings::SETTINGS_MIDI_RESCAN_BUTTON.to_string(),
        strings::SETTINGS_MIDI_NOTE.to_string(),
        strings::SETTINGS_MIDI_DEVICE_LABEL.to_string(),
    ] {
        assert!(texts.contains(&expected), "teks MIDI hilang: {expected}");
    }
    assert!(harness
        .ctx
        .read_response(Id::unique(MIDI_AUTO_ID))
        .is_some());
    assert!(harness
        .ctx
        .read_response(Id::unique(MIDI_RESCAN_ID))
        .is_some());
    assert!(harness
        .ctx
        .read_response(Id::unique(midi_device_id(0)))
        .is_some());

    harness.audio.borrow_mut().midi_snapshot =
        snapshot(MidiStatus::Disconnected, &["Keystation 49"], true, false);
    let output = harness.frame();
    assert!(output_texts(&output)
        .iter()
        .any(|text| text == strings::SETTINGS_MIDI_RECONNECTING));

    harness.audio.borrow_mut().midi_snapshot =
        snapshot(MidiStatus::Disconnected, &["Keystation 49"], false, false);
    let output = harness.frame();
    assert!(output_texts(&output)
        .iter()
        .any(|text| text == strings::SETTINGS_MIDI_STOPPED));

    harness.audio.borrow_mut().midi_snapshot =
        snapshot(MidiStatus::Disconnected, &["Keystation 49"], false, true);
    let output = harness.frame();
    let texts = output_texts(&output);
    assert!(texts
        .iter()
        .any(|text| text == strings::SETTINGS_MIDI_OPEN_FAILED));
    assert!(texts
        .iter()
        .any(|text| text == strings::SETTINGS_MIDI_OPEN_FAILED_ACTION));
    assert!(
        texts
            .iter()
            .any(|text| text == strings::FOOTER_MIDI_DISCONNECTED),
        "footer tetap ringkas dengan teks terputus"
    );

    harness.audio.borrow_mut().midi_snapshot = snapshot(MidiStatus::NoDevice, &[], false, false);
    let output = harness.frame();
    let texts = output_texts(&output);
    assert!(texts
        .iter()
        .any(|text| text == strings::SETTINGS_MIDI_NO_DEVICE));
    assert!(texts
        .iter()
        .any(|text| text == strings::SETTINGS_MIDI_NO_DEVICE_HINT));
    assert!(!texts
        .iter()
        .any(|text| text == strings::SETTINGS_MIDI_OPEN_FAILED));
    assert!(
        !texts.iter().any(|text| text == "Keystation 49"),
        "daftar perangkat kosong tidak boleh menampilkan port lama"
    );
}

#[test]
fn device_choices_dedupe_selection_and_same_selection_is_noop() {
    let audio = SharedAudio {
        midi_snapshot: snapshot(
            MidiStatus::Disconnected,
            &["Nama Sama", "LPK25", "Nama Sama"],
            false,
            false,
        ),
        ..SharedAudio::default()
    };
    let mut harness = Harness::tall(SharedSettings::default(), audio);
    harness.open_panel();
    assert_eq!(harness.audio.borrow().scans, 1);
    assert_eq!(harness.audio.borrow().reconnects, 0);
    assert_eq!(harness.settings.borrow().changes, 0);
    let output = harness.frame();
    let texts = output_texts(&output);
    assert_eq!(
        texts.iter().filter(|text| *text == "Nama Sama").count(),
        1,
        "nama kembar cukup tampil sekali"
    );
    assert_eq!(texts.iter().filter(|text| *text == "LPK25").count(), 1);
    assert!(harness
        .ctx
        .read_response(Id::unique(midi_device_id(0)))
        .is_some());
    assert!(harness
        .ctx
        .read_response(Id::unique(midi_device_id(1)))
        .is_some());
    assert!(harness
        .ctx
        .read_response(Id::unique(midi_device_id(2)))
        .is_none());

    harness.click_id(MIDI_AUTO_ID);
    assert_eq!(harness.settings.borrow().changes, 0);
    assert!(harness.audio.borrow().selections.is_empty());

    harness.click_id(&midi_device_id(0));
    assert_eq!(harness.settings.borrow().changes, 1);
    assert_eq!(
        harness.settings.borrow().midi_device.as_deref(),
        Some("Nama Sama")
    );
    assert_eq!(
        harness.audio.borrow().selections,
        vec![Some("Nama Sama".to_string())]
    );
    assert_eq!(harness.settings.borrow().setter_calls, 1);

    harness.click_id(&midi_device_id(0));
    assert_eq!(harness.settings.borrow().changes, 1);
    assert_eq!(harness.settings.borrow().setter_calls, 1);
    assert_eq!(
        harness.audio.borrow().selections.len(),
        1,
        "memilih yang sudah terpilih tidak menyambung ulang"
    );

    harness.click_id(&midi_device_id(1));
    assert_eq!(harness.settings.borrow().changes, 2);
    assert_eq!(
        harness.settings.borrow().midi_device.as_deref(),
        Some("LPK25")
    );
    assert_eq!(
        harness.audio.borrow().selections.last(),
        Some(&Some("LPK25".to_string()))
    );

    harness.click_id(MIDI_AUTO_ID);
    assert_eq!(harness.settings.borrow().changes, 3);
    assert_eq!(harness.settings.borrow().midi_device, None);
    assert_eq!(harness.audio.borrow().selections.last(), Some(&None));
    assert_eq!(
        harness.audio.borrow().selections.len(),
        3,
        "pilihan berubah cepat berakhir di pilihan terakhir"
    );
}

#[test]
fn saved_selection_missing_shows_selected_unconnected_and_auto_resets() {
    let settings = SharedSettings {
        midi_device: Some("Roland FP-30".to_string()),
        ..SharedSettings::default()
    };
    let audio = SharedAudio {
        midi_snapshot: snapshot(MidiStatus::Disconnected, &["LPK25"], false, false),
        ..SharedAudio::default()
    };
    let mut harness = Harness::tall(settings, audio);
    harness.open_panel();
    let output = harness.frame();
    let texts = output_texts(&output);
    assert!(texts.iter().any(|text| text == "Roland FP-30"));
    assert!(texts
        .iter()
        .any(|text| text == strings::SETTINGS_MIDI_NOT_CONNECTED));
    assert!(harness
        .ctx
        .read_response(Id::unique(midi_device_id(0)))
        .is_some());
    assert!(harness
        .ctx
        .read_response(Id::unique(midi_device_id(1)))
        .is_some());

    harness.click_id(&midi_device_id(0));
    assert_eq!(harness.settings.borrow().changes, 0);
    assert!(harness.audio.borrow().selections.is_empty());

    let ports = ["LPK25", "Roland FP-30"];
    harness.audio.borrow_mut().midi_snapshot =
        snapshot(MidiStatus::Disconnected, &ports, false, false);
    let output = harness.frame();
    let texts = output_texts(&output);
    assert!(
        !texts
            .iter()
            .any(|text| text == strings::SETTINGS_MIDI_NOT_CONNECTED),
        "pilihan yang terlihat tidak perlu keterangan tidak terhubung"
    );
    harness.click_id(&midi_device_id(0));
    assert_eq!(harness.settings.borrow().changes, 1);
    assert_eq!(
        harness.settings.borrow().midi_device.as_deref(),
        Some("LPK25")
    );
    assert_eq!(
        harness.audio.borrow().selections,
        vec![Some("LPK25".to_string())]
    );

    harness.click_id(MIDI_AUTO_ID);
    assert_eq!(harness.settings.borrow().changes, 2);
    assert_eq!(harness.settings.borrow().midi_device, None);
    assert_eq!(harness.audio.borrow().selections.last(), Some(&None));
}

#[test]
fn opening_panel_only_scans_and_rescan_requests_force_reconnect_repeatedly() {
    let audio = SharedAudio {
        midi_snapshot: snapshot(MidiStatus::Connected("A".to_string()), &["A"], false, false),
        ..SharedAudio::default()
    };
    let mut harness = Harness::tall(SharedSettings::default(), audio);
    harness.open_panel();
    assert_eq!(harness.audio.borrow().scans, 1);
    assert_eq!(harness.audio.borrow().reconnects, 0);
    assert_eq!(
        harness.audio.borrow().midi_snapshot.status,
        MidiStatus::Connected("A".to_string())
    );

    harness.click_id(MIDI_RESCAN_ID);
    assert_eq!(harness.audio.borrow().reconnects, 1);
    assert_eq!(harness.audio.borrow().scans, 1);
    assert_eq!(harness.settings.borrow().changes, 0);
    assert!(harness.app.is_settings_open());

    harness.click_id(MIDI_RESCAN_ID);
    harness.click_id(MIDI_RESCAN_ID);
    assert_eq!(harness.audio.borrow().reconnects, 3);
    assert!(harness.app.is_settings_open());

    harness.click_id(SETTINGS_BUTTON_ID);
    assert!(!harness.app.is_settings_open());
    harness.open_panel();
    assert_eq!(harness.audio.borrow().scans, 2);
    assert_eq!(harness.audio.borrow().reconnects, 3);
}

#[test]
fn reset_returns_midi_selection_to_auto_for_the_session() {
    let settings = SharedSettings {
        midi_device: Some("Keystation 49".to_string()),
        ..SharedSettings::default()
    };
    let audio = SharedAudio {
        midi_snapshot: snapshot(
            MidiStatus::Connected("Keystation 49".to_string()),
            &["Keystation 49"],
            false,
            false,
        ),
        ..SharedAudio::default()
    };
    let mut harness = Harness::tall(settings, audio);
    harness.open_panel();
    let layout = settings_panel_layout(
        window_rect(TALL.0, TALL.1),
        shell_layout(window_rect(TALL.0, TALL.1)).top_bar,
    );
    harness.scroll_to(RESET_BUTTON_ID, layout.content);
    harness.click_id(RESET_BUTTON_ID);
    harness.frame();
    harness.click_id(RESET_CONFIRM_ID);
    harness.frame();
    assert_eq!(harness.settings.borrow().midi_device, None);
    assert_eq!(harness.audio.borrow().selections.last(), Some(&None));
    let output = harness.frame();
    assert!(output_texts(&output)
        .iter()
        .any(|text| text == strings::SETTINGS_MIDI_AUTO));
}

#[test]
fn live_snapshot_updates_panel_and_idle_does_not_repaint_continuously() {
    let mut harness = Harness::tall(SharedSettings::default(), SharedAudio::default());
    harness.open_panel();
    let output = harness.frame();
    assert!(output_texts(&output)
        .iter()
        .any(|text| text == strings::SETTINGS_MIDI_NO_DEVICE));

    harness.audio.borrow_mut().midi_snapshot =
        snapshot(MidiStatus::Disconnected, &["A"], false, false);
    let output = harness.frame();
    let texts = output_texts(&output);
    assert!(texts.iter().any(|text| text == "A"));
    assert!(texts
        .iter()
        .any(|text| text == strings::SETTINGS_MIDI_STOPPED));
    assert!(
        repaint_delay(&output) < Duration::from_millis(200),
        "perubahan snapshot harus meminta repaint"
    );
    assert!(harness
        .ctx
        .read_response(Id::unique(midi_device_id(0)))
        .is_some());

    harness.audio.borrow_mut().midi_snapshot =
        snapshot(MidiStatus::Connected("A".to_string()), &["A"], false, false);
    let output = harness.frame();
    assert!(output_texts(&output)
        .iter()
        .any(|text| text == "Terhubung ke A"));

    let mut settled = false;
    for _ in 0..40 {
        let output = harness.frame();
        if repaint_delay(&output) >= Duration::from_millis(200) {
            settled = true;
            break;
        }
    }
    assert!(
        settled,
        "panel terbuka tidak boleh repaint terus-menerus saat idle"
    );
}

#[test]
fn read_only_midi_selection_still_works_for_the_session() {
    let settings = SharedSettings {
        read_only: true,
        ..SharedSettings::default()
    };
    let audio = SharedAudio {
        midi_snapshot: snapshot(MidiStatus::Disconnected, &["A"], false, false),
        ..SharedAudio::default()
    };
    let mut harness = Harness::tall(settings, audio);
    harness.open_panel();
    harness.click_id(&midi_device_id(0));
    assert_eq!(harness.settings.borrow().changes, 1);
    assert_eq!(harness.settings.borrow().midi_device.as_deref(), Some("A"));
    assert_eq!(
        harness.audio.borrow().selections,
        vec![Some("A".to_string())]
    );
}

#[test]
fn long_and_weird_device_names_wrap_within_panel_at_1024x640() {
    let long_name = "Roland FP-30 Digital Piano With A Very Long Device Name That Must Wrap Safely 0123456789 — \"Studio\" <USB>";
    let weird_name = "Kontroler 🎹 <> & \"kutip\" 'tunggal' — nama aneh";
    for preference in [ThemePreference::Light, ThemePreference::Dark] {
        let settings = SharedSettings {
            prefs: UiPreferences {
                theme: preference,
                onboarding_completed: true,
                ..UiPreferences::default()
            },
            midi_device: Some(long_name.to_string()),
            ..SharedSettings::default()
        };
        let audio = SharedAudio {
            midi_snapshot: snapshot(
                MidiStatus::Connected(long_name.to_string()),
                &[long_name, weird_name, long_name],
                false,
                false,
            ),
            ..SharedAudio::default()
        };
        let mut harness = Harness::new(1024.0, 640.0, settings, audio);
        harness.open_panel();
        let window = window_rect(1024.0, 640.0);
        let layout = settings_panel_layout(window, shell_layout(window).top_bar);
        harness.scroll_to(&midi_device_id(0), layout.content);
        let output = harness.frame();
        let row0 = harness.rect_of(&midi_device_id(0));
        assert!(row0.left() >= layout.content.left() - 0.5);
        assert!(row0.right() <= layout.content.right() + 0.5);
        assert!(row0.top() >= layout.content.top() - 0.5);
        assert!(row0.bottom() <= layout.content.bottom() + 0.5);
        assert!(
            row0.height() > 38.0,
            "nama panjang harus dibungkus ke beberapa baris"
        );
        let shapes = output_text_rects(&output);
        let long_shape = shapes
            .iter()
            .find(|(text, _)| text == long_name)
            .expect("nama panjang harus tampil");
        assert!(long_shape.1.left() >= layout.content.left() - 0.5);
        assert!(
            long_shape.1.right() <= layout.content.right() + 0.5,
            "nama panjang keluar panel: {:?} vs {:?}",
            long_shape.1,
            layout.content
        );
        assert!(long_shape.1.width() <= layout.content.width());

        harness.scroll_to(&midi_device_id(1), layout.content);
        let output = harness.frame();
        let shapes = output_text_rects(&output);
        let weird_shape = shapes
            .iter()
            .find(|(text, _)| text == weird_name)
            .expect("nama aneh harus tampil");
        assert!(weird_shape.1.left() >= layout.content.left() - 0.5);
        assert!(weird_shape.1.right() <= layout.content.right() + 0.5);

        let theme = match preference {
            ThemePreference::Light => Theme::light(),
            ThemePreference::Dark => Theme::dark(),
            ThemePreference::System => unreachable!(),
        };
        for bg in [
            theme.panel_section_bg,
            theme.control_bg,
            theme.control_active_bg,
        ] {
            assert!(pino_ui::contrast_ratio(theme.text_primary, bg) >= 4.5);
            assert!(pino_ui::contrast_ratio(theme.text_secondary, bg) >= 4.5);
        }
    }
}
