//! Layout murni dan widget keyboard Natural 14.
//!
//! Layout adalah fungsi murni dari area: 14 tuts berurutan pitch menaik,
//! lebar sama, dipisahkan celah tetap, tanpa tumpang tindih. Widget menerima
//! state pressed dari luar dan hanya mengembalikan event interaksi; ia tidak
//! pernah memanggil engine audio.

use std::collections::BTreeSet;

use eframe::egui::{
    self, pos2, vec2, Align2, CornerRadius, FontId, Painter, Pos2, Rect, Sense, Stroke, StrokeKind,
    Ui,
};
use pino_core::{natural_14, NoteId};

use crate::strings;
use crate::theme::Theme;

/// Jumlah tuts Natural 14 MVP.
pub const NATURAL_KEY_COUNT: usize = 14;

/// Tinggi minimum keyboard dalam px.
pub const MIN_KEYBOARD_HEIGHT: f32 = 220.0;

/// Proporsi tinggi window yang diambil keyboard.
pub const KEYBOARD_HEIGHT_FRACTION: f32 = 0.48;

/// Margin kiri-kanan keyboard di dalam areanya.
pub const SIDE_MARGIN: f32 = 28.0;

/// Celah visual dan celah area klik antartuts dalam px.
pub const KEY_GAP: f32 = 2.0;

/// Jarak turun tuts saat pressed dalam px.
pub const KEY_PRESS_OFFSET: f32 = 3.0;

const NOTE_LABEL_SIZE: f32 = 15.0;
const KEY_LABEL_SIZE: f32 = 11.0;

const KEY_RADIUS: CornerRadius = CornerRadius {
    nw: 4,
    ne: 4,
    sw: 12,
    se: 12,
};

const FOCUS_RADIUS: CornerRadius = CornerRadius {
    nw: 2,
    ne: 2,
    sw: 9,
    se: 9,
};

/// Tinggi area keyboard untuk tinggi window tertentu: minimal 48% dan 220 px.
pub fn keyboard_band_height(window_height: f32) -> f32 {
    (window_height * KEYBOARD_HEIGHT_FRACTION).max(MIN_KEYBOARD_HEIGHT)
}

/// Posisi dan nada untuk satu tuts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyLayout {
    pub note: NoteId,
    pub rect: Rect,
}

/// Layout 14 tuts dalam satu area keyboard.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyboardLayout {
    area: Rect,
    keys: [KeyLayout; NATURAL_KEY_COUNT],
}

impl KeyboardLayout {
    /// Menyusun 14 tuts putih sama lebar di dalam `area`.
    ///
    /// Rumus mengikuti docs/03 §12.2 dengan margin kiri-kanan dan celah tetap
    /// yang ikut diperhitungkan agar area klik tidak pernah bertumpuk.
    pub fn from_area(area: Rect) -> Self {
        let notes = natural_14();
        let gaps = KEY_GAP * (NATURAL_KEY_COUNT as f32 - 1.0);
        let usable = (area.width() - 2.0 * SIDE_MARGIN - gaps).max(0.0);
        let key_width = usable / NATURAL_KEY_COUNT as f32;
        let left = area.left() + SIDE_MARGIN;
        let keys = std::array::from_fn(|index| {
            let x = left + index as f32 * (key_width + KEY_GAP);
            KeyLayout {
                note: notes[index],
                rect: Rect::from_min_max(pos2(x, area.top()), pos2(x + key_width, area.bottom())),
            }
        });
        Self { area, keys }
    }

    /// Area keyboard yang dipakai untuk layout.
    pub const fn area(&self) -> Rect {
        self.area
    }

    /// 14 tuts urut menaik dari kiri ke kanan.
    pub const fn keys(&self) -> &[KeyLayout] {
        &self.keys
    }

    /// Rect untuk nada tertentu, bila ada di layout.
    pub fn key(&self, note: NoteId) -> Option<&KeyLayout> {
        self.keys.iter().find(|key| key.note == note)
    }

    /// Nada pada posisi pointer; `None` di luar tuts, margin, atau celah.
    pub fn hit_test(&self, position: Pos2) -> Option<NoteId> {
        self.keys
            .iter()
            .find(|key| key.rect.contains(position))
            .map(|key| key.note)
    }
}

/// Konfigurasi tampilan label keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyboardConfig {
    pub show_note_labels: bool,
    pub show_key_labels: bool,
}

impl Default for KeyboardConfig {
    fn default() -> Self {
        Self {
            show_note_labels: true,
            show_key_labels: true,
        }
    }
}

/// Hasil interaksi satu frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyboardOutput {
    pub hovered: Option<NoteId>,
    pub focused: Option<NoteId>,
}

/// Widget keyboard Natural 14.
///
/// State pressed sepenuhnya berasal dari himpunan `NoteId` di luar, sehingga
/// tuts tetap menyala saat nada dimainkan lewat keyboard komputer atau MIDI.
#[derive(Clone, Debug)]
pub struct KeyboardWidget {
    config: KeyboardConfig,
}

impl KeyboardWidget {
    pub fn new(config: KeyboardConfig) -> Self {
        Self { config }
    }

    pub const fn config(&self) -> &KeyboardConfig {
        &self.config
    }

    pub fn config_mut(&mut self) -> &mut KeyboardConfig {
        &mut self.config
    }

    /// Menggambar keyboard, meminta fokus saat tuts diklik, dan melaporkan
    /// hover/focus untuk tampilan.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        layout: &KeyboardLayout,
        pressed: &BTreeSet<NoteId>,
        theme: &Theme,
    ) -> KeyboardOutput {
        let mut output = KeyboardOutput::default();
        let press_pos = ui.input(|input| {
            if input.pointer.primary_pressed() {
                input.pointer.interact_pos()
            } else {
                None
            }
        });
        let clicked_note = press_pos.and_then(|position| layout.hit_test(position));

        for key in layout.keys() {
            let response = ui.interact(key.rect, key_widget_id(ui, key.note), Sense::click());
            if clicked_note == Some(key.note) {
                response.request_focus();
            }
            let focused = response.has_focus();
            let hovered = response.hovered();
            if hovered {
                output.hovered = Some(key.note);
            }
            if focused {
                output.focused = Some(key.note);
            }
            paint_key(
                ui.painter(),
                key,
                pressed.contains(&key.note),
                hovered,
                focused,
                &self.config,
                theme,
            );
        }
        output
    }
}

impl Default for KeyboardWidget {
    fn default() -> Self {
        Self::new(KeyboardConfig::default())
    }
}

fn paint_key(
    painter: &Painter,
    key: &KeyLayout,
    pressed: bool,
    hovered: bool,
    focused: bool,
    config: &KeyboardConfig,
    theme: &Theme,
) {
    let draw_rect = if pressed {
        key.rect.translate(vec2(0.0, KEY_PRESS_OFFSET))
    } else {
        key.rect
    };
    let (shadow_soft, shadow_tight) = if pressed { (3.0, 1.0) } else { (6.0, 3.0) };
    painter.rect_filled(
        draw_rect.translate(vec2(0.0, shadow_soft)),
        KEY_RADIUS,
        theme.key_shadow_soft,
    );
    painter.rect_filled(
        draw_rect.translate(vec2(0.0, shadow_tight)),
        KEY_RADIUS,
        theme.key_shadow,
    );

    let fill = if pressed {
        theme.key_pressed
    } else if hovered {
        theme.key_hover
    } else {
        theme.key_idle
    };
    painter.rect_filled(draw_rect, KEY_RADIUS, fill);
    let edge = if pressed {
        theme.key_pressed_edge
    } else {
        theme.key_edge
    };
    painter.rect_stroke(
        draw_rect,
        KEY_RADIUS,
        Stroke::new(1.0, edge),
        StrokeKind::Inside,
    );

    if focused {
        painter.rect_stroke(
            draw_rect.shrink(3.0),
            FOCUS_RADIUS,
            Stroke::new(2.0, theme.focus_ring),
            StrokeKind::Inside,
        );
    }

    let center_x = draw_rect.center().x;
    let bottom = draw_rect.bottom();
    if config.show_note_labels {
        painter.text(
            pos2(center_x, bottom - 26.0),
            Align2::CENTER_CENTER,
            key.note.to_string(),
            FontId::proportional(NOTE_LABEL_SIZE),
            if pressed {
                theme.key_note_label_pressed
            } else {
                theme.key_note_label
            },
        );
    }
    if config.show_key_labels {
        if let Some(label) = key_label(key.note) {
            painter.text(
                pos2(center_x, bottom - 52.0),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(KEY_LABEL_SIZE),
                if pressed {
                    theme.key_binding_pressed
                } else {
                    theme.key_binding
                },
            );
        }
    }
}

/// Id widget egui untuk satu tuts piano.
pub fn key_widget_id(ui: &Ui, note: NoteId) -> egui::Id {
    ui.make_persistent_id(("pino-key", note.value()))
}

/// `true` bila fokus keyboard boleh memicu nada: tidak ada widget berfokus,
/// atau widget yang berfokus adalah salah satu tuts piano.
pub fn keyboard_keys_allowed(ui: &Ui, layout: &KeyboardLayout) -> bool {
    match ui.memory(|memory| memory.focused()) {
        None => true,
        Some(focused) => layout
            .keys()
            .iter()
            .any(|key| focused == key_widget_id(ui, key.note)),
    }
}

fn key_label(note: NoteId) -> Option<&'static str> {
    natural_14()
        .iter()
        .position(|candidate| *candidate == note)
        .map(|index| strings::KEY_LABELS[index])
}
