//! Status audio, anti-kedip, prioritas elemen atas, dan penggambarannya.

use std::time::{Duration, Instant};

use eframe::egui::{
    pos2, vec2, Color32, CornerRadius, FontId, Painter, Rect, Sense, Shape, Stroke, StrokeKind, Ui,
};

use crate::keyboard::SIDE_MARGIN;
use crate::strings;
use crate::theme::Theme;

/// Sample rate target host audio (FR-AUD-001).
pub const TARGET_SAMPLE_RATE: u32 = 48_000;
/// Ukuran buffer utama.
pub const PRIMARY_BUFFER_FRAMES: u32 = 256;
/// Ukuran buffer fallback (FR-DIA-001 status Terbatas).
pub const FALLBACK_BUFFER_FRAMES: u32 = 512;
/// Status Siap/Terbatas baru ditampilkan setelah stabil selama ini.
pub const STATUS_STABLE_MS: u64 = 300;

/// Status audio yang ditampilkan di top bar dan banner.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum AudioStatus {
    /// Sample dan stream audio sedang dimuat di thread terpisah.
    #[default]
    Loading,
    /// Stream audio berjalan pada format target.
    Ready,
    /// Stream berjalan dengan buffer fallback atau sample rate berbeda.
    Limited,
    /// Audio gagal; pesan berisi tindakan yang dapat dilakukan pengguna.
    Failed(String),
}

impl AudioStatus {
    /// Label utama status untuk top bar.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Loading => strings::AUDIO_LOADING,
            Self::Ready => strings::AUDIO_READY,
            Self::Limited => strings::AUDIO_LIMITED,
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

    /// `true` bila event audio dapat dikirim sekarang (termasuk mode terbatas).
    pub fn is_ready(&self) -> bool {
        matches!(self, Self::Ready | Self::Limited)
    }

    /// `true` bila audio masih dimuat.
    pub fn is_loading(&self) -> bool {
        matches!(self, Self::Loading)
    }

    /// `true` bila stream berjalan dengan konfigurasi terbatas.
    pub fn is_limited(&self) -> bool {
        matches!(self, Self::Limited)
    }

    /// `true` bila audio gagal.
    pub fn is_failed(&self) -> bool {
        matches!(self, Self::Failed(_))
    }

    /// Bentuk ikon status agar tidak hanya dibedakan lewat warna.
    pub fn icon(&self) -> StatusIcon {
        match self {
            Self::Loading => StatusIcon::Ring,
            Self::Ready => StatusIcon::Dot,
            Self::Limited => StatusIcon::Triangle,
            Self::Failed(_) => StatusIcon::Cross,
        }
    }

    /// Warna titik/ikon status pada tema tertentu.
    pub fn dot_color(&self, theme: &Theme) -> Color32 {
        match self {
            Self::Loading => theme.status_loading_dot,
            Self::Ready => theme.status_ready_dot,
            Self::Limited => theme.status_limited_dot,
            Self::Failed(_) => theme.status_error_dot,
        }
    }
}

/// Bentuk ikon status yang berbeda tiap status.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusIcon {
    Ring,
    Dot,
    Triangle,
    Cross,
}

/// State engine yang relevan untuk pemetaan snapshot tanpa dependensi audio-io.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotState {
    Stopped,
    Running,
    Error,
}

/// Data HostSnapshot yang dipakai UI untuk menentukan status terbatas/error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioSnapshot {
    pub state: SnapshotState,
    pub sample_rate: u32,
    pub buffer_frames: u32,
}

/// Memetakan snapshot host ke status UI dari data yang benar-benar tersedia.
pub fn status_from_snapshot(snapshot: AudioSnapshot, error_message: &str) -> AudioStatus {
    match snapshot.state {
        SnapshotState::Stopped => AudioStatus::Loading,
        SnapshotState::Error => AudioStatus::Failed(error_message.to_string()),
        SnapshotState::Running => {
            let limited = snapshot.buffer_frames == FALLBACK_BUFFER_FRAMES
                || (snapshot.sample_rate != 0 && snapshot.sample_rate != TARGET_SAMPLE_RATE);
            if limited {
                AudioStatus::Limited
            } else {
                AudioStatus::Ready
            }
        }
    }
}

/// Penstabil status: error dan Memuat→Siap langsung tampil, Siap↔Terbatas menunggu 300 ms.
#[derive(Clone, Debug)]
pub struct StatusStabilizer {
    displayed: AudioStatus,
    pending: Option<(AudioStatus, Instant)>,
}

impl StatusStabilizer {
    pub fn new(initial: AudioStatus) -> Self {
        Self {
            displayed: initial,
            pending: None,
        }
    }

    pub fn displayed(&self) -> &AudioStatus {
        &self.displayed
    }

    pub fn pending_deadline(&self) -> Option<Instant> {
        self.pending
            .as_ref()
            .map(|(_, since)| *since + Duration::from_millis(STATUS_STABLE_MS))
    }

    /// Memperbarui status mentah; mengembalikan `true` bila tampilan berubah.
    pub fn update(&mut self, raw: &AudioStatus, now: Instant) -> bool {
        if *raw == self.displayed {
            self.pending = None;
            return false;
        }
        let ready_limited = matches!(
            (&self.displayed, raw),
            (AudioStatus::Ready, AudioStatus::Limited) | (AudioStatus::Limited, AudioStatus::Ready)
        );
        if !ready_limited {
            self.pending = None;
            self.displayed = raw.clone();
            return true;
        }
        let stable = Duration::from_millis(STATUS_STABLE_MS);
        match &self.pending {
            Some((pending, since)) if pending == raw => {
                if now.saturating_duration_since(*since) >= stable {
                    self.pending = None;
                    self.displayed = raw.clone();
                    true
                } else {
                    false
                }
            }
            _ => {
                self.pending = Some((raw.clone(), now));
                false
            }
        }
    }
}

/// Elemen yang boleh tampil di area atas stage (hanya satu per waktu).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopElement {
    AudioError,
    SettingsNotice,
    Onboarding,
    None,
}

/// Prioritas elemen atas: banner error audio, notifikasi pengaturan, kartu onboarding.
pub const fn select_top_element(
    audio_failed: bool,
    has_notice: bool,
    onboarding_visible: bool,
) -> TopElement {
    if audio_failed {
        TopElement::AudioError
    } else if has_notice {
        TopElement::SettingsNotice
    } else if onboarding_visible {
        TopElement::Onboarding
    } else {
        TopElement::None
    }
}

/// Menggambar pill status audio di top bar dan mengembalikan rect pill.
pub fn paint_status_pill(
    painter: &Painter,
    top_rect: Rect,
    right_padding: f32,
    theme: &Theme,
    status: &AudioStatus,
) -> Rect {
    let status_font = FontId::proportional(13.0);
    let status_galley =
        painter.layout_no_wrap(status.label().to_owned(), status_font, theme.text_secondary);
    let dot_radius = 4.0;
    let gap = 9.0;
    let pad_x = 14.0;
    let pill_height = 30.0;
    let pill_width = pad_x * 2.0 + dot_radius * 2.0 + gap + status_galley.size().x;
    let pill = Rect::from_min_size(
        pos2(
            top_rect.right() - right_padding - pill_width,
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
    let dot_color = status.dot_color(theme);
    painter.circle_filled(
        dot_center,
        dot_radius + 2.5,
        Color32::from_rgba_unmultiplied(dot_color.r(), dot_color.g(), dot_color.b(), 45),
    );
    match status.icon() {
        StatusIcon::Ring => {
            painter.circle_stroke(dot_center, 3.2, Stroke::new(1.6, dot_color));
        }
        StatusIcon::Dot => {
            painter.circle_filled(dot_center, dot_radius, dot_color);
        }
        StatusIcon::Triangle => {
            let points = vec![
                pos2(dot_center.x, dot_center.y - 4.5),
                pos2(dot_center.x + 4.5, dot_center.y + 3.8),
                pos2(dot_center.x - 4.5, dot_center.y + 3.8),
            ];
            painter.add(Shape::convex_polygon(points, dot_color, Stroke::NONE));
        }
        StatusIcon::Cross => {
            let offset = 3.2;
            let stroke = Stroke::new(2.0, dot_color);
            painter.line_segment(
                [
                    pos2(dot_center.x - offset, dot_center.y - offset),
                    pos2(dot_center.x + offset, dot_center.y + offset),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    pos2(dot_center.x - offset, dot_center.y + offset),
                    pos2(dot_center.x + offset, dot_center.y - offset),
                ],
                stroke,
            );
        }
    }
    painter.galley(
        pos2(
            dot_center.x + dot_radius + gap,
            pill.center().y - status_galley.size().y / 2.0,
        ),
        status_galley,
        theme.text_secondary,
    );
    pill
}

/// Menggambar tombol kecil "Bantuan" di top bar.
pub fn paint_help_button(painter: &Painter, rect: Rect, theme: &Theme, hovered: bool) {
    let fill = if hovered {
        theme.button_hover_bg
    } else {
        theme.button_bg
    };
    painter.rect_filled(rect, CornerRadius::same(15), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(15),
        Stroke::new(1.0, theme.button_border),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        eframe::egui::Align2::CENTER_CENTER,
        strings::HELP_BUTTON,
        FontId::proportional(12.5),
        theme.text_secondary,
    );
}

/// Banner error audio dengan tombol "Coba lagi"; mengembalikan `true` bila diklik.
pub fn show_error_banner(ui: &mut Ui, stage_rect: Rect, theme: &Theme, message: &str) -> bool {
    show_banner(
        ui,
        stage_rect,
        theme,
        message,
        strings::RETRY_BUTTON,
        "pino-audio-retry",
        true,
    )
}

/// Notifikasi pengaturan non-blocking dengan tombol "Tutup".
pub fn show_notice_banner(ui: &mut Ui, stage_rect: Rect, theme: &Theme, message: &str) -> bool {
    show_banner(
        ui,
        stage_rect,
        theme,
        message,
        strings::DISMISS_BUTTON,
        "pino-settings-dismiss",
        false,
    )
}

fn show_banner(
    ui: &mut Ui,
    stage_rect: Rect,
    theme: &Theme,
    message: &str,
    action_label: &str,
    action_id: &str,
    is_error: bool,
) -> bool {
    let painter = ui.painter().clone();
    let max_width = (stage_rect.width() - 2.0 * SIDE_MARGIN).max(1.0);
    let button_width = 92.0;
    let button_height = 30.0;
    let pad = 14.0;
    let gap = 12.0;
    let text_width = (max_width - 2.0 * pad - button_width - gap).max(1.0);
    let galley = painter.layout(
        message.to_owned(),
        FontId::proportional(12.5),
        theme.text_secondary,
        text_width,
    );
    let banner_height = (galley.size().y.max(button_height) + 2.0 * 10.0).max(50.0);
    let banner = Rect::from_min_size(
        pos2(stage_rect.left() + SIDE_MARGIN, stage_rect.top() + 14.0),
        vec2(max_width, banner_height),
    );
    let button_rect = Rect::from_min_size(
        pos2(
            banner.right() - pad - button_width,
            banner.center().y - button_height / 2.0,
        ),
        vec2(button_width, button_height),
    );
    let response = ui.interact(button_rect, ui.make_persistent_id(action_id), Sense::CLICK);
    let border = if is_error {
        theme.status_error_dot
    } else {
        theme.card_border
    };
    painter.rect_filled(banner, CornerRadius::same(10), theme.card_bg);
    painter.rect_stroke(
        banner,
        CornerRadius::same(10),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    painter.galley(
        pos2(
            banner.left() + pad,
            banner.center().y - galley.size().y / 2.0,
        ),
        galley,
        theme.text_secondary,
    );
    let button_fill = if response.hovered() {
        theme.accent_hover
    } else {
        theme.accent
    };
    painter.rect_filled(button_rect, CornerRadius::same(8), button_fill);
    painter.text(
        button_rect.center(),
        eframe::egui::Align2::CENTER_CENTER,
        action_label,
        FontId::proportional(13.0),
        theme.accent_text,
    );
    response.clicked()
}
