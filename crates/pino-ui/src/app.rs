//! Layar utama Pino: top bar, stage dengan keyboard, footer, onboarding, dan alur audio.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use eframe::egui::{self, pos2, vec2, Align2, CornerRadius, FontId, Rect, Sense};
use pino_core::{natural_14, NoteId, Theme as ThemePreference};

use crate::input::{translate_egui_events, AudioMessage, InputController, InputEvent};
use crate::keyboard::{
    keyboard_band_height, keyboard_keys_allowed, KeyboardConfig, KeyboardLayout, KeyboardWidget,
    SIDE_MARGIN,
};
use crate::onboarding::{self, OnboardingState};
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
const HELP_BUTTON_WIDTH: f32 = 78.0;
const HELP_BUTTON_HEIGHT: f32 = 30.0;
const HELP_BUTTON_GAP: f32 = 10.0;

/// Preferensi UI yang dibaca dari store pengaturan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiPreferences {
    pub theme: ThemePreference,
    pub show_note_labels: bool,
    pub show_key_labels: bool,
    pub onboarding_completed: bool,
}

impl Default for UiPreferences {
    fn default() -> Self {
        Self {
            theme: ThemePreference::System,
            show_note_labels: true,
            show_key_labels: true,
            onboarding_completed: false,
        }
    }
}

/// Kontrak kecil pengaturan agar `pino-ui` tidak bergantung pada `pino-storage`.
pub trait SettingsControl {
    fn preferences(&self) -> UiPreferences;
    fn set_onboarding_completed(&mut self, completed: bool);
    fn notice(&self) -> Option<String>;
    fn dismiss_notice(&mut self);
    fn poll(&mut self);
    fn flush(&mut self);
}

/// Antarmuka kecil antara UI dan host audio.
///
/// `pino-ui` sengaja tidak mengetahui cpal atau implementasi audio; `pino-app`
/// menyediakan implementasi yang meneruskan pesan ke antrean rtrb.
pub trait AudioControl {
    /// Status audio terkini.
    fn status(&self) -> AudioStatus;
    /// Mengirim pesan kecil ke audio.
    fn send(&mut self, message: AudioMessage);
    /// Memulai ulang worker audio setelah gagal.
    fn retry(&mut self);
    /// Menghentikan audio dengan rapi.
    fn stop(&mut self);
}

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
}

impl PinoApp {
    /// Membuat aplikasi dari konteks eframe, host audio, dan pengaturan.
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        audio: Box<dyn AudioControl>,
        settings: Box<dyn SettingsControl>,
    ) -> Self {
        let preferences = settings.preferences();
        cc.egui_ctx
            .set_theme(egui_theme_preference(preferences.theme));
        cc.egui_ctx.request_repaint();
        let system_dark = matches!(cc.egui_ctx.theme(), egui::Theme::Dark);
        let raw_audio_status = audio.status();
        let displayed_audio_status = raw_audio_status.clone();
        Self {
            theme: Theme::for_preference(preferences.theme, system_dark),
            theme_choice: preferences.theme,
            preferences,
            keyboard: KeyboardWidget::new(KeyboardConfig {
                show_note_labels: preferences.show_note_labels,
                show_key_labels: preferences.show_key_labels,
            }),
            input: InputController::new(),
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
        }
    }

    fn apply_preferences(&mut self, ctx: &egui::Context) {
        let prefs = self.settings.preferences();
        if prefs.theme != self.theme_choice {
            ctx.set_theme(egui_theme_preference(prefs.theme));
            self.theme_choice = prefs.theme;
        }
        if prefs != self.preferences {
            self.keyboard.config_mut().show_note_labels = prefs.show_note_labels;
            self.keyboard.config_mut().show_key_labels = prefs.show_key_labels;
            self.preferences = prefs;
        }
        let system_dark = matches!(ctx.theme(), egui::Theme::Dark);
        self.theme = Theme::for_preference(self.theme_choice, system_dark);
    }

    fn paint_shell(&self, ui: &mut egui::Ui, window_rect: Rect, shell: &ShellLayout) -> Rect {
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
        let help_rect = Rect::from_min_size(
            pos2(
                pill.left() - HELP_BUTTON_GAP - HELP_BUTTON_WIDTH,
                shell.top_bar.center().y - HELP_BUTTON_HEIGHT / 2.0,
            ),
            vec2(HELP_BUTTON_WIDTH, HELP_BUTTON_HEIGHT),
        );

        painter.text(
            shell.footer.center(),
            Align2::CENTER_CENTER,
            strings::FOOTER_HINT,
            FontId::proportional(12.0),
            theme.text_muted,
        );
        help_rect
    }

    fn poll_audio(&mut self, now: Instant) -> bool {
        let status = self.audio.status();
        let mut changed = false;
        if status != self.raw_audio_status {
            match &status {
                AudioStatus::Ready | AudioStatus::Limited => {
                    let max_age = Duration::from_millis(PENDING_AUDIO_MAX_AGE_MS);
                    let pending = std::mem::take(&mut self.pending_audio);
                    for (queued, message) in pending {
                        if now.saturating_duration_since(queued) <= max_age {
                            self.deliver_audio_message(message, &status);
                        }
                    }
                }
                AudioStatus::Failed(_) => self.pending_audio.clear(),
                AudioStatus::Loading => {}
            }
            self.raw_audio_status = status;
            changed = true;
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
            } else if status.is_loading() {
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
        let released = release_notes_for_retry(&mut self.input, layout);
        self.pending_audio.clear();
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

impl eframe::App for PinoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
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

        let window_rect = ui.max_rect();
        let shell = shell_layout(window_rect);
        let help_rect = self.paint_shell(ui, window_rect, &shell);
        let help_response =
            ui.interact(help_rect, ui.make_persistent_id("pino-help"), Sense::CLICK);
        status::paint_help_button(
            ui.painter(),
            help_rect,
            &self.theme,
            help_response.hovered(),
        );
        if help_response.clicked() {
            self.onboarding.show_again();
            ctx.request_repaint();
        }

        let layout = KeyboardLayout::from_area(shell.keyboard_band);
        let notice = self.settings.notice();
        let top_element = status::select_top_element(
            self.displayed_audio_status.is_failed(),
            notice.is_some(),
            self.onboarding.is_visible(),
        );

        let mut escape_pressed = false;
        if self.shutdown_started.is_none() {
            let keys_allowed = keyboard_keys_allowed(ui, &layout);
            let time = ui.input(|input| input.time);
            let events = ui.input(|input| input.events.clone());
            let translated = translate_egui_events(&events, time);
            let mut messages = Vec::new();
            for event in translated {
                if matches!(event, InputEvent::Escape { .. }) {
                    escape_pressed = true;
                }
                messages.extend(self.input.handle(event, &layout, keys_allowed));
            }
            let focused = ui.input(|input| input.focused);
            if self.window_focused && !focused {
                messages.extend(
                    self.input
                        .handle(InputEvent::FocusLost, &layout, keys_allowed),
                );
            }
            self.window_focused = focused;
            self.send_audio(messages);
        }
        if onboarding::escape_completes_onboarding(escape_pressed, top_element) {
            self.complete_onboarding_by_user();
        }
        let top_element = status::select_top_element(
            self.displayed_audio_status.is_failed(),
            notice.is_some(),
            self.onboarding.is_visible(),
        );

        let pressed: BTreeSet<NoteId> = natural_14()
            .into_iter()
            .filter(|note| self.input.is_pressed(*note))
            .collect();
        let _output = self.keyboard.show(ui, &layout, &pressed, &self.theme);

        match top_element {
            TopElement::AudioError => {
                let message = self
                    .displayed_audio_status
                    .detail()
                    .map(str::to_owned)
                    .unwrap_or_else(|| strings::AUDIO_RUNTIME_ERROR.to_string());
                if status::show_error_banner(ui, shell.stage, &self.theme, &message) {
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
        if status_changed || self.onboarding.is_visible() != onboarding_was_visible {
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

fn release_notes_for_retry(
    input: &mut InputController,
    layout: &KeyboardLayout,
) -> Vec<AudioMessage> {
    input.handle(InputEvent::FocusLost, layout, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{PointerButton, MOUSE_POINTER_ID};
    use eframe::egui::{pos2, vec2};

    fn layout() -> KeyboardLayout {
        KeyboardLayout::from_area(Rect::from_min_size(pos2(0.0, 0.0), vec2(1400.0, 300.0)))
    }

    #[test]
    fn retry_releases_all_notes_and_clears_pointer_bindings() {
        let layout = layout();
        let note = natural_14()[0];
        let center = layout.key(note).unwrap().rect.center();
        let mut input = InputController::new();
        assert_eq!(
            input
                .handle(
                    InputEvent::PointerDown {
                        id: MOUSE_POINTER_ID,
                        button: PointerButton::Primary,
                        pos: center,
                    },
                    &layout,
                    true,
                )
                .len(),
            1
        );
        assert!(input.is_pressed(note));

        let released = release_notes_for_retry(&mut input, &layout);
        assert!(released.contains(&AudioMessage::NoteOff { note }));
        assert!(released.contains(&AudioMessage::AllNotesOff));
        assert!(!input.is_pressed(note));
        assert_eq!(input.active_pointer_count(), 0);
        assert!(input
            .handle(
                InputEvent::PointerUp {
                    id: MOUSE_POINTER_ID,
                    button: PointerButton::Primary,
                    pos: center,
                },
                &layout,
                true,
            )
            .is_empty());
    }
}
