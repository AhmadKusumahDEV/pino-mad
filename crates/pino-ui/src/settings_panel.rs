//! Panel pengaturan: layout murni, format nilai, dan kontrol panel.

use eframe::egui::{
    self, pos2, vec2, Align2, AreaState, Color32, CornerRadius, FontId, Id, Key, LayerId, Layout,
    Margin, Order, Painter, Pos2, Rect, Response, ScrollArea, Sense, Stroke, StrokeKind, Ui,
    UiBuilder,
};
use pino_core::settings::{
    VelocityCurve as CoreVelocityCurve, MAX_COMPUTER_VELOCITY, MAX_MASTER_DB, MAX_REVERB,
    MIN_COMPUTER_VELOCITY, MIN_MASTER_DB, MIN_REVERB,
};
use pino_core::Theme as ThemePreference;
use pino_input::VelocityCurve as InputVelocityCurve;

use crate::contracts::SettingsControl;
use crate::strings;
use crate::theme::Theme;

/// Lebar sheet pengaturan pada window normal.
pub const SETTINGS_PANEL_WIDTH: f32 = 360.0;
/// Window di bawah lebar ini memakai overlay penuh.
pub const SETTINGS_FULL_OVERLAY_WIDTH: f32 = 460.0;
/// Padding kiri-kanan isi panel.
pub const SETTINGS_PANEL_PADDING: f32 = 20.0;
/// Tinggi header panel.
pub const SETTINGS_HEADER_HEIGHT: f32 = 54.0;
/// Ukuran tombol tutup X.
pub const SETTINGS_CLOSE_BUTTON_SIZE: f32 = 30.0;
/// Lebar tombol "Pengaturan" di top bar.
pub const SETTINGS_BUTTON_WIDTH: f32 = 94.0;
/// Lebar tombol "Bantuan" di top bar.
pub const HELP_BUTTON_WIDTH: f32 = 78.0;
/// Tinggi tombol top bar.
pub const TOP_BAR_BUTTON_HEIGHT: f32 = 30.0;
/// Jarak antartombol top bar.
pub const TOP_BAR_BUTTON_GAP: f32 = 10.0;
/// Radius pegangan slider.
pub const SLIDER_HANDLE_RADIUS: f32 = 8.0;
/// Jarak atas isi gulir dari garis header.
pub const SETTINGS_CONTENT_TOP_PADDING: f32 = 14.0;

/// Id stabil tombol Pengaturan di top bar.
pub const SETTINGS_BUTTON_ID: &str = "pino-settings-toggle";
/// Id layer panel pengaturan.
pub const PANEL_LAYER_ID: &str = "pino-settings-layer";
/// Id backdrop panel.
pub const BACKDROP_ID: &str = "pino-settings-backdrop";
/// Id tombol tutup panel.
pub const CLOSE_BUTTON_ID: &str = "pino-settings-close";
/// Id slider volume.
pub const VOLUME_SLIDER_ID: &str = "pino-settings-volume";
/// Id slider reverb.
pub const REVERB_SLIDER_ID: &str = "pino-settings-reverb";
/// Id pilihan kurva lembut.
pub const CURVE_SOFT_ID: &str = "pino-settings-curve-soft";
/// Id pilihan kurva linear.
pub const CURVE_LINEAR_ID: &str = "pino-settings-curve-linear";
/// Id pilihan kurva keras.
pub const CURVE_HARD_ID: &str = "pino-settings-curve-hard";
/// Id slider kekuatan tekan.
pub const VELOCITY_SLIDER_ID: &str = "pino-settings-velocity";
/// Id pilihan tema sistem.
pub const THEME_SYSTEM_ID: &str = "pino-settings-theme-system";
/// Id pilihan tema terang.
pub const THEME_LIGHT_ID: &str = "pino-settings-theme-light";
/// Id pilihan tema gelap.
pub const THEME_DARK_ID: &str = "pino-settings-theme-dark";
/// Id saklar label nada.
pub const NOTE_LABELS_ID: &str = "pino-settings-note-labels";
/// Id saklar label tombol.
pub const KEY_LABELS_ID: &str = "pino-settings-key-labels";
/// Id tombol reset pengaturan.
pub const RESET_BUTTON_ID: &str = "pino-settings-reset";
/// Id tombol konfirmasi reset.
pub const RESET_CONFIRM_ID: &str = "pino-settings-reset-confirm";
/// Id tombol batal reset.
pub const RESET_CANCEL_ID: &str = "pino-settings-reset-cancel";

/// Rect panel untuk satu ukuran window, dihitung murni.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SettingsPanelLayout {
    pub backdrop: Rect,
    pub panel: Rect,
    pub header: Rect,
    pub close_button: Rect,
    pub content: Rect,
    pub full_overlay: bool,
}

/// Menghitung sheet kanan; window sempit memakai overlay penuh.
pub fn settings_panel_layout(window_rect: Rect, top_bar: Rect) -> SettingsPanelLayout {
    let full_overlay = window_rect.width() < SETTINGS_FULL_OVERLAY_WIDTH;
    let backdrop = if full_overlay {
        window_rect
    } else {
        let top = top_bar.bottom().min(window_rect.bottom());
        Rect::from_min_max(pos2(window_rect.left(), top), window_rect.max)
    };
    let panel = if full_overlay {
        window_rect
    } else {
        let width = SETTINGS_PANEL_WIDTH.min(window_rect.width());
        Rect::from_min_max(
            pos2(window_rect.right() - width, backdrop.top()),
            window_rect.max,
        )
    };
    let header_height = SETTINGS_HEADER_HEIGHT.min(panel.height());
    let header = Rect::from_min_size(panel.min, vec2(panel.width(), header_height));
    let close_size = SETTINGS_CLOSE_BUTTON_SIZE
        .min(header_height)
        .min(panel.width());
    let close_button = Rect::from_center_size(
        pos2(
            header.right() - SETTINGS_PANEL_PADDING - close_size / 2.0,
            header.center().y,
        ),
        vec2(close_size, close_size),
    );
    let content = Rect::from_min_max(
        pos2(panel.left() + SETTINGS_PANEL_PADDING, header.bottom()),
        pos2(
            panel.right() - SETTINGS_PANEL_PADDING,
            (panel.bottom() - SETTINGS_PANEL_PADDING).max(header.bottom()),
        ),
    );
    SettingsPanelLayout {
        backdrop,
        panel,
        header,
        close_button,
        content,
        full_overlay,
    }
}

/// Rect tombol Pengaturan dan Bantuan di top bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TopBarButtons {
    pub settings: Rect,
    pub help: Rect,
}

/// Menyusun tombol top bar di kiri pill status.
pub fn top_bar_buttons(top_bar: Rect, status_pill_left: f32) -> TopBarButtons {
    let top = top_bar.center().y - TOP_BAR_BUTTON_HEIGHT / 2.0;
    let help = Rect::from_min_size(
        pos2(
            status_pill_left - TOP_BAR_BUTTON_GAP - HELP_BUTTON_WIDTH,
            top,
        ),
        vec2(HELP_BUTTON_WIDTH, TOP_BAR_BUTTON_HEIGHT),
    );
    let settings = Rect::from_min_size(
        pos2(
            help.left() - TOP_BAR_BUTTON_GAP - SETTINGS_BUTTON_WIDTH,
            top,
        ),
        vec2(SETTINGS_BUTTON_WIDTH, TOP_BAR_BUTTON_HEIGHT),
    );
    TopBarButtons { settings, help }
}

/// Menggambar tombol Pengaturan dengan gaya yang sama seperti Bantuan.
pub fn paint_settings_button(
    painter: &Painter,
    rect: Rect,
    theme: &Theme,
    hovered: bool,
    active: bool,
) {
    let fill = if hovered {
        theme.button_hover_bg
    } else {
        theme.button_bg
    };
    painter.rect_filled(rect, CornerRadius::same(15), fill);
    let (width, color) = if active {
        (2.0, theme.accent)
    } else {
        (1.0, theme.button_border)
    };
    painter.rect_stroke(
        rect,
        CornerRadius::same(15),
        Stroke::new(width, color),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        strings::SETTINGS_BUTTON,
        FontId::proportional(12.5),
        theme.text_secondary,
    );
}

/// Memetakan kurva velocity `pino-core` ke `pino-input`.
pub fn map_velocity_curve(curve: CoreVelocityCurve) -> InputVelocityCurve {
    match curve {
        CoreVelocityCurve::Soft => InputVelocityCurve::Soft,
        CoreVelocityCurve::Linear => InputVelocityCurve::Linear,
        CoreVelocityCurve::Hard => InputVelocityCurve::Hard,
    }
}

/// Memformat volume dalam dB; -60 dB tampil sebagai "Bisu".
pub fn format_volume_db(db: f32) -> String {
    let rounded = if db.is_finite() {
        db.round() as i32
    } else {
        -6
    };
    if rounded <= MIN_MASTER_DB as i32 {
        strings::MUTE_LABEL.to_owned()
    } else {
        format!("{rounded}{}", strings::DB_SUFFIX)
    }
}

/// Memformat fraksi 0–1 sebagai persen bulat.
pub fn format_percent(fraction: f32) -> String {
    let clamped = if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.0
    };
    format!(
        "{}{}",
        (clamped * 100.0).round() as i32,
        strings::PERCENT_SUFFIX
    )
}

/// Nilai slider dari posisi x, dijepit dan dibulatkan ke langkah.
pub fn slider_value_from_x(rect: Rect, x: f32, min: f32, max: f32, step: f32) -> f32 {
    let left = rect.left() + SLIDER_HANDLE_RADIUS;
    let right = rect.right() - SLIDER_HANDLE_RADIUS;
    let t = ((x - left) / (right - left).max(1.0)).clamp(0.0, 1.0);
    let raw = min + t * (max - min);
    if step > 0.0 {
        (min + ((raw - min) / step).round() * step).clamp(min, max)
    } else {
        raw.clamp(min, max)
    }
}

/// State kecil panel yang tidak persisten.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SettingsPanelState {
    pub reset_confirm: bool,
    pub scroll_to_confirm: bool,
}

/// Hasil satu frame panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SettingsPanelResponse {
    pub close_requested: bool,
    pub changed: bool,
}

fn settings_layer() -> LayerId {
    LayerId::new(Order::Foreground, Id::unique(PANEL_LAYER_ID))
}

/// Menandai layer panel tidak dapat berinteraksi saat panel tertutup.
pub fn hide_settings_layer(ctx: &egui::Context) {
    ctx.memory_mut(|memory| {
        memory.areas_mut().set_state(
            settings_layer(),
            AreaState {
                pivot_pos: Some(Pos2::ZERO),
                pivot: Align2::LEFT_TOP,
                size: Some(egui::Vec2::ZERO),
                interactable: false,
                last_became_visible_at: None,
            },
        );
    });
}

/// Escape polos (tanpa modifier/repeat) untuk menutup panel.
pub fn plain_escape_pressed(events: &[egui::Event]) -> bool {
    events.iter().any(|event| {
        matches!(
            event,
            egui::Event::Key {
                key: Key::Escape,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } if !(modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd)
        )
    })
}

/// `true` bila ada tekan pointer/touch di luar panel dan tombol Pengaturan.
pub fn outside_press_closes(events: &[egui::Event], panel: Rect, settings_button: Rect) -> bool {
    events.iter().any(|event| {
        let pos = match event {
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                ..
            } => *pos,
            egui::Event::Touch {
                phase: egui::TouchPhase::Start,
                pos,
                ..
            } => *pos,
            _ => return false,
        };
        !panel.contains(pos) && !settings_button.contains(pos)
    })
}

fn pointer_used(response: &Response) -> bool {
    response.is_pointer_button_down_on()
        || response.dragged()
        || response.clicked_by(egui::PointerButton::Primary)
}

fn click_response(ui: &mut Ui, rect: Rect, id: &str) -> Response {
    let response = ui.interact(rect, Id::unique(id), Sense::click());
    if pointer_used(&response) {
        response.surrender_focus();
    }
    response
}

fn focus_ring(
    painter: &Painter,
    rect: Rect,
    radius: CornerRadius,
    response: &Response,
    theme: &Theme,
) {
    if response.has_focus() {
        painter.rect_stroke(
            rect.shrink(2.0),
            radius,
            Stroke::new(2.0, theme.accent),
            StrokeKind::Inside,
        );
    }
}

fn text_row(ui: &mut Ui, text: &str, size: f32, color: Color32) {
    let width = ui.available_width();
    let painter = ui.painter().clone();
    let galley = painter.layout(text.to_owned(), FontId::proportional(size), color, width);
    let height = galley.size().y;
    let (_, rect) = ui.allocate_space(vec2(width, height));
    painter.galley(pos2(rect.left(), rect.top()), galley, color);
}

fn panel_button(
    ui: &mut Ui,
    rect: Rect,
    id: &str,
    theme: &Theme,
    label: &str,
    primary: bool,
) -> bool {
    let response = click_response(ui, rect, id);
    let clicked = response.clicked();
    let fill = match (primary, response.hovered()) {
        (true, true) => theme.accent_hover,
        (true, false) => theme.accent,
        (false, true) => theme.button_hover_bg,
        (false, false) => theme.button_bg,
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(8), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, theme.control_border),
        StrokeKind::Inside,
    );
    focus_ring(painter, rect, CornerRadius::same(6), &response, theme);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(13.0),
        if primary {
            theme.accent_text
        } else {
            theme.text_primary
        },
    );
    clicked
}

fn section_heading(ui: &mut Ui, theme: &Theme, text: &str) {
    let width = ui.available_width();
    let (_, rect) = ui.allocate_space(vec2(width, 24.0));
    let painter = ui.painter();
    painter.text(
        pos2(rect.left(), rect.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(13.0),
        theme.accent,
    );
    let y = rect.bottom() - 0.5;
    painter.line_segment(
        [pos2(rect.left(), y), pos2(rect.right(), y)],
        Stroke::new(1.0, theme.panel_divider),
    );
}

struct SliderSpec<'a> {
    label: &'a str,
    description: Option<&'a str>,
    id: &'a str,
    min: f32,
    max: f32,
    step: f32,
    format: fn(f32) -> String,
}

fn slider_control(ui: &mut Ui, theme: &Theme, value: f32, spec: SliderSpec<'_>) -> Option<f32> {
    let SliderSpec {
        label,
        description,
        id,
        min,
        max,
        step,
        format,
    } = spec;
    let width = ui.available_width();
    let (_, label_rect) = ui.allocate_space(vec2(width, 22.0));
    if let Some(description) = description {
        ui.add_space(2.0);
        text_row(ui, description, 11.5, theme.text_secondary);
    }
    ui.add_space(3.0);
    let (_, rect) = ui.allocate_space(vec2(width, 26.0));
    let response = ui.interact(rect, Id::unique(id), Sense::click_and_drag());
    if pointer_used(&response) {
        response.surrender_focus();
    }
    let mut next = value.clamp(min, max);
    if let Some(pos) = response.interact_pointer_pos() {
        if response.is_pointer_button_down_on()
            || response.dragged()
            || response.clicked_by(egui::PointerButton::Primary)
        {
            next = slider_value_from_x(rect, pos.x, min, max, step);
        }
    }
    let painter = ui.painter();
    painter.text(
        pos2(label_rect.left(), label_rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.5),
        theme.text_primary,
    );
    painter.text(
        pos2(label_rect.right(), label_rect.center().y),
        Align2::RIGHT_CENTER,
        format(next),
        FontId::proportional(13.0),
        theme.text_primary,
    );
    let track = Rect::from_min_max(
        pos2(rect.left() + SLIDER_HANDLE_RADIUS, rect.center().y - 3.0),
        pos2(rect.right() - SLIDER_HANDLE_RADIUS, rect.center().y + 3.0),
    );
    painter.rect_filled(track, CornerRadius::same(3), theme.control_border);
    let t = if max > min {
        ((next - min) / (max - min)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let handle_x = track.left() + t * track.width();
    painter.rect_filled(
        Rect::from_min_max(track.min, pos2(handle_x, track.max.y)),
        CornerRadius::same(3),
        theme.accent,
    );
    let handle = pos2(handle_x, rect.center().y);
    painter.circle_filled(handle, SLIDER_HANDLE_RADIUS, theme.accent);
    painter.circle_stroke(
        handle,
        SLIDER_HANDLE_RADIUS,
        Stroke::new(1.5, theme.accent_text),
    );
    focus_ring(painter, rect, CornerRadius::same(8), &response, theme);
    if (next - value).abs() > 1e-4 {
        Some(next)
    } else {
        None
    }
}

fn choice_row(
    ui: &mut Ui,
    theme: &Theme,
    id: &str,
    label: &str,
    description: &str,
    selected: bool,
) -> bool {
    let width = ui.available_width();
    let measure = ui.painter().clone();
    let title = measure.layout_no_wrap(
        label.to_owned(),
        FontId::proportional(13.5),
        theme.text_primary,
    );
    let desc = (!description.is_empty()).then(|| {
        measure.layout(
            description.to_owned(),
            FontId::proportional(11.5),
            theme.text_secondary,
            (width - 46.0).max(1.0),
        )
    });
    let text_height = title.size().y + desc.as_ref().map(|g| 2.0 + g.size().y).unwrap_or(0.0);
    let height = (text_height + 18.0).max(38.0);
    let (_, rect) = ui.allocate_space(vec2(width, height));
    let response = click_response(ui, rect, id);
    let clicked = response.clicked();
    let active = selected || clicked;
    let painter = ui.painter();
    let (fill, border, width_px) = if active {
        (theme.control_active_bg, theme.accent, 2.0)
    } else if response.hovered() {
        (theme.control_hover_bg, theme.control_border, 1.0)
    } else {
        (theme.control_bg, theme.control_border, 1.0)
    };
    painter.rect_filled(rect, CornerRadius::same(8), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(width_px, border),
        StrokeKind::Inside,
    );
    focus_ring(painter, rect, CornerRadius::same(6), &response, theme);
    let radio = pos2(rect.left() + 18.0, rect.center().y);
    painter.circle_stroke(
        radio,
        7.0,
        Stroke::new(if active { 2.0 } else { 1.5 }, border),
    );
    if active {
        painter.circle_filled(radio, 3.0, theme.accent);
    }
    let left = rect.left() + 34.0;
    let top = rect.center().y - text_height / 2.0;
    let title_height = title.size().y;
    painter.galley(pos2(left, top), title, theme.text_primary);
    if let Some(desc) = desc {
        painter.galley(
            pos2(left, top + title_height + 2.0),
            desc,
            theme.text_secondary,
        );
    }
    clicked
}

fn toggle_row(ui: &mut Ui, theme: &Theme, id: &str, label: &str, checked: bool) -> bool {
    let width = ui.available_width();
    let (_, rect) = ui.allocate_space(vec2(width, 36.0));
    let response = click_response(ui, rect, id);
    let clicked = response.clicked();
    let active = if clicked { !checked } else { checked };
    let painter = ui.painter();
    let fill = if active {
        theme.control_active_bg
    } else if response.hovered() {
        theme.control_hover_bg
    } else {
        theme.control_bg
    };
    let edge = if active {
        theme.accent
    } else {
        theme.control_border
    };
    painter.rect_filled(rect, CornerRadius::same(8), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(if active { 2.0 } else { 1.0 }, edge),
        StrokeKind::Inside,
    );
    focus_ring(painter, rect, CornerRadius::same(5), &response, theme);
    let check_box =
        Rect::from_center_size(pos2(rect.left() + 22.0, rect.center().y), vec2(18.0, 18.0));
    painter.rect_filled(
        check_box,
        CornerRadius::same(4),
        if active {
            theme.accent
        } else {
            theme.control_bg
        },
    );
    painter.rect_stroke(
        check_box,
        CornerRadius::same(4),
        Stroke::new(1.5, edge),
        StrokeKind::Inside,
    );
    if active {
        let check = Stroke::new(2.0, theme.accent_text);
        let elbow = pos2(check_box.center().x - 0.5, check_box.bottom() - 4.0);
        painter.line_segment(
            [pos2(check_box.left() + 4.0, check_box.center().y), elbow],
            check,
        );
        painter.line_segment(
            [elbow, pos2(check_box.right() - 3.5, check_box.top() + 4.0)],
            check,
        );
    }
    painter.text(
        pos2(check_box.right() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        theme.text_primary,
    );
    clicked
}

fn read_only_note(ui: &mut Ui, theme: &Theme) {
    let width = ui.available_width();
    let measure = ui.painter().clone();
    let galley = measure.layout(
        strings::SETTINGS_READ_ONLY_NOTE.to_owned(),
        FontId::proportional(12.0),
        theme.text_secondary,
        (width - 24.0).max(1.0),
    );
    let (_, rect) = ui.allocate_space(vec2(width, galley.size().y + 20.0));
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(8), theme.control_active_bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, theme.control_border),
        StrokeKind::Inside,
    );
    painter.galley(
        pos2(rect.left() + 12.0, rect.top() + 10.0),
        galley,
        theme.text_secondary,
    );
}

fn section_card(ui: &mut Ui, theme: &Theme, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(theme.panel_section_bg)
        .stroke(Stroke::new(1.0, theme.control_border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

/// Menampilkan panel pengaturan dan mengembalikan aksi frame ini.
pub fn show_settings_panel(
    ui: &mut Ui,
    layout: &SettingsPanelLayout,
    theme: &Theme,
    settings: &mut dyn SettingsControl,
    state: &mut SettingsPanelState,
) -> SettingsPanelResponse {
    let ctx = ui.ctx().clone();
    let layer = settings_layer();
    ctx.memory_mut(|memory| {
        memory.areas_mut().set_state(
            layer,
            AreaState {
                pivot_pos: Some(layout.backdrop.min),
                pivot: Align2::LEFT_TOP,
                size: Some(layout.backdrop.size()),
                interactable: true,
                last_became_visible_at: Some(0.0),
            },
        );
    });
    let painter = ctx.layer_painter(layer);
    painter.rect_filled(layout.backdrop, CornerRadius::ZERO, theme.scrim);
    let corner = if layout.full_overlay {
        CornerRadius::ZERO
    } else {
        CornerRadius {
            nw: 14,
            sw: 14,
            ne: 0,
            se: 0,
        }
    };
    painter.rect_filled(layout.panel, corner, theme.panel_bg);
    painter.rect_stroke(
        layout.panel,
        corner,
        Stroke::new(1.0, theme.panel_border),
        StrokeKind::Inside,
    );
    painter.text(
        pos2(
            layout.header.left() + SETTINGS_PANEL_PADDING,
            layout.header.center().y,
        ),
        Align2::LEFT_CENTER,
        strings::SETTINGS_TITLE,
        FontId::proportional(19.0),
        theme.text_primary,
    );
    painter.line_segment(
        [
            pos2(layout.panel.left(), layout.header.bottom()),
            pos2(layout.panel.right(), layout.header.bottom()),
        ],
        Stroke::new(1.0, theme.panel_divider),
    );

    let mut backdrop_ui = ui.new_child(
        UiBuilder::new()
            .id_salt("pino-settings-backdrop-ui")
            .layer_id(layer)
            .max_rect(layout.backdrop)
            .layout(Layout::top_down(egui::Align::Min)),
    );
    backdrop_ui.set_clip_rect(layout.backdrop);
    backdrop_ui.interact(layout.backdrop, Id::unique(BACKDROP_ID), Sense::hover());

    let mut panel_ui = ui.new_child(
        UiBuilder::new()
            .id_salt("pino-settings-panel-ui")
            .layer_id(layer)
            .max_rect(layout.panel)
            .layout(Layout::top_down(egui::Align::Min)),
    );
    panel_ui.set_clip_rect(layout.panel);
    let close_response = panel_ui.interact(
        layout.close_button,
        Id::unique(CLOSE_BUTTON_ID),
        Sense::click(),
    );
    let close_clicked = close_response.clicked();
    if pointer_used(&close_response) {
        close_response.surrender_focus();
    }
    {
        let painter = panel_ui.painter();
        let fill = if close_response.hovered() {
            theme.button_hover_bg
        } else {
            theme.button_bg
        };
        painter.rect_filled(layout.close_button, CornerRadius::same(8), fill);
        painter.rect_stroke(
            layout.close_button,
            CornerRadius::same(8),
            Stroke::new(1.0, theme.control_border),
            StrokeKind::Inside,
        );
        focus_ring(
            painter,
            layout.close_button,
            CornerRadius::same(6),
            &close_response,
            theme,
        );
        let c = layout.close_button.center();
        let r = 5.0;
        let stroke = Stroke::new(2.0, theme.text_secondary);
        painter.line_segment([pos2(c.x - r, c.y - r), pos2(c.x + r, c.y + r)], stroke);
        painter.line_segment([pos2(c.x - r, c.y + r), pos2(c.x + r, c.y - r)], stroke);
    }

    let mut response = SettingsPanelResponse {
        close_requested: close_clicked,
        changed: false,
    };
    let mut content_ui = panel_ui.new_child(
        UiBuilder::new()
            .id_salt("pino-settings-content-ui")
            .max_rect(layout.content)
            .layout(Layout::top_down(egui::Align::Min)),
    );
    content_ui.set_clip_rect(layout.content);
    ScrollArea::vertical()
        .id_salt("pino-settings-scroll")
        .auto_shrink([false, false])
        .show(&mut content_ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.add_space(SETTINGS_CONTENT_TOP_PADDING);
            if settings.is_read_only() {
                read_only_note(ui, theme);
                ui.add_space(14.0);
            }
            let sound = settings.sound();
            let prefs = settings.preferences();
            let changed = &mut response.changed;

            section_heading(ui, theme, strings::SETTINGS_GROUP_SOUND);
            ui.add_space(8.0);
            section_card(ui, theme, |ui| {
                if let Some(v) = slider_control(
                    ui,
                    theme,
                    sound.master_db,
                    SliderSpec {
                        label: strings::SETTINGS_VOLUME_LABEL,
                        description: None,
                        id: VOLUME_SLIDER_ID,
                        min: MIN_MASTER_DB,
                        max: MAX_MASTER_DB,
                        step: 1.0,
                        format: format_volume_db,
                    },
                ) {
                    settings.set_master_db(v);
                    *changed = true;
                }
                ui.add_space(10.0);
                if let Some(v) = slider_control(
                    ui,
                    theme,
                    sound.reverb,
                    SliderSpec {
                        label: strings::SETTINGS_REVERB_LABEL,
                        description: None,
                        id: REVERB_SLIDER_ID,
                        min: MIN_REVERB,
                        max: MAX_REVERB,
                        step: 0.01,
                        format: format_percent,
                    },
                ) {
                    settings.set_reverb(v);
                    *changed = true;
                }
                ui.add_space(12.0);
                text_row(ui, strings::SETTINGS_CURVE_LABEL, 13.5, theme.text_primary);
                ui.add_space(6.0);
                let curves = [
                    (
                        CURVE_SOFT_ID,
                        strings::SETTINGS_CURVE_SOFT,
                        strings::SETTINGS_CURVE_SOFT_DESC,
                        CoreVelocityCurve::Soft,
                    ),
                    (
                        CURVE_LINEAR_ID,
                        strings::SETTINGS_CURVE_LINEAR,
                        strings::SETTINGS_CURVE_LINEAR_DESC,
                        CoreVelocityCurve::Linear,
                    ),
                    (
                        CURVE_HARD_ID,
                        strings::SETTINGS_CURVE_HARD,
                        strings::SETTINGS_CURVE_HARD_DESC,
                        CoreVelocityCurve::Hard,
                    ),
                ];
                for (index, (id, label, desc, curve)) in curves.into_iter().enumerate() {
                    if index > 0 {
                        ui.add_space(6.0);
                    }
                    if choice_row(ui, theme, id, label, desc, sound.velocity_curve == curve)
                        && sound.velocity_curve != curve
                    {
                        settings.set_velocity_curve(curve);
                        *changed = true;
                    }
                }
                ui.add_space(10.0);
                if let Some(v) = slider_control(
                    ui,
                    theme,
                    sound.computer_velocity,
                    SliderSpec {
                        label: strings::SETTINGS_PRESS_STRENGTH_LABEL,
                        description: Some(strings::SETTINGS_PRESS_STRENGTH_DESC),
                        id: VELOCITY_SLIDER_ID,
                        min: MIN_COMPUTER_VELOCITY,
                        max: MAX_COMPUTER_VELOCITY,
                        step: 0.01,
                        format: format_percent,
                    },
                ) {
                    settings.set_computer_velocity(v);
                    *changed = true;
                }
            });
            ui.add_space(18.0);

            section_heading(ui, theme, strings::SETTINGS_GROUP_APPEARANCE);
            ui.add_space(8.0);
            section_card(ui, theme, |ui| {
                text_row(ui, strings::SETTINGS_THEME_LABEL, 13.5, theme.text_primary);
                ui.add_space(6.0);
                let themes = [
                    (
                        THEME_SYSTEM_ID,
                        strings::SETTINGS_THEME_SYSTEM,
                        ThemePreference::System,
                    ),
                    (
                        THEME_LIGHT_ID,
                        strings::SETTINGS_THEME_LIGHT,
                        ThemePreference::Light,
                    ),
                    (
                        THEME_DARK_ID,
                        strings::SETTINGS_THEME_DARK,
                        ThemePreference::Dark,
                    ),
                ];
                for (index, (id, label, theme_pref)) in themes.into_iter().enumerate() {
                    if index > 0 {
                        ui.add_space(6.0);
                    }
                    if choice_row(ui, theme, id, label, "", prefs.theme == theme_pref)
                        && prefs.theme != theme_pref
                    {
                        settings.set_theme(theme_pref);
                        *changed = true;
                    }
                }
                ui.add_space(12.0);
                if toggle_row(
                    ui,
                    theme,
                    NOTE_LABELS_ID,
                    strings::SETTINGS_NOTE_LABELS,
                    prefs.show_note_labels,
                ) {
                    settings.set_show_note_labels(!prefs.show_note_labels);
                    *changed = true;
                }
                ui.add_space(8.0);
                if toggle_row(
                    ui,
                    theme,
                    KEY_LABELS_ID,
                    strings::SETTINGS_KEY_LABELS,
                    prefs.show_key_labels,
                ) {
                    settings.set_show_key_labels(!prefs.show_key_labels);
                    *changed = true;
                }
            });
            ui.add_space(18.0);

            section_heading(ui, theme, strings::SETTINGS_GROUP_ABOUT);
            ui.add_space(8.0);
            section_card(ui, theme, |ui| {
                let width = ui.available_width();
                let (_, version) = ui.allocate_space(vec2(width, 20.0));
                let painter = ui.painter();
                painter.text(
                    pos2(version.left(), version.center().y),
                    Align2::LEFT_CENTER,
                    strings::SETTINGS_VERSION_LABEL,
                    FontId::proportional(12.5),
                    theme.text_secondary,
                );
                painter.text(
                    pos2(version.right(), version.center().y),
                    Align2::RIGHT_CENTER,
                    env!("CARGO_PKG_VERSION"),
                    FontId::proportional(12.5),
                    theme.text_primary,
                );
                ui.add_space(8.0);
                text_row(
                    ui,
                    strings::SETTINGS_SAMPLE_LABEL,
                    12.5,
                    theme.text_secondary,
                );
                ui.add_space(2.0);
                text_row(ui, strings::SETTINGS_SAMPLE_NAME, 12.0, theme.text_primary);
                ui.add_space(2.0);
                text_row(
                    ui,
                    strings::SETTINGS_SAMPLE_CREDIT,
                    12.0,
                    theme.text_secondary,
                );
                ui.add_space(2.0);
                text_row(
                    ui,
                    strings::SETTINGS_SAMPLE_SOURCE,
                    12.0,
                    theme.text_secondary,
                );
                ui.add_space(14.0);
                if state.reset_confirm {
                    text_row(
                        ui,
                        strings::SETTINGS_RESET_CONFIRM,
                        12.0,
                        theme.text_secondary,
                    );
                    ui.add_space(8.0);
                    let gap = 10.0;
                    let button_width = (width - gap) / 2.0;
                    let (_, row) = ui.allocate_space(vec2(width, 34.0));
                    let confirm_rect = Rect::from_min_size(row.min, vec2(button_width, 34.0));
                    let cancel_rect = Rect::from_min_size(
                        pos2(row.left() + button_width + gap, row.top()),
                        vec2(button_width, 34.0),
                    );
                    if panel_button(
                        ui,
                        confirm_rect,
                        RESET_CONFIRM_ID,
                        theme,
                        strings::SETTINGS_RESET_CONFIRM_BUTTON,
                        true,
                    ) {
                        settings.reset_preferences();
                        state.reset_confirm = false;
                        state.scroll_to_confirm = false;
                        *changed = true;
                    }
                    if panel_button(
                        ui,
                        cancel_rect,
                        RESET_CANCEL_ID,
                        theme,
                        strings::SETTINGS_RESET_CANCEL_BUTTON,
                        false,
                    ) {
                        state.reset_confirm = false;
                        state.scroll_to_confirm = false;
                    }
                    if state.scroll_to_confirm {
                        let target =
                            Rect::from_min_max(row.min, pos2(row.right(), row.bottom() + 8.0));
                        ui.scroll_to_rect_animation(
                            target,
                            None,
                            egui::style::ScrollAnimation::none(),
                        );
                        state.scroll_to_confirm = false;
                    }
                } else {
                    let (_, reset_rect) = ui.allocate_space(vec2(width, 34.0));
                    if panel_button(
                        ui,
                        reset_rect,
                        RESET_BUTTON_ID,
                        theme,
                        strings::SETTINGS_RESET_BUTTON,
                        false,
                    ) {
                        state.reset_confirm = true;
                        state.scroll_to_confirm = true;
                    }
                }
            });
            ui.add_space(6.0);
        });
    response
}
