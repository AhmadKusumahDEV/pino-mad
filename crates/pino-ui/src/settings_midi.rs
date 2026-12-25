//! Grup MIDI di panel pengaturan: status, pilihan perangkat, dan pindai ulang.

use eframe::egui::{pos2, vec2, FontId, Ui};

use crate::contracts::{MidiSnapshot, MidiStatus, SettingsControl};
use crate::settings_controls::{choice_row, panel_button, text_row};
use crate::settings_panel::{midi_device_id, MIDI_AUTO_ID, MIDI_RESCAN_ID};
use crate::strings;
use crate::theme::Theme;

/// Menampilkan isi kartu MIDI; `true` bila tombol pindai ulang diklik.
pub(crate) fn midi_section(
    ui: &mut Ui,
    theme: &Theme,
    settings: &mut dyn SettingsControl,
    midi: &MidiSnapshot,
    changed: &mut bool,
) -> bool {
    let saved = settings.midi_device();
    let (status, detail, dot_color) = status_content(midi, theme);
    status_row(ui, theme, &status, detail.as_deref(), dot_color);

    ui.add_space(12.0);
    text_row(
        ui,
        strings::SETTINGS_MIDI_DEVICE_LABEL,
        13.0,
        theme.text_primary,
    );
    ui.add_space(6.0);
    if choice_row(
        ui,
        theme,
        MIDI_AUTO_ID,
        strings::SETTINGS_MIDI_AUTO,
        "",
        saved.is_none(),
    ) && saved.is_some()
    {
        settings.set_midi_device(None);
        *changed = true;
    }

    let visible = unique_ports(&midi.ports);
    let saved_missing = saved.as_deref().filter(|name| !visible.contains(name));
    for (index, (name, missing)) in saved_missing
        .into_iter()
        .map(|name| (name, true))
        .chain(visible.into_iter().map(|name| (name, false)))
        .enumerate()
    {
        ui.add_space(6.0);
        let selected = saved.as_deref() == Some(name);
        let description = if missing {
            strings::SETTINGS_MIDI_NOT_CONNECTED
        } else {
            ""
        };
        let id = midi_device_id(index);
        if choice_row(ui, theme, &id, name, description, selected) && !selected {
            settings.set_midi_device(Some(name.to_owned()));
            *changed = true;
        }
    }

    ui.add_space(12.0);
    let width = ui.available_width();
    let (_, rescan_rect) = ui.allocate_space(vec2(width, 34.0));
    let rescan = panel_button(
        ui,
        rescan_rect,
        MIDI_RESCAN_ID,
        theme,
        strings::SETTINGS_MIDI_RESCAN_BUTTON,
        false,
    );
    ui.add_space(10.0);
    text_row(ui, strings::SETTINGS_MIDI_NOTE, 12.0, theme.text_secondary);
    rescan
}

fn unique_ports(ports: &[String]) -> Vec<&str> {
    let mut unique = Vec::new();
    for name in ports {
        if !unique.contains(&name.as_str()) {
            unique.push(name.as_str());
        }
    }
    unique
}

fn status_content(
    midi: &MidiSnapshot,
    theme: &Theme,
) -> (String, Option<String>, eframe::egui::Color32) {
    if midi.open_failed {
        return (
            strings::SETTINGS_MIDI_OPEN_FAILED.to_owned(),
            Some(strings::SETTINGS_MIDI_OPEN_FAILED_ACTION.to_owned()),
            theme.status_error_dot,
        );
    }
    match &midi.status {
        MidiStatus::Connected(name) => (
            format!("{}{name}", strings::SETTINGS_MIDI_CONNECTED_PREFIX),
            None,
            theme.status_ready_dot,
        ),
        MidiStatus::Disconnected if midi.reconnecting => (
            strings::SETTINGS_MIDI_RECONNECTING.to_owned(),
            None,
            theme.status_limited_dot,
        ),
        MidiStatus::Disconnected => (
            strings::SETTINGS_MIDI_STOPPED.to_owned(),
            empty_ports_hint(midi),
            theme.status_error_dot,
        ),
        MidiStatus::NoDevice => (
            strings::SETTINGS_MIDI_NO_DEVICE.to_owned(),
            Some(strings::SETTINGS_MIDI_NO_DEVICE_HINT.to_owned()),
            theme.text_secondary,
        ),
    }
}

fn empty_ports_hint(midi: &MidiSnapshot) -> Option<String> {
    midi.ports
        .is_empty()
        .then(|| strings::SETTINGS_MIDI_NO_DEVICE_HINT.to_owned())
}

fn status_row(
    ui: &mut Ui,
    theme: &Theme,
    text: &str,
    detail: Option<&str>,
    dot_color: eframe::egui::Color32,
) {
    let width = ui.available_width();
    let text_width = (width - 16.0).max(1.0);
    let measure = ui.painter().clone();
    let galley = measure.layout(
        text.to_owned(),
        FontId::proportional(13.0),
        theme.text_primary,
        text_width,
    );
    let detail_galley = detail.map(|detail| {
        measure.layout(
            detail.to_owned(),
            FontId::proportional(11.5),
            theme.text_secondary,
            text_width,
        )
    });
    let title_height = galley.size().y;
    let height = title_height + detail_galley.as_ref().map_or(0.0, |g| 4.0 + g.size().y);
    let (_, rect) = ui.allocate_space(vec2(width, height));
    let painter = ui.painter();
    painter.circle_filled(
        pos2(rect.left() + 5.0, rect.top() + title_height / 2.0),
        4.0,
        dot_color,
    );
    painter.galley(
        pos2(rect.left() + 16.0, rect.top()),
        galley,
        theme.text_primary,
    );
    if let Some(detail) = detail_galley {
        painter.galley(
            pos2(rect.left() + 16.0, rect.top() + title_height + 4.0),
            detail,
            theme.text_secondary,
        );
    }
}
