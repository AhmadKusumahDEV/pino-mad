//! Kartu onboarding, layout murni di atas keyboard, dan aturan selesainya.

use eframe::egui::{pos2, vec2, Align2, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, Ui};

use crate::input::AudioMessage;
use crate::keyboard::SIDE_MARGIN;
use crate::status::{AudioStatus, TopElement};
use crate::strings;
use crate::theme::Theme;

/// Lebar maksimum kartu onboarding.
pub const ONBOARDING_MAX_WIDTH: f32 = 560.0;
/// Tinggi tetap kartu onboarding.
pub const ONBOARDING_CARD_HEIGHT: f32 = 180.0;
/// Jarak minimum kartu dari tepi stage dan keyboard.
pub const ONBOARDING_EDGE_MARGIN: f32 = 16.0;
/// Padding horizontal isi kartu.
pub const ONBOARDING_PADDING_X: f32 = 24.0;
/// Padding atas isi kartu.
pub const ONBOARDING_PADDING_Y: f32 = 16.0;
/// Tinggi area judul.
pub const ONBOARDING_TITLE_HEIGHT: f32 = 26.0;
/// Tinggi satu baris poin.
pub const ONBOARDING_POINT_HEIGHT: f32 = 20.0;
/// Jarak antarbaris poin.
pub const ONBOARDING_POINT_GAP: f32 = 4.0;
/// Jarak judul ke poin pertama.
pub const ONBOARDING_TITLE_GAP: f32 = 6.0;
/// Jarak poin terakhir ke tombol.
pub const ONBOARDING_BUTTON_GAP: f32 = 12.0;
/// Lebar tombol aksen.
pub const ONBOARDING_BUTTON_WIDTH: f32 = 150.0;
/// Tinggi tombol aksen.
pub const ONBOARDING_BUTTON_HEIGHT: f32 = 34.0;
/// Ukuran font judul.
pub const ONBOARDING_TITLE_SIZE: f32 = 19.0;
/// Ukuran font poin.
pub const ONBOARDING_POINT_SIZE: f32 = 13.5;
/// Ukuran font tombol.
pub const ONBOARDING_BUTTON_SIZE: f32 = 14.0;
/// Indentasi teks poin dari kiri baris (setelah penanda).
pub const ONBOARDING_MARKER_INSET: f32 = 16.0;

/// Rect yang dihitung murni untuk kartu onboarding.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OnboardingLayout {
    pub card: Rect,
    pub title_rect: Rect,
    pub point_rects: [Rect; 3],
    pub button_rect: Rect,
}

/// Menyusun kartu di area kosong antara top bar dan keyboard.
pub fn onboarding_layout(stage: Rect, keyboard_band: Rect) -> Option<OnboardingLayout> {
    let width = ONBOARDING_MAX_WIDTH.min((stage.width() - 2.0 * SIDE_MARGIN).max(0.0));
    if width < 280.0 {
        return None;
    }
    let available_top = stage.top() + ONBOARDING_EDGE_MARGIN;
    let available_bottom = keyboard_band.top() - ONBOARDING_EDGE_MARGIN;
    let available_height = available_bottom - available_top;
    if available_height < ONBOARDING_CARD_HEIGHT {
        return None;
    }
    let card_x = stage.center().x - width / 2.0;
    let card_y = available_top + (available_height - ONBOARDING_CARD_HEIGHT) / 2.0;
    let card = Rect::from_min_size(pos2(card_x, card_y), vec2(width, ONBOARDING_CARD_HEIGHT));
    let inner_x = card.left() + ONBOARDING_PADDING_X;
    let inner_width = (card.width() - 2.0 * ONBOARDING_PADDING_X).max(0.0);
    let title_rect = Rect::from_min_size(
        pos2(inner_x, card.top() + ONBOARDING_PADDING_Y),
        vec2(inner_width, ONBOARDING_TITLE_HEIGHT),
    );
    let mut y = title_rect.bottom() + ONBOARDING_TITLE_GAP;
    let point_rects = std::array::from_fn(|_| {
        let rect =
            Rect::from_min_size(pos2(inner_x, y), vec2(inner_width, ONBOARDING_POINT_HEIGHT));
        y = rect.bottom() + ONBOARDING_POINT_GAP;
        rect
    });
    let button_rect = Rect::from_min_size(
        pos2(inner_x, point_rects[2].bottom() + ONBOARDING_BUTTON_GAP),
        vec2(
            ONBOARDING_BUTTON_WIDTH.min(inner_width),
            ONBOARDING_BUTTON_HEIGHT,
        ),
    );
    Some(OnboardingLayout {
        card,
        title_rect,
        point_rects,
        button_rect,
    })
}

/// Menggambar kartu onboarding; mengembalikan `true` bila tombol diklik.
pub fn show_onboarding_card(ui: &mut Ui, layout: &OnboardingLayout, theme: &Theme) -> bool {
    let painter = ui.painter().clone();
    painter.rect_filled(layout.card, CornerRadius::same(14), theme.card_bg);
    painter.rect_stroke(
        layout.card,
        CornerRadius::same(14),
        Stroke::new(1.0, theme.card_border),
        StrokeKind::Inside,
    );

    let title = painter.layout(
        strings::ONBOARDING_TITLE.to_owned(),
        FontId::proportional(ONBOARDING_TITLE_SIZE),
        theme.text_primary,
        layout.title_rect.width(),
    );
    painter.galley(layout.title_rect.left_top(), title, theme.text_primary);

    for (index, row) in layout.point_rects.iter().enumerate() {
        let marker = pos2(row.left() + 4.0, row.center().y);
        painter.circle_filled(marker, 2.5, theme.accent);
        let text = painter.layout(
            strings::ONBOARDING_POINTS[index].to_owned(),
            FontId::proportional(ONBOARDING_POINT_SIZE),
            theme.text_secondary,
            (row.width() - ONBOARDING_MARKER_INSET).max(1.0),
        );
        painter.galley(
            pos2(
                row.left() + ONBOARDING_MARKER_INSET,
                row.center().y - text.size().y / 2.0,
            ),
            text,
            theme.text_secondary,
        );
    }

    let response = ui.interact(
        layout.button_rect,
        ui.make_persistent_id("pino-onboarding-start"),
        Sense::CLICK,
    );
    let fill = if response.hovered() {
        theme.accent_hover
    } else {
        theme.accent
    };
    painter.rect_filled(layout.button_rect, CornerRadius::same(8), fill);
    painter.text(
        layout.button_rect.center(),
        Align2::CENTER_CENTER,
        strings::ONBOARDING_START_BUTTON,
        FontId::proportional(ONBOARDING_BUTTON_SIZE),
        theme.accent_text,
    );
    response.clicked()
}

/// State onboarding yang terpisah dari flag persisten.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnboardingState {
    visible: bool,
    completed: bool,
}

impl OnboardingState {
    pub fn new(completed: bool) -> Self {
        Self {
            visible: !completed,
            completed,
        }
    }

    pub const fn is_visible(&self) -> bool {
        self.visible
    }

    pub const fn is_completed(&self) -> bool {
        self.completed
    }

    /// Menyelesaikan onboarding; `true` bila flag persisten berubah.
    pub fn complete_by_user(&mut self) -> bool {
        if !self.visible {
            return false;
        }
        self.visible = false;
        let changed = !self.completed;
        self.completed = true;
        changed
    }

    /// Menyelesaikan onboarding karena NoteOn benar-benar terkirim ke audio.
    pub fn complete_by_note(&mut self) -> bool {
        if !self.visible {
            return false;
        }
        self.complete_by_user()
    }

    /// Menampilkan kartu lagi tanpa mengubah flag persisten.
    pub fn show_again(&mut self) {
        self.visible = true;
    }
}

/// NoteOn hanya menyelesaikan onboarding bila benar-benar dikirim ke audio siap.
pub fn note_on_should_complete(status: &AudioStatus, message: &AudioMessage) -> bool {
    status.is_ready() && matches!(message, AudioMessage::NoteOn { .. })
}

/// Escape hanya menutup kartu saat kartu benar-benar tampil di area atas.
pub fn escape_completes_onboarding(escape_pressed: bool, top_element: TopElement) -> bool {
    escape_pressed && top_element == TopElement::Onboarding
}
