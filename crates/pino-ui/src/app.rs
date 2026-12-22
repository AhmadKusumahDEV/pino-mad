//! Layar utama Pino: top bar, stage dengan keyboard, dan footer.

use std::collections::BTreeSet;

use eframe::egui::{self, pos2, vec2, Align2, CornerRadius, FontId, Rect, Stroke, StrokeKind};
use pino_core::NoteId;

use crate::keyboard::{
    keyboard_band_height, KeyboardConfig, KeyboardEvent, KeyboardLayout, KeyboardWidget,
    SIDE_MARGIN,
};
use crate::strings;
use crate::theme::Theme;

/// Tinggi top bar layar utama (docs/02 §3.1: 48–56 px).
pub const TOP_BAR_HEIGHT: f32 = 52.0;

/// Tinggi footer tipis layar utama.
pub const FOOTER_HEIGHT: f32 = 28.0;

const SIDE_PADDING: f32 = 28.0;
const KEYBOARD_BOTTOM_INSET: f32 = 18.0;

/// Status audio yang ditampilkan di top bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AudioStatus {
    /// Belum ada host audio yang tersambung pada tahap UI ini.
    #[default]
    NotConnected,
}

impl AudioStatus {
    /// Teks status yang jujur untuk ditampilkan ke pengguna.
    pub const fn label(self) -> &'static str {
        match self {
            Self::NotConnected => strings::AUDIO_NOT_CONNECTED,
        }
    }
}

/// Aplikasi egui Pino.
#[derive(Clone, Debug)]
pub struct PinoApp {
    theme: Theme,
    keyboard: KeyboardWidget,
    pressed_notes: BTreeSet<NoteId>,
    audio_status: AudioStatus,
}

impl PinoApp {
    /// Membuat aplikasi dari konteks eframe.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_theme(egui::ThemePreference::Dark);
        Self::default()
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

        painter.text(
            footer_rect.center(),
            Align2::CENTER_CENTER,
            strings::FOOTER_HINT,
            FontId::proportional(12.0),
            theme.text_muted,
        );

        stage_rect
    }
}

impl Default for PinoApp {
    fn default() -> Self {
        Self {
            theme: Theme::dark(),
            keyboard: KeyboardWidget::new(KeyboardConfig::default()),
            pressed_notes: BTreeSet::new(),
            audio_status: AudioStatus::NotConnected,
        }
    }
}

impl eframe::App for PinoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let window_rect = ui.max_rect();
        let stage_rect = self.paint_shell(ui, window_rect);
        let band_rect = keyboard_band_rect(stage_rect, window_rect.height());
        let layout = KeyboardLayout::from_area(band_rect);
        let output = self
            .keyboard
            .show(ui, &layout, &self.pressed_notes, &self.theme);

        let mut changed = false;
        for event in output.events {
            match event {
                KeyboardEvent::Press(note) => changed |= self.pressed_notes.insert(note),
                KeyboardEvent::Release(note) => changed |= self.pressed_notes.remove(&note),
            }
        }
        if changed {
            ui.ctx().request_repaint();
        }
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
