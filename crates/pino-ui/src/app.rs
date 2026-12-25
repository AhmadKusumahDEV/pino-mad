//! Layar utama Pino: top bar, stage dengan keyboard, footer, onboarding, dan alur audio.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use eframe::egui::{self, pos2, vec2, Align2, CornerRadius, FontId, Id, Rect, Sense};
use pino_core::{natural_14, NoteId, Theme as ThemePreference};
use pino_input::VelocityCurve as InputVelocityCurve;

use crate::contracts::{
    paint_midi_indicator, AudioControl, MidiSnapshot, MidiStatus, SettingsControl, UiPreferences,
};
use crate::input::{translate_egui_events, AudioMessage, InputController, InputEvent};
use crate::keyboard::{
    key_widget_id, keyboard_band_height, keyboard_keys_allowed, KeyboardConfig, KeyboardLayout,
    KeyboardWidget, SIDE_MARGIN,
};
use crate::onboarding::{self, OnboardingState};
use crate::settings_panel::{self, SettingsPanelState, TopBarButtons};
pub use crate::status::AudioStatus;
use crate::status::{self, StatusStabilizer, TopElement};
use crate::strings;
use crate::theme::Theme;

/// Tinggi top bar layar utama (docs/02 §3.1: 48–56 px).
pub const TOP_BAR_HEIGHT: f32 = 52.0;

/// Tinggi footer tipis layar utama.
pub const FOOTER_HEIGHT: f32 = 28.0;

/// Interval pembacaan snapshot audio agar error saat berjalan tetap tampil.
pub const AUDIO_STATUS_POLL_MS: u64 = 250;

/// Umur maksimum event audio yang disimpan saat audio belum siap (docs/02 §4.3).
pub const PENDING_AUDIO_MAX_AGE_MS: u64 = 500;

/// Waktu fade sebelum stream dihentikan saat window ditutup (maks 200 ms).
pub const SHUTDOWN_FADE_MS: u64 = 150;

const SIDE_PADDING: f32 = 28.0;
const KEYBOARD_BOTTOM_INSET: f32 = 18.0;
const FOOTER_FONT_SIZE: f32 = 12.0;

/// Rect utama shell untuk tinggi window tertentu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShellLayout {
    pub top_bar: Rect,
    pub footer: Rect,
    pub stage: Rect,
    pub keyboard_band: Rect,
}

/// Menghitung rect top bar, stage, footer, dan keyboard secara murni.
pub fn shell_layout(window_rect: Rect) -> ShellLayout {
    let top_height = TOP_BAR_HEIGHT.min(window_rect.height());
    let footer_height = FOOTER_HEIGHT.min((window_rect.height() - top_height).max(0.0));
    let top_bar = Rect::from_min_size(window_rect.min, vec2(window_rect.width(), top_height));
    let footer = Rect::from_min_max(
        pos2(window_rect.left(), window_rect.bottom() - footer_height),
        window_rect.max,
    );
    let stage = Rect::from_min_max(
        pos2(window_rect.left(), top_bar.bottom()),
        pos2(window_rect.right(), footer.top()),
    );
    let keyboard_band = keyboard_band_rect(stage, window_rect.height());
    ShellLayout {
        top_bar,
        footer,
        stage,
        keyboard_band,
    }
}

/// Aplikasi egui Pino.
pub struct PinoApp {
    theme: Theme,
    theme_choice: ThemePreference,
    preferences: UiPreferences,
    keyboard: KeyboardWidget,
    input: InputController,
    audio: Box<dyn AudioControl>,
    raw_audio_status: AudioStatus,
    displayed_audio_status: AudioStatus,
    status_stabilizer: StatusStabilizer,
    pending_audio: Vec<(Instant, AudioMessage)>,
    onboarding: OnboardingState,
    settings: Box<dyn SettingsControl>,
    window_focused: bool,
    first_frame_painted: bool,
    shutdown_started: Option<Instant>,
    shutdown_stopped: bool,
    settings_flushed: bool,
    settings_open: bool,
    panel_state: SettingsPanelState,
    last_sent_master_db: Option<f32>,
    last_sent_reverb: Option<f32>,
    last_sent_sustain: Option<bool>,
    last_sent_velocity_curve: Option<InputVelocityCurve>,
    last_sent_midi_device: Option<String>,
    midi_snapshot: MidiSnapshot,
    midi_status: MidiStatus,
    last_midi_note_count: u64,
    worker_sustain_active: bool,
    midi_sustain_active: bool,
    audio_params_synced: bool,
}

impl PinoApp {
    /// Membuat aplikasi dari konteks eframe, host audio, dan pengaturan.
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        audio: Box<dyn AudioControl>,
        settings: Box<dyn SettingsControl>,
    ) -> Self {
        let preferences = settings.preferences();
        let sound = settings.sound();
        cc.egui_ctx
            .set_theme(egui_theme_preference(preferences.theme));
        cc.egui_ctx.request_repaint();
        let system_dark = matches!(cc.egui_ctx.theme(), egui::Theme::Dark);
        let raw_audio_status = audio.status();
        let displayed_audio_status = raw_audio_status.clone();
        let mut input = InputController::new();
        let initial_curve = settings_panel::map_velocity_curve(sound.velocity_curve);
        input.set_velocity_curve(initial_curve);
        input.set_computer_velocity(sound.computer_velocity);
        let mut audio = audio;
        audio.set_velocity_curve(initial_curve);
        let midi_snapshot = audio.midi_snapshot();
        let midi_status = midi_snapshot.status.clone();
        let last_sent_midi_device = settings.midi_device();
        let last_midi_note_count = audio.midi_note_count();
        let worker_sustain_active = audio.sustain_active();
        let midi_sustain_active = audio.midi_sustain_active();
        Self {
            theme: Theme::for_preference(preferences.theme, system_dark),
            theme_choice: preferences.theme,
            preferences,
            keyboard: KeyboardWidget::new(KeyboardConfig {
                show_note_labels: preferences.show_note_labels,
                show_key_labels: preferences.show_key_labels,
            }),
            input,
            audio,
            raw_audio_status: raw_audio_status.clone(),
            displayed_audio_status,
            status_stabilizer: StatusStabilizer::new(raw_audio_status),
            pending_audio: Vec::new(),
            onboarding: OnboardingState::new(preferences.onboarding_completed),
            settings,
            window_focused: true,
            first_frame_painted: false,
            shutdown_started: None,
            shutdown_stopped: false,
            settings_flushed: false,
            settings_open: false,
            panel_state: SettingsPanelState::default(),
            last_sent_master_db: None,
            last_sent_reverb: None,
            last_sent_sustain: None,
            last_sent_velocity_curve: Some(initial_curve),
            last_sent_midi_device,
            midi_snapshot,
            midi_status,
            last_midi_note_count,
            worker_sustain_active,
            midi_sustain_active,
            audio_params_synced: false,
        }
    }

    /// `true` bila panel pengaturan sedang terbuka.
    pub const fn is_settings_open(&self) -> bool {
        self.settings_open
    }

    fn apply_preferences(&mut self, ctx: &egui::Context) {
        let prefs = self.settings.preferences();
        if prefs.theme != self.theme_choice {
            ctx.set_theme(egui_theme_preference(prefs.theme));
            self.theme_choice = prefs.theme;
            ctx.request_repaint();
        }
        if prefs != self.preferences {
            self.keyboard.config_mut().show_note_labels = prefs.show_note_labels;
            self.keyboard.config_mut().show_key_labels = prefs.show_key_labels;
            self.preferences = prefs;
        }
        let system_dark = matches!(ctx.theme(), egui::Theme::Dark);
        self.theme = Theme::for_preference(self.theme_choice, system_dark);
        let sound = self.settings.sound();
        let curve = settings_panel::map_velocity_curve(sound.velocity_curve);
        self.input.set_velocity_curve(curve);
        self.input.set_computer_velocity(sound.computer_velocity);
        if self.last_sent_velocity_curve != Some(curve) {
            self.audio.set_velocity_curve(curve);
            self.last_sent_velocity_curve = Some(curve);
        }
        let midi_device = self.settings.midi_device();
        if self.last_sent_midi_device != midi_device {
            self.audio.request_midi_select(midi_device.clone());
            self.last_sent_midi_device = midi_device;
        }
    }

    fn apply_audio_params(&mut self, force: bool) {
        let sound = self.settings.sound();
        if force || self.last_sent_master_db != Some(sound.master_db) {
            self.audio
                .send(AudioMessage::SetMasterGainDb(sound.master_db));
            self.last_sent_master_db = Some(sound.master_db);
        }
        if force || self.last_sent_reverb != Some(sound.reverb) {
            self.audio.send(AudioMessage::SetReverbMix(sound.reverb));
            self.last_sent_reverb = Some(sound.reverb);
        }
        if !self.raw_audio_status.is_ready() {
            return;
        }
        let sustain = self.input.is_sustain_active();
        if force || self.last_sent_sustain != Some(sustain) {
            self.audio.send(AudioMessage::Sustain(sustain));
            self.last_sent_sustain = Some(sustain);
        }
    }

    fn reset_audio_param_tracking(&mut self) {
        self.last_sent_master_db = None;
        self.last_sent_reverb = None;
        self.last_sent_sustain = None;
        self.audio_params_synced = false;
    }

    fn clear_focus(ctx: &egui::Context) {
        ctx.memory_mut(|memory| {
            if let Some(id) = memory.focused() {
                memory.surrender_focus(id);
            }
        });
    }

    fn open_settings_panel(&mut self, ctx: &egui::Context, layout: &KeyboardLayout) {
        self.settings_open = true;
        self.panel_state = SettingsPanelState::default();
        Self::clear_focus(ctx);
        self.audio.request_midi_scan();
        self.pending_audio.clear();
        let released = self.input.handle(InputEvent::FocusLost, layout, false);
        let status = self.raw_audio_status.clone();
        if status.is_ready() {
            for message in released {
                self.deliver_audio_message(message, &status);
            }
        }
        ctx.request_repaint();
    }

    fn close_settings_panel(&mut self, ctx: &egui::Context) {
        self.settings_open = false;
        self.panel_state = SettingsPanelState::default();
        Self::clear_focus(ctx);
        settings_panel::hide_settings_layer(ctx);
        ctx.request_repaint();
    }

    fn paint_shell(
        &self,
        ui: &mut egui::Ui,
        window_rect: Rect,
        shell: &ShellLayout,
    ) -> TopBarButtons {
        let theme = &self.theme;
        let painter = ui.painter();

        painter.rect_filled(window_rect, CornerRadius::ZERO, theme.window_bg);
        painter.rect_filled(shell.stage, CornerRadius::ZERO, theme.stage_bg);

        let band = shell.keyboard_band;
        let glow_base = Rect::from_min_max(
            pos2(band.left() + SIDE_MARGIN - 6.0, band.top()),
            pos2(band.right() - SIDE_MARGIN + 6.0, band.bottom()),
        );
        for (expand_y, color) in [
            (26.0, theme.glow_outer),
            (18.0, theme.glow_mid),
            (10.0, theme.glow_inner),
        ] {
            let glow = glow_base
                .expand2(vec2(0.0, expand_y))
                .translate(vec2(0.0, 8.0))
                .intersect(shell.stage);
            painter.rect_filled(glow, CornerRadius::same(24), color);
        }

        painter.rect_filled(shell.top_bar, CornerRadius::ZERO, theme.top_bar_bg);
        painter.rect_filled(
            Rect::from_min_max(
                pos2(shell.top_bar.left(), shell.top_bar.bottom() - 1.0),
                shell.top_bar.max,
            ),
            CornerRadius::ZERO,
            theme.divider,
        );
        painter.rect_filled(shell.footer, CornerRadius::ZERO, theme.footer_bg);
        painter.rect_filled(
            Rect::from_min_max(
                shell.footer.min,
                pos2(shell.footer.right(), shell.footer.top() + 1.0),
            ),
            CornerRadius::ZERO,
            theme.divider,
        );

        let mark_center = pos2(
            shell.top_bar.left() + SIDE_PADDING,
            shell.top_bar.center().y,
        );
        painter.circle_filled(mark_center, 5.0, theme.accent);
        painter.text(
            pos2(mark_center.x + 15.0, shell.top_bar.center().y),
            Align2::LEFT_CENTER,
            strings::APP_NAME,
            FontId::proportional(21.0),
            theme.text_primary,
        );

        let pill = status::paint_status_pill(
            painter,
            shell.top_bar,
            SIDE_PADDING,
            theme,
            &self.displayed_audio_status,
        );
        let buttons = settings_panel::top_bar_buttons(shell.top_bar, pill.left());
        let space_sustain = self.input.is_sustain_active();
        let midi_sustain =
            self.midi_sustain_active || (!space_sustain && self.worker_sustain_active);
        let (footer_text, footer_color) = match (space_sustain, midi_sustain) {
            (true, true) => (strings::FOOTER_SUSTAIN_BOTH_ACTIVE, theme.text_primary),
            (true, false) => (strings::FOOTER_SUSTAIN_ACTIVE, theme.text_primary),
            (false, true) => (strings::FOOTER_SUSTAIN_MIDI_ACTIVE, theme.text_primary),
            (false, false) => (strings::FOOTER_HINT, theme.text_muted),
        };
        let footer_font = FontId::proportional(FOOTER_FONT_SIZE);
        let center_width = painter
            .layout_no_wrap(footer_text.to_owned(), footer_font.clone(), footer_color)
            .size()
            .x;
        painter.text(
            shell.footer.center(),
            Align2::CENTER_CENTER,
            footer_text,
            footer_font,
            footer_color,
        );
        paint_midi_indicator(
            painter,
            shell.footer,
            shell.footer.center().x + center_width / 2.0,
            &self.midi_status,
            theme,
        );
        buttons
    }

    fn poll_audio(&mut self, now: Instant) -> bool {
        let status = self.audio.status();
        let mut changed = false;
        if status != self.raw_audio_status {
            let was_ready = self.raw_audio_status.is_ready();
            let is_ready = status.is_ready();
            if !is_ready {
                self.reset_audio_param_tracking();
            }
            self.raw_audio_status = status.clone();
            if is_ready && !was_ready {
                self.apply_audio_params(true);
                self.audio_params_synced = true;
            }
            match &status {
                AudioStatus::Ready | AudioStatus::Limited if !was_ready => {
                    let max_age = Duration::from_millis(PENDING_AUDIO_MAX_AGE_MS);
                    let pending = std::mem::take(&mut self.pending_audio);
                    for (queued, message) in pending {
                        if now.saturating_duration_since(queued) <= max_age {
                            self.deliver_audio_message(message, &status);
                        }
                    }
                }
                AudioStatus::Failed(_) => self.pending_audio.clear(),
                _ => {}
            }
            changed = true;
        } else if self.raw_audio_status.is_ready() && !self.audio_params_synced {
            self.apply_audio_params(true);
            self.audio_params_synced = true;
        }
        if self.raw_audio_status.is_loading() {
            self.purge_expired_pending(now);
        }
        if self.status_stabilizer.update(&self.raw_audio_status, now) {
            changed = true;
        }
        self.displayed_audio_status = self.status_stabilizer.displayed().clone();
        changed
    }

    fn purge_expired_pending(&mut self, now: Instant) {
        let max_age = Duration::from_millis(PENDING_AUDIO_MAX_AGE_MS);
        self.pending_audio
            .retain(|(queued, _)| now.saturating_duration_since(*queued) <= max_age);
    }

    fn deliver_audio_message(&mut self, message: AudioMessage, status: &AudioStatus) {
        if let AudioMessage::Sustain(active) = message {
            self.last_sent_sustain = Some(active);
        }
        self.audio.send(message);
        if onboarding::note_on_should_complete(status, &message) {
            self.complete_onboarding_by_note();
        }
    }

    fn send_audio(&mut self, messages: Vec<AudioMessage>) {
        let now = Instant::now();
        let status = self.raw_audio_status.clone();
        for message in messages {
            if status.is_ready() {
                self.deliver_audio_message(message, &status);
            } else if status.is_loading() && !matches!(message, AudioMessage::Sustain(_)) {
                // Sustain tidak masuk antrean tertunda yang kedaluwarsa; status
                // terkini dikirim ulang setiap audio menjadi siap.
                self.pending_audio.push((now, message));
            }
        }
    }

    fn complete_onboarding_by_note(&mut self) {
        if self.onboarding.complete_by_note() {
            self.settings.set_onboarding_completed(true);
            self.settings.poll();
        }
    }

    fn complete_onboarding_by_user(&mut self) {
        if self.onboarding.complete_by_user() {
            self.settings.set_onboarding_completed(true);
            self.settings.poll();
        }
    }

    fn retry_audio(&mut self, layout: &KeyboardLayout) {
        let released = self.input.handle(InputEvent::FocusLost, layout, false);
        self.pending_audio.clear();
        self.reset_audio_param_tracking();
        self.audio.retry();
        for message in released {
            self.audio.send(message);
        }
        let now = Instant::now();
        let raw = self.audio.status();
        self.raw_audio_status = raw.clone();
        self.status_stabilizer.update(&raw, now);
        self.displayed_audio_status = self.status_stabilizer.displayed().clone();
    }
}

impl Drop for PinoApp {
    fn drop(&mut self) {
        if !self.settings_flushed {
            self.settings.flush();
            self.settings_flushed = true;
        }
        if !self.shutdown_stopped {
            let _ = self.input.stop();
            self.audio.stop();
        }
    }
}

impl PinoApp {
    /// Menggambar satu frame; dipakai `eframe` dan test headless.
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let close_requested = ctx.input(|input| input.viewport().close_requested());
        if self.shutdown_started.is_none() && close_requested {
            self.shutdown_started = Some(Instant::now());
            let messages = self.input.stop();
            if self.raw_audio_status.is_ready() {
                for message in messages {
                    self.audio.send(message);
                }
            }
            self.pending_audio.clear();
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        if let Some(started) = self.shutdown_started {
            if !self.shutdown_stopped {
                let elapsed = started.elapsed();
                let fade = Duration::from_millis(SHUTDOWN_FADE_MS);
                if elapsed >= fade {
                    if !self.settings_flushed {
                        self.settings.flush();
                        self.settings_flushed = true;
                    }
                    self.audio.stop();
                    self.shutdown_stopped = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                } else {
                    if close_requested {
                        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    }
                    ctx.request_repaint_after(fade - elapsed);
                }
            }
        }

        let onboarding_was_visible = self.onboarding.is_visible();
        if self.shutdown_started.is_none() {
            self.settings.poll();
            self.apply_preferences(&ctx);
        }
        let status_changed = if self.shutdown_started.is_none() {
            self.poll_audio(Instant::now())
        } else {
            false
        };
        let mut midi_changed = false;
        if self.shutdown_started.is_none() {
            let midi_snapshot = self.audio.midi_snapshot();
            if midi_snapshot != self.midi_snapshot {
                self.midi_status = midi_snapshot.status.clone();
                self.midi_snapshot = midi_snapshot;
                midi_changed = true;
            }
            let midi_note_count = self.audio.midi_note_count();
            if midi_note_count != self.last_midi_note_count {
                self.last_midi_note_count = midi_note_count;
                self.complete_onboarding_by_note();
            }
            let worker_sustain = self.audio.sustain_active();
            if worker_sustain != self.worker_sustain_active {
                self.worker_sustain_active = worker_sustain;
                midi_changed = true;
            }
            let midi_sustain = self.audio.midi_sustain_active();
            if midi_sustain != self.midi_sustain_active {
                self.midi_sustain_active = midi_sustain;
                midi_changed = true;
            }
        }

        let window_rect = ui.max_rect();
        let shell = shell_layout(window_rect);
        let buttons = self.paint_shell(ui, window_rect, &shell);
        let help_response = ui.interact(
            buttons.help,
            ui.make_persistent_id("pino-help"),
            Sense::CLICK,
        );
        status::paint_help_button(
            ui.painter(),
            buttons.help,
            &self.theme,
            help_response.hovered(),
        );
        let settings_response = ui.interact(
            buttons.settings,
            Id::unique(settings_panel::SETTINGS_BUTTON_ID),
            Sense::CLICK,
        );
        settings_panel::paint_settings_button(
            ui.painter(),
            buttons.settings,
            &self.theme,
            settings_response.hovered(),
            self.settings_open,
        );

        let layout = KeyboardLayout::from_area(shell.keyboard_band);
        let panel_layout = settings_panel::settings_panel_layout(window_rect, shell.top_bar);
        let time = ui.input(|input| input.time);
        let events = ui.input(|input| input.events.clone());
        let panel_was_open = self.settings_open;
        let mut panel_consumed_escape = false;
        if panel_was_open && self.shutdown_started.is_none() {
            if settings_panel::plain_escape_pressed(&events) {
                self.close_settings_panel(&ctx);
                panel_consumed_escape = true;
            } else if settings_panel::outside_press_closes(
                &events,
                panel_layout.panel,
                buttons.settings,
            ) {
                self.close_settings_panel(&ctx);
            }
        }
        if self.shutdown_started.is_none() && settings_response.clicked() {
            if self.settings_open {
                self.close_settings_panel(&ctx);
            } else {
                self.open_settings_panel(&ctx, &layout);
            }
        }
        if self.shutdown_started.is_none()
            && help_response.clicked()
            && !panel_was_open
            && !self.settings_open
        {
            self.onboarding.show_again();
            ctx.request_repaint();
        }

        let block_pointer_down = panel_was_open || self.settings_open;
        let notice = self.settings.notice();
        let top_element = status::select_top_element(
            self.displayed_audio_status.is_failed(),
            notice.is_some(),
            self.onboarding.is_visible(),
        );

        let mut escape_pressed = false;
        if self.shutdown_started.is_none() {
            let keys_allowed = keyboard_keys_allowed(ui, &layout);
            let translated = translate_egui_events(&events, time);
            let sustain_before = self.input.is_sustain_active();
            let mut messages = Vec::new();
            for event in translated {
                if matches!(event, InputEvent::Escape { .. }) {
                    escape_pressed = true;
                }
                if block_pointer_down && matches!(event, InputEvent::PointerDown { .. }) {
                    continue;
                }
                messages.extend(self.input.handle(event, &layout, keys_allowed));
            }
            let focused = ui.input(|input| input.focused);
            if self.window_focused && !focused {
                messages.extend(
                    self.input
                        .handle(InputEvent::FocusLost, &layout, keys_allowed),
                );
            } else if !self.window_focused && focused && !self.midi_status.is_connected() {
                self.audio.request_midi_scan();
            }
            self.window_focused = focused;
            self.send_audio(messages);
            if self.input.is_sustain_active() != sustain_before {
                ctx.request_repaint();
            }
        }
        if onboarding::escape_completes_onboarding(
            escape_pressed && !panel_consumed_escape,
            top_element,
        ) {
            self.complete_onboarding_by_user();
        }
        let top_element = status::select_top_element(
            self.displayed_audio_status.is_failed(),
            notice.is_some(),
            self.onboarding.is_visible(),
        );

        if self.settings_open && self.shutdown_started.is_none() {
            let theme = self.theme;
            let response = {
                let settings = self.settings.as_mut();
                settings_panel::show_settings_panel_with_midi(
                    ui,
                    &panel_layout,
                    &theme,
                    settings,
                    &self.midi_snapshot,
                    &mut self.panel_state,
                )
            };
            if response.close_requested {
                self.close_settings_panel(&ctx);
            }
            if response.midi_rescan_requested {
                self.audio.request_midi_reconnect();
                ctx.request_repaint();
            }
            if response.changed {
                ctx.request_repaint();
            }
            self.apply_preferences(&ctx);
            self.apply_audio_params(false);
        }

        let snapshot = self.audio.pressed_notes();
        let pressed: BTreeSet<NoteId> = natural_14()
            .into_iter()
            .filter(|note| self.input.is_pressed(*note) || snapshot.contains(*note))
            .collect();
        let _output = self.keyboard.show(ui, &layout, &pressed, &self.theme);
        if self.settings_open {
            let focused = ctx.memory(|memory| memory.focused());
            if let Some(id) = focused {
                if layout
                    .keys()
                    .iter()
                    .any(|key| key_widget_id(ui, key.note) == id)
                {
                    ctx.memory_mut(|memory| memory.surrender_focus(id));
                }
            }
        }

        match top_element {
            TopElement::AudioError => {
                let message = self
                    .displayed_audio_status
                    .detail()
                    .map(str::to_owned)
                    .unwrap_or_else(|| strings::AUDIO_RUNTIME_ERROR.to_string());
                if status::show_error_banner(ui, shell.stage, &self.theme, &message) {
                    Self::clear_focus(&ctx);
                    self.retry_audio(&layout);
                    ctx.request_repaint();
                }
            }
            TopElement::SettingsNotice => {
                let message = notice.unwrap_or_default();
                if status::show_notice_banner(ui, shell.stage, &self.theme, &message) {
                    self.settings.dismiss_notice();
                    ctx.request_repaint();
                }
            }
            TopElement::Onboarding => {
                if let Some(card) = onboarding::onboarding_layout(shell.stage, shell.keyboard_band)
                {
                    if onboarding::show_onboarding_card(ui, &card, &self.theme) {
                        self.complete_onboarding_by_user();
                        ctx.request_repaint();
                    }
                }
            }
            TopElement::None => {}
        }

        if !self.first_frame_painted {
            self.first_frame_painted = true;
            ctx.request_repaint();
        }
        if status_changed || midi_changed || self.onboarding.is_visible() != onboarding_was_visible
        {
            ctx.request_repaint();
        }
        if let Some(deadline) = self.status_stabilizer.pending_deadline() {
            let remaining = deadline.saturating_duration_since(Instant::now());
            ctx.request_repaint_after(remaining.max(Duration::from_millis(1)));
        }
        if self.shutdown_started.is_none() {
            ctx.request_repaint_after(Duration::from_millis(AUDIO_STATUS_POLL_MS));
        }
    }
}

impl eframe::App for PinoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.theme.window_bg.to_normalized_gamma_f32()
    }
}

fn egui_theme_preference(preference: ThemePreference) -> egui::ThemePreference {
    match preference {
        ThemePreference::Light => egui::ThemePreference::Light,
        ThemePreference::Dark => egui::ThemePreference::Dark,
        ThemePreference::System => egui::ThemePreference::System,
    }
}

fn keyboard_band_rect(stage: Rect, window_height: f32) -> Rect {
    let max_height = (stage.height() - KEYBOARD_BOTTOM_INSET).max(1.0);
    let height = keyboard_band_height(window_height).min(max_height);
    let bottom = stage.bottom() - KEYBOARD_BOTTOM_INSET;
    Rect::from_min_size(
        pos2(stage.left(), bottom - height),
        vec2(stage.width(), height),
    )
}
