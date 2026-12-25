//! Kontrol umum panel pengaturan: slider, baris pilihan, saklar, kartu, dan teks.

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, FontId, Id, Margin, Painter, Rect, Response,
    Sense, Stroke, StrokeKind, Ui,
};

use crate::settings_panel::{slider_value_from_x, SLIDER_HANDLE_RADIUS};
use crate::strings;
use crate::theme::Theme;

pub(crate) fn pointer_used(response: &Response) -> bool {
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

pub(crate) fn focus_ring(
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

pub(crate) fn text_row(ui: &mut Ui, text: &str, size: f32, color: Color32) {
    let width = ui.available_width();
    let painter = ui.painter().clone();
    let galley = painter.layout(text.to_owned(), FontId::proportional(size), color, width);
    let height = galley.size().y;
    let (_, rect) = ui.allocate_space(vec2(width, height));
    painter.galley(pos2(rect.left(), rect.top()), galley, color);
}

pub(crate) fn panel_button(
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

pub(crate) fn section_heading(ui: &mut Ui, theme: &Theme, text: &str) {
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

pub(crate) struct SliderSpec<'a> {
    pub(crate) label: &'a str,
    pub(crate) description: Option<&'a str>,
    pub(crate) id: &'a str,
    pub(crate) min: f32,
    pub(crate) max: f32,
    pub(crate) step: f32,
    pub(crate) format: fn(f32) -> String,
}

pub(crate) fn slider_control(
    ui: &mut Ui,
    theme: &Theme,
    value: f32,
    spec: SliderSpec<'_>,
) -> Option<f32> {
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

pub(crate) fn choice_row(
    ui: &mut Ui,
    theme: &Theme,
    id: &str,
    label: &str,
    description: &str,
    selected: bool,
) -> bool {
    let width = ui.available_width();
    let measure = ui.painter().clone();
    let text_width = (width - 46.0).max(1.0);
    let title = measure.layout(
        label.to_owned(),
        FontId::proportional(13.5),
        theme.text_primary,
        text_width,
    );
    let desc = (!description.is_empty()).then(|| {
        measure.layout(
            description.to_owned(),
            FontId::proportional(11.5),
            theme.text_secondary,
            text_width,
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

pub(crate) fn toggle_row(ui: &mut Ui, theme: &Theme, id: &str, label: &str, checked: bool) -> bool {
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

pub(crate) fn read_only_note(ui: &mut Ui, theme: &Theme) {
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

pub(crate) fn section_card(ui: &mut Ui, theme: &Theme, add_contents: impl FnOnce(&mut Ui)) {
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
