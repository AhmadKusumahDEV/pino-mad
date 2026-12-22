//! Layar utama Pino: top bar, stage dengan keyboard, footer, dan alur audio.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, pos2, vec2, Align2, CornerRadius, FontId, Painter, Rect, Stroke, StrokeKind,
};
use pino_core::{natural_14, NoteId};

use crate::input::{translate_egui_events, AudioMessage, InputController, InputEvent};
use crate::keyboard::{
    keyboard_band_height, keyboard_keys_allowed, KeyboardConfig, KeyboardLayout, KeyboardWidget,
    SIDE_MARGIN,
};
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

/// Status audio yang ditampilkan di top bar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum AudioStatus {
    /// Sample dan stream audio sedang dimuat di thread terpisah.
    #[default]
    Loading,
    /// Stream audio berjalan dan siap menerima event.
    Ready,
    /// Audio gagal; pesan berisi tindakan yang dapat dilakukan pengguna.
    Failed(String),
}

impl AudioStatus {
    /// Label utama status untuk top bar.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Loading => strings::AUDIO_LOADING,
            Self::Ready => strings::AUDIO_READY,
            Self::Failed(_) => strings::AUDIO_FAILED,
        }
    }

    /// Pesan tindakan tambahan untuk status gagal.
    pub fn detail(&self) -> Option<&str> {
        match self {
            Self::Failed(message) if !message.is_empty() => Some(message.as_str()),
            _ => None,
        }
    }

    /// `true` bila event audio dapat dikirim sekarang.
    pub fn is_ready(&self) -> bool {
        matches!(self, Self::Ready)
    }

    /// `true` bila audio masih dimuat.
    pub fn is_loading(&self) -> bool {
        matches!(self, Self::Loading)
    }

    /// `true` bila audio gagal.
    pub fn is_failed(&self) -> bool {
        matches!(self, Self::Failed(_))
    }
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
    /// Menghentikan audio dengan rapi.
    fn stop(&mut self);
}

/// Aplikasi egui Pino.
pub struct PinoApp {
    theme: Theme,
    keyboard: KeyboardWidget,
    input: InputController,
    audio: Box<dyn AudioControl>,
    audio_status: AudioStatus,
    pending_audio: Vec<(Instant, AudioMessage)>,
    window_focused: bool,
    first_frame_painted: bool,
    shutdown_started: Option<Instant>,
    shutdown_stopped: bool,
}

impl PinoApp {
    /// Membuat aplikasi dari konteks eframe dan host audio.
    pub fn new(cc: &eframe::CreationContext<'_>, audio: Box<dyn AudioControl>) -> Self {
        cc.egui_ctx.set_theme(egui::ThemePreference::Dark);
        cc.egui_ctx.request_repaint();
        let audio_status = audio.status();
        Self {
            theme: Theme::dark(),
            keyboard: KeyboardWidget::new(KeyboardConfig::default()),
            input: InputController::new(),
            audio,
            audio_status,
            pending_audio: Vec::new(),
            window_focused: true,
            first_frame_painted: false,
            shutdown_started: None,
            shutdown_stopped: false,
        }
    }

    fn paint_shell(&self, ui: &mut egui::Ui, window_rect: Rect) -> Rect {
        let theme = &self.theme;
        let painter = ui.painter();

        painter.rect_filled(window_rect, CornerRadius::ZERO, theme.window_bg);

        let top_height = TOP_BAR_HEIGHT.min(window_rect.height());
        let footer_height = FOOTER_HEIGHT.min((window_rect.height() - top_height).max(0.0));
        let top_rect = Rect::from_min_size(window_rect.min, vec2(window_rect.width(), top_height));
        let footer_rect = Rect::from_min_max(
            pos2(window_rect.left(), window_rect.bottom() - footer_height),
            window_rect.max,
        );
        let stage_rect = Rect::from_min_max(
            pos2(window_rect.left(), top_rect.bottom()),
            pos2(window_rect.right(), footer_rect.top()),
        );

        painter.rect_filled(stage_rect, CornerRadius::ZERO, theme.stage_bg);

        let band = keyboard_band_rect(stage_rect, window_rect.height());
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
                .intersect(stage_rect);
            painter.rect_filled(glow, CornerRadius::same(24), color);
        }

        painter.rect_filled(top_rect, CornerRadius::ZERO, theme.top_bar_bg);
        painter.rect_filled(
            Rect::from_min_max(pos2(top_rect.left(), top_rect.bottom() - 1.0), top_rect.max),
            CornerRadius::ZERO,
            theme.divider,
        );
        painter.rect_filled(footer_rect, CornerRadius::ZERO, theme.footer_bg);
        painter.rect_filled(
            Rect::from_min_max(
                footer_rect.min,
                pos2(footer_rect.right(), footer_rect.top() + 1.0),
            ),
            CornerRadius::ZERO,
            theme.divider,
        );

        let mark_center = pos2(top_rect.left() + SIDE_PADDING, top_rect.center().y);
        painter.circle_filled(mark_center, 5.0, theme.accent);
        painter.text(
            pos2(mark_center.x + 15.0, top_rect.center().y),
            Align2::LEFT_CENTER,
            strings::APP_NAME,
            FontId::proportional(21.0),
            theme.text_primary,
        );

        let status_font = FontId::proportional(13.0);
        let status_galley = painter.layout_no_wrap(
            self.audio_status.label().to_owned(),
            status_font,
            theme.text_secondary,
        );
        let dot_radius = 4.0;
        let gap = 9.0;
        let pad_x = 14.0;
        let pill_height = 30.0;
        let pill_width = pad_x * 2.0 + dot_radius * 2.0 + gap + status_galley.size().x;
        let pill = Rect::from_min_size(
            pos2(
                top_rect.right() - SIDE_PADDING - pill_width,
                top_rect.center().y - pill_height / 2.0,
            ),
            vec2(pill_width, pill_height),
        );
        painter.rect_filled(pill, CornerRadius::same(15), theme.status_pill_bg);
        painter.rect_stroke(
            pill,
            CornerRadius::same(15),
            Stroke::new(1.0, theme.status_pill_border),
            StrokeKind::Inside,
        );
        let dot_center = pos2(pill.left() + pad_x + dot_radius, pill.center().y);
        painter.circle_filled(dot_center, dot_radius + 2.0, theme.status_dot_halo);
        painter.circle_filled(dot_center, dot_radius, theme.status_dot);
        painter.galley(
            pos2(
                dot_center.x + dot_radius + gap,
                pill.center().y - status_galley.size().y / 2.0,
            ),
            status_galley,
            theme.text_secondary,
        );

        if let Some(message) = self.audio_status.detail() {
            paint_audio_error(painter, stage_rect, theme, message);
        }

        painter.text(
            footer_rect.center(),
            Align2::CENTER_CENTER,
            strings::FOOTER_HINT,
            FontId::proportional(12.0),
            theme.text_muted,
        );

        stage_rect
    }

    fn poll_audio(&mut self) -> bool {
        let status = self.audio.status();
        if status == self.audio_status {
            if self.audio_status.is_loading() {
                self.purge_expired_pending();
            }
            return false;
        }
        if status.is_ready() {
            let now = Instant::now();
            let max_age = Duration::from_millis(PENDING_AUDIO_MAX_AGE_MS);
            let pending = std::mem::take(&mut self.pending_audio);
            for (queued, message) in pending {
                if now.saturating_duration_since(queued) <= max_age {
                    self.audio.send(message);
                }
            }
        } else if status.is_failed() {
            self.pending_audio.clear();
        }
        self.audio_status = status;
        true
    }

    fn purge_expired_pending(&mut self) {
        let now = Instant::now();
        let max_age = Duration::from_millis(PENDING_AUDIO_MAX_AGE_MS);
        self.pending_audio
            .retain(|(queued, _)| now.saturating_duration_since(*queued) <= max_age);
    }

    fn send_audio(&mut self, messages: Vec<AudioMessage>) {
        for message in messages {
            if self.audio_status.is_ready() {
                self.audio.send(message);
            } else if self.audio_status.is_loading() {
                self.pending_audio.push((Instant::now(), message));
            }
        }
    }
}

impl Drop for PinoApp {
    fn drop(&mut self) {
        if !self.shutdown_stopped {
            let _ = self.input.stop();
            self.audio.stop();
        }
    }
}

impl eframe::App for PinoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let close_requested = ui.ctx().input(|input| input.viewport().close_requested());
        if self.shutdown_started.is_none() && close_requested {
            self.shutdown_started = Some(Instant::now());
            let messages = self.input.stop();
            if self.audio_status.is_ready() {
                for message in messages {
                    self.audio.send(message);
                }
            }
            self.pending_audio.clear();
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        if let Some(started) = self.shutdown_started {
            if !self.shutdown_stopped {
                let elapsed = started.elapsed();
                let fade = Duration::from_millis(SHUTDOWN_FADE_MS);
                if elapsed >= fade {
                    self.audio.stop();
                    self.shutdown_stopped = true;
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                } else {
                    if close_requested {
                        ui.ctx()
                            .send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    }
                    ui.ctx().request_repaint_after(fade - elapsed);
                }
            }
        }

        let status_changed = if self.shutdown_started.is_none() {
            self.poll_audio()
        } else {
            false
        };

        let window_rect = ui.max_rect();
        let stage_rect = self.paint_shell(ui, window_rect);
        let band_rect = keyboard_band_rect(stage_rect, window_rect.height());
        let layout = KeyboardLayout::from_area(band_rect);

        if self.shutdown_started.is_none() {
            let keys_allowed = keyboard_keys_allowed(ui, &layout);
            let time = ui.input(|input| input.time);
            let events = ui.input(|input| input.events.clone());
            let translated = translate_egui_events(&events, time);
            let mut messages = Vec::new();
            for event in translated {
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

        let pressed: BTreeSet<NoteId> = natural_14()
            .into_iter()
            .filter(|note| self.input.is_pressed(*note))
            .collect();
        let _output = self.keyboard.show(ui, &layout, &pressed, &self.theme);

        if !self.first_frame_painted {
            self.first_frame_painted = true;
            ui.ctx().request_repaint();
        }
        if status_changed {
            ui.ctx().request_repaint();
        }
        if self.shutdown_started.is_none() {
            ui.ctx()
                .request_repaint_after(Duration::from_millis(AUDIO_STATUS_POLL_MS));
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.theme.window_bg.to_normalized_gamma_f32()
    }
}

fn paint_audio_error(painter: &Painter, stage_rect: Rect, theme: &Theme, message: &str) {
    let max_width = (stage_rect.width() - 2.0 * SIDE_MARGIN).max(1.0);
    let text_width = (max_width - 28.0).max(1.0);
    let galley = painter.layout(
        message.to_owned(),
        FontId::proportional(12.5),
        theme.text_secondary,
        text_width,
    );
    let banner = Rect::from_min_size(
        pos2(stage_rect.left() + SIDE_MARGIN, stage_rect.top() + 14.0),
        vec2(max_width, galley.size().y + 20.0),
    );
    painter.rect_filled(banner, CornerRadius::same(10), theme.status_pill_bg);
    painter.rect_stroke(
        banner,
        CornerRadius::same(10),
        Stroke::new(1.0, theme.status_pill_border),
        StrokeKind::Inside,
    );
    painter.galley(
        pos2(banner.left() + 14.0, banner.top() + 10.0),
        galley,
        theme.text_secondary,
    );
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
