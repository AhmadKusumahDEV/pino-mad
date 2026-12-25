use pino_core::{natural_14, NoteId};
use pino_ui::egui::{pos2, vec2, Rect};
use pino_ui::keyboard::{
    keyboard_band_height, KeyboardConfig, KeyboardLayout, KEYBOARD_HEIGHT_FRACTION, KEY_GAP,
    MIN_KEYBOARD_HEIGHT, NATURAL_KEY_COUNT, SIDE_MARGIN,
};
use pino_ui::{strings, AudioStatus, FOOTER_HEIGHT, TOP_BAR_HEIGHT};

const WINDOWS: [(f32, f32); 4] = [
    (1024.0, 640.0),
    (1280.0, 720.0),
    (1440.0, 900.0),
    (1920.0, 1080.0),
];

const _: () = assert!(KEY_GAP >= 2.0 && KEY_GAP <= 3.0);
const _: () = assert!(TOP_BAR_HEIGHT >= 48.0 && TOP_BAR_HEIGHT <= 56.0);
const _: () = assert!(FOOTER_HEIGHT > 0.0);

fn area_for_window(width: f32, height: f32) -> Rect {
    let band_height = keyboard_band_height(height);
    Rect::from_min_size(pos2(0.0, height - band_height), vec2(width, band_height))
}

#[test]
fn layout_14_keys_inside_area_for_all_window_sizes() {
    for (width, height) in WINDOWS {
        let band = keyboard_band_height(height);
        assert!(
            band >= MIN_KEYBOARD_HEIGHT,
            "band {band} < 220 pada {width}x{height}"
        );
        assert!(
            band >= height * KEYBOARD_HEIGHT_FRACTION,
            "band {band} < 48% pada {width}x{height}"
        );
        let area = area_for_window(width, height);
        let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, height));
        let layout = KeyboardLayout::from_area(area);
        assert_eq!(layout.keys().len(), NATURAL_KEY_COUNT);
        for key in layout.keys() {
            assert!(
                area.contains_rect(key.rect),
                "tuts {} keluar dari area pada {width}x{height}: {:?} vs {:?}",
                key.note,
                key.rect,
                area
            );
            assert!(
                window.contains_rect(key.rect),
                "tuts {} keluar dari window pada {width}x{height}",
                key.note
            );
        }
    }
}

#[test]
fn layout_keys_are_ascending_equal_width_and_not_overlapping() {
    let notes = natural_14();
    for (width, height) in WINDOWS {
        let area = area_for_window(width, height);
        let layout = KeyboardLayout::from_area(area);
        let keys = layout.keys();
        let actual: Vec<NoteId> = keys.iter().map(|key| key.note).collect();
        assert_eq!(actual, notes.to_vec(), "urutan nada harus menaik");

        let key_width = keys[0].rect.width();
        assert!(
            (keys[0].rect.min.x - (area.left() + SIDE_MARGIN)).abs() < 1e-3,
            "margin kiri salah pada {width}x{height}"
        );
        assert!(
            (area.right() - SIDE_MARGIN - keys[NATURAL_KEY_COUNT - 1].rect.max.x).abs() < 1e-3,
            "margin kanan salah pada {width}x{height}"
        );

        for (index, key) in keys.iter().enumerate() {
            assert!(
                (key.rect.width() - key_width).abs() < 1e-3,
                "lebar tuts {} tidak sama pada {width}x{height}",
                key.note
            );
            assert!(key.rect.height() > 0.0);
            if index > 0 {
                let previous = &keys[index - 1];
                assert!(
                    previous.rect.max.x < key.rect.min.x,
                    "tuts {} dan {} bertumpuk",
                    previous.note,
                    key.note
                );
                assert!(
                    (key.rect.min.x - previous.rect.max.x - KEY_GAP).abs() < 1e-3,
                    "celah antartuts tidak konsisten"
                );
                assert_eq!(previous.rect.min.y, key.rect.min.y);
                assert_eq!(previous.rect.max.y, key.rect.max.y);
            }
        }

        for (index, first) in keys.iter().enumerate() {
            for second in keys.iter().skip(index + 1) {
                assert!(
                    first.rect.max.x <= second.rect.min.x,
                    "area klik {} dan {} bertumpuk",
                    first.note,
                    second.note
                );
            }
        }
    }
}

#[test]
fn layout_minimum_key_width_at_1024_and_click_area_at_1280() {
    let layout_1024 = KeyboardLayout::from_area(area_for_window(1024.0, 640.0));
    for key in layout_1024.keys() {
        assert!(
            key.rect.width() >= 48.0,
            "lebar tuts {} = {} < 48 px pada 1024",
            key.note,
            key.rect.width()
        );
    }

    let layout_1280 = KeyboardLayout::from_area(area_for_window(1280.0, 720.0));
    for key in layout_1280.keys() {
        assert!(key.rect.width() >= 40.0, "area klik lebar < 40 px");
        assert!(key.rect.height() >= 120.0, "area klik tinggi < 120 px");
    }
}

#[test]
fn layout_hit_test_centers_each_key_and_rejects_outside_positions() {
    for (width, height) in WINDOWS {
        let area = area_for_window(width, height);
        let layout = KeyboardLayout::from_area(area);
        for key in layout.keys() {
            assert_eq!(
                layout.hit_test(key.rect.center()),
                Some(key.note),
                "hit-test tengah tuts {} gagal pada {width}x{height}",
                key.note
            );
            assert_eq!(layout.key(key.note).map(|found| found.rect), Some(key.rect));
        }
    }

    let area = area_for_window(1280.0, 720.0);
    let layout = KeyboardLayout::from_area(area);
    assert_eq!(
        layout.hit_test(pos2(area.left() - 1.0, area.center().y)),
        None
    );
    assert_eq!(
        layout.hit_test(pos2(area.right() + 1.0, area.center().y)),
        None
    );
    assert_eq!(
        layout.hit_test(pos2(area.center().x, area.top() - 1.0)),
        None
    );
    assert_eq!(
        layout.hit_test(pos2(area.center().x, area.bottom() + 1.0)),
        None
    );
    assert_eq!(layout.hit_test(pos2(-100.0, -100.0)), None);

    let first = layout.keys()[0].rect;
    let second = layout.keys()[1].rect;
    let gap_point = pos2((first.max.x + second.min.x) / 2.0, first.center().y);
    assert_eq!(
        layout.hit_test(gap_point),
        None,
        "celah tidak boleh mengenai tuts"
    );
}

#[test]
fn layout_keyboard_band_height_uses_fraction_and_minimum() {
    assert!((KEYBOARD_HEIGHT_FRACTION - 0.48).abs() < 1e-6);
    for (_, height) in WINDOWS {
        let band = keyboard_band_height(height);
        assert!(band >= MIN_KEYBOARD_HEIGHT);
        assert!((band - (height * KEYBOARD_HEIGHT_FRACTION).max(MIN_KEYBOARD_HEIGHT)).abs() < 1e-3);
    }
    assert!((keyboard_band_height(400.0) - MIN_KEYBOARD_HEIGHT).abs() < 1e-3);
    assert!((keyboard_band_height(640.0) - 307.2).abs() < 1e-3);
}

#[test]
fn layout_config_defaults_and_label_mapping() {
    let config = KeyboardConfig::default();
    assert!(config.show_note_labels);
    assert!(config.show_key_labels);
    assert_eq!(strings::KEY_LABELS.len(), NATURAL_KEY_COUNT);
    assert_eq!(strings::KEY_LABELS[0], "Z");
    assert_eq!(strings::KEY_LABELS[6], "M");
    assert_eq!(strings::KEY_LABELS[7], "Q");
    assert_eq!(strings::KEY_LABELS[13], "U");
}

#[test]
fn layout_shell_constants_and_initial_audio_status() {
    let status = AudioStatus::default();
    assert_eq!(status, AudioStatus::Loading);
    assert_eq!(status.label(), strings::AUDIO_LOADING);
    assert_eq!(status.label(), "Memuat");
    assert_eq!(status.detail(), None);
    assert_eq!(AudioStatus::Ready.label(), "Audio siap");
    let failed = AudioStatus::Failed("Periksa speaker".to_string());
    assert_eq!(failed.label(), "Masalah audio");
    assert_eq!(failed.detail(), Some("Periksa speaker"));
    assert_eq!(strings::APP_NAME, "Pino");
    assert_eq!(
        strings::FOOTER_HINT,
        "Tekan tuts atau gunakan keyboard komputer — tahan Spasi untuk sustain"
    );
    assert_eq!(
        strings::FOOTER_SUSTAIN_ACTIVE,
        "Sustain aktif — lepaskan Spasi untuk mematikan sustain"
    );
    assert_ne!(strings::FOOTER_HINT, strings::FOOTER_SUSTAIN_ACTIVE);
}
