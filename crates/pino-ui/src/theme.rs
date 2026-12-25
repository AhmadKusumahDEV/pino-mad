//! Tema gelap dan terang hangat Pino. Seluruh warna UI didefinisikan di modul ini.

use eframe::egui::Color32;
use pino_core::Theme as ThemePreference;

/// Palet warna layar utama, kartu, status, dan keyboard.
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
    pub accent_hover: Color32,
    pub accent_text: Color32,
    pub card_bg: Color32,
    pub card_border: Color32,
    pub button_bg: Color32,
    pub button_hover_bg: Color32,
    pub button_border: Color32,
    pub status_pill_bg: Color32,
    pub status_pill_border: Color32,
    pub status_loading_dot: Color32,
    pub status_ready_dot: Color32,
    pub status_limited_dot: Color32,
    pub status_error_dot: Color32,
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
    pub scrim: Color32,
    pub panel_bg: Color32,
    pub panel_section_bg: Color32,
    pub panel_border: Color32,
    pub panel_divider: Color32,
    pub control_bg: Color32,
    pub control_hover_bg: Color32,
    pub control_border: Color32,
    pub control_active_bg: Color32,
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
            accent_hover: Color32::from_rgb(229, 166, 107),
            accent_text: Color32::from_rgb(30, 19, 10),
            card_bg: Color32::from_rgb(37, 31, 27),
            card_border: Color32::from_rgb(72, 60, 51),
            button_bg: Color32::from_rgb(39, 33, 29),
            button_hover_bg: Color32::from_rgb(52, 43, 37),
            button_border: Color32::from_rgb(72, 60, 51),
            status_pill_bg: Color32::from_rgb(39, 33, 29),
            status_pill_border: Color32::from_rgb(62, 52, 45),
            status_loading_dot: Color32::from_rgb(162, 148, 134),
            status_ready_dot: Color32::from_rgb(110, 190, 132),
            status_limited_dot: Color32::from_rgb(228, 171, 82),
            status_error_dot: Color32::from_rgb(232, 104, 92),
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
            scrim: Color32::from_rgba_unmultiplied_const(0, 0, 0, 110),
            panel_bg: Color32::from_rgb(32, 27, 23),
            panel_section_bg: Color32::from_rgb(41, 34, 29),
            panel_border: Color32::from_rgb(150, 132, 114),
            panel_divider: Color32::from_rgb(86, 73, 61),
            control_bg: Color32::from_rgb(48, 40, 34),
            control_hover_bg: Color32::from_rgb(58, 49, 41),
            control_border: Color32::from_rgb(150, 132, 114),
            control_active_bg: Color32::from_rgb(56, 46, 37),
        }
    }

    /// Tema terang hangat: kertas krem, tinta coklat, aksen amber tua.
    pub const fn light() -> Self {
        Self {
            window_bg: Color32::from_rgb(247, 241, 231),
            top_bar_bg: Color32::from_rgb(240, 232, 219),
            stage_bg: Color32::from_rgb(245, 238, 228),
            footer_bg: Color32::from_rgb(247, 241, 231),
            divider: Color32::from_rgb(214, 199, 181),
            text_primary: Color32::from_rgb(48, 38, 29),
            text_secondary: Color32::from_rgb(82, 67, 54),
            text_muted: Color32::from_rgb(111, 94, 78),
            accent: Color32::from_rgb(157, 86, 30),
            accent_hover: Color32::from_rgb(166, 92, 34),
            accent_text: Color32::from_rgb(255, 249, 240),
            card_bg: Color32::from_rgb(255, 252, 246),
            card_border: Color32::from_rgb(212, 197, 178),
            button_bg: Color32::from_rgb(237, 228, 214),
            button_hover_bg: Color32::from_rgb(246, 239, 227),
            button_border: Color32::from_rgb(205, 189, 170),
            status_pill_bg: Color32::from_rgb(234, 224, 210),
            status_pill_border: Color32::from_rgb(205, 189, 170),
            status_loading_dot: Color32::from_rgb(128, 112, 96),
            status_ready_dot: Color32::from_rgb(36, 132, 80),
            status_limited_dot: Color32::from_rgb(176, 110, 24),
            status_error_dot: Color32::from_rgb(186, 52, 44),
            glow_outer: Color32::from_rgba_unmultiplied_const(157, 86, 30, 10),
            glow_mid: Color32::from_rgba_unmultiplied_const(157, 86, 30, 16),
            glow_inner: Color32::from_rgba_unmultiplied_const(157, 86, 30, 24),
            key_idle: Color32::from_rgb(255, 252, 246),
            key_hover: Color32::from_rgb(255, 255, 255),
            key_pressed: Color32::from_rgb(198, 118, 57),
            key_edge: Color32::from_rgb(205, 189, 170),
            key_pressed_edge: Color32::from_rgb(140, 78, 32),
            key_shadow_soft: Color32::from_rgba_unmultiplied_const(48, 32, 18, 32),
            key_shadow: Color32::from_rgba_unmultiplied_const(48, 32, 18, 58),
            key_note_label: Color32::from_rgb(52, 40, 30),
            key_note_label_pressed: Color32::from_rgb(36, 20, 8),
            key_binding: Color32::from_rgb(96, 80, 64),
            key_binding_pressed: Color32::from_rgb(38, 22, 10),
            focus_ring: Color32::from_rgb(150, 82, 30),
            scrim: Color32::from_rgba_unmultiplied_const(30, 20, 10, 70),
            panel_bg: Color32::from_rgb(255, 252, 246),
            panel_section_bg: Color32::from_rgb(248, 241, 231),
            panel_border: Color32::from_rgb(132, 111, 90),
            panel_divider: Color32::from_rgb(212, 197, 178),
            control_bg: Color32::from_rgb(239, 231, 219),
            control_hover_bg: Color32::from_rgb(246, 239, 227),
            control_border: Color32::from_rgb(132, 111, 90),
            control_active_bg: Color32::from_rgb(232, 221, 204),
        }
    }

    /// Palet efektif untuk preferensi sistem/terang/gelap.
    pub const fn for_preference(preference: ThemePreference, system_dark: bool) -> Self {
        match preference {
            ThemePreference::Light => Self::light(),
            ThemePreference::Dark => Self::dark(),
            ThemePreference::System => {
                if system_dark {
                    Self::dark()
                } else {
                    Self::light()
                }
            }
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}

/// Luminans relatif sRGB untuk perhitungan kontras WCAG.
pub fn relative_luminance(color: Color32) -> f32 {
    let channel = |value: u8| {
        let value = f32::from(value) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

/// Rasio kontras WCAG antara dua warna (1.0–21.0).
pub fn contrast_ratio(first: Color32, second: Color32) -> f32 {
    let a = relative_luminance(first);
    let b = relative_luminance(second);
    let (lighter, darker) = if a >= b { (a, b) } else { (b, a) };
    (lighter + 0.05) / (darker + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrast_ratio_matches_black_white_extremes() {
        assert!((contrast_ratio(Color32::WHITE, Color32::BLACK) - 21.0).abs() < 0.01);
        assert!((contrast_ratio(Color32::BLACK, Color32::BLACK) - 1.0).abs() < 0.001);
    }

    #[test]
    fn light_and_dark_palettes_have_readable_text_and_key_labels() {
        for theme in [Theme::dark(), Theme::light()] {
            let backgrounds = [
                theme.window_bg,
                theme.top_bar_bg,
                theme.stage_bg,
                theme.footer_bg,
                theme.card_bg,
                theme.status_pill_bg,
                theme.button_bg,
            ];
            for background in backgrounds {
                assert!(contrast_ratio(theme.text_primary, background) >= 4.5);
                assert!(contrast_ratio(theme.text_secondary, background) >= 4.5);
            }
            for background in [
                theme.panel_bg,
                theme.panel_section_bg,
                theme.control_bg,
                theme.control_hover_bg,
                theme.control_active_bg,
            ] {
                assert!(contrast_ratio(theme.text_primary, background) >= 4.5);
                assert!(contrast_ratio(theme.text_secondary, background) >= 4.5);
                assert!(contrast_ratio(theme.control_border, background) >= 3.0);
            }
            assert!(contrast_ratio(theme.panel_border, theme.panel_bg) >= 3.0);
            assert!(contrast_ratio(theme.accent, theme.panel_bg) >= 4.5);
            assert!(contrast_ratio(theme.accent, theme.panel_section_bg) >= 4.5);
            for key_bg in [theme.key_idle, theme.key_hover] {
                assert!(contrast_ratio(theme.key_note_label, key_bg) >= 4.5);
                assert!(contrast_ratio(theme.key_binding, key_bg) >= 4.5);
            }
            assert!(contrast_ratio(theme.key_note_label_pressed, theme.key_pressed) >= 4.5);
            assert!(contrast_ratio(theme.key_binding_pressed, theme.key_pressed) >= 4.5);
            assert!(contrast_ratio(theme.accent_text, theme.accent) >= 4.5);
            assert!(contrast_ratio(theme.accent_text, theme.accent_hover) >= 4.5);
        }
    }

    #[test]
    fn pressed_keys_clearly_differ_from_idle_in_both_themes() {
        for theme in [Theme::dark(), Theme::light()] {
            let a = theme.key_idle;
            let b = theme.key_pressed;
            let distance = ((f32::from(a.r()) - f32::from(b.r())).powi(2)
                + (f32::from(a.g()) - f32::from(b.g())).powi(2)
                + (f32::from(a.b()) - f32::from(b.b())).powi(2))
            .sqrt();
            assert!(distance >= 100.0, "jarak warna tuts {distance}");
            assert!(contrast_ratio(a, b) >= 1.8);
        }
    }

    #[test]
    fn status_dots_are_distinct_in_both_themes() {
        for theme in [Theme::dark(), Theme::light()] {
            let dots = [
                theme.status_loading_dot,
                theme.status_ready_dot,
                theme.status_limited_dot,
                theme.status_error_dot,
            ];
            for (index, first) in dots.iter().enumerate() {
                for second in dots.iter().skip(index + 1) {
                    assert_ne!(first, second);
                }
            }
        }
    }

    #[test]
    fn theme_preference_maps_system_light_and_dark() {
        assert_eq!(
            Theme::for_preference(ThemePreference::Light, true),
            Theme::light()
        );
        assert_eq!(
            Theme::for_preference(ThemePreference::Dark, false),
            Theme::dark()
        );
        assert_eq!(
            Theme::for_preference(ThemePreference::System, true),
            Theme::dark()
        );
        assert_eq!(
            Theme::for_preference(ThemePreference::System, false),
            Theme::light()
        );
    }
}
