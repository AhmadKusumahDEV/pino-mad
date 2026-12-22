//! Tema gelap hangat Pino. Seluruh warna UI didefinisikan di modul ini.

use eframe::egui::Color32;

/// Palet warna layar utama dan keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub window_bg: Color32,
    pub top_bar_bg: Color32,
    pub stage_bg: Color32,
    pub footer_bg: Color32,
    pub divider: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub status_pill_bg: Color32,
    pub status_pill_border: Color32,
    pub status_dot: Color32,
    pub status_dot_halo: Color32,
    pub glow_outer: Color32,
    pub glow_mid: Color32,
    pub glow_inner: Color32,
    pub key_idle: Color32,
    pub key_hover: Color32,
    pub key_pressed: Color32,
    pub key_edge: Color32,
    pub key_pressed_edge: Color32,
    pub key_shadow_soft: Color32,
    pub key_shadow: Color32,
    pub key_note_label: Color32,
    pub key_note_label_pressed: Color32,
    pub key_binding: Color32,
    pub key_binding_pressed: Color32,
    pub focus_ring: Color32,
}

impl Theme {
    /// Tema bawaan: gelap hangat dengan tuts gading dan satu aksen amber.
    pub const fn dark() -> Self {
        Self {
            window_bg: Color32::from_rgb(22, 18, 16),
            top_bar_bg: Color32::from_rgb(31, 26, 22),
            stage_bg: Color32::from_rgb(28, 24, 21),
            footer_bg: Color32::from_rgb(22, 18, 16),
            divider: Color32::from_rgb(54, 46, 40),
            text_primary: Color32::from_rgb(244, 235, 222),
            text_secondary: Color32::from_rgb(196, 181, 164),
            text_muted: Color32::from_rgb(158, 143, 129),
            accent: Color32::from_rgb(214, 149, 91),
            status_pill_bg: Color32::from_rgb(39, 33, 29),
            status_pill_border: Color32::from_rgb(62, 52, 45),
            status_dot: Color32::from_rgb(186, 149, 112),
            status_dot_halo: Color32::from_rgba_unmultiplied_const(214, 149, 91, 45),
            glow_outer: Color32::from_rgba_unmultiplied_const(214, 149, 91, 10),
            glow_mid: Color32::from_rgba_unmultiplied_const(214, 149, 91, 16),
            glow_inner: Color32::from_rgba_unmultiplied_const(214, 149, 91, 24),
            key_idle: Color32::from_rgb(244, 236, 223),
            key_hover: Color32::from_rgb(252, 247, 238),
            key_pressed: Color32::from_rgb(214, 149, 91),
            key_edge: Color32::from_rgb(214, 201, 184),
            key_pressed_edge: Color32::from_rgb(171, 111, 59),
            key_shadow_soft: Color32::from_rgba_unmultiplied_const(0, 0, 0, 38),
            key_shadow: Color32::from_rgba_unmultiplied_const(0, 0, 0, 72),
            key_note_label: Color32::from_rgb(57, 44, 34),
            key_note_label_pressed: Color32::from_rgb(40, 26, 13),
            key_binding: Color32::from_rgb(112, 95, 80),
            key_binding_pressed: Color32::from_rgb(63, 40, 21),
            focus_ring: Color32::from_rgb(74, 46, 22),
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}
