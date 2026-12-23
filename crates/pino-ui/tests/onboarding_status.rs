//! Test murni onboarding, status audio, anti-kedip, prioritas, dan kontras tema.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use pino_core::natural_14;
use pino_ui::egui::{pos2, vec2, Color32, Context, FontId, RawInput, Rect};
use pino_ui::onboarding::{
    escape_completes_onboarding, note_on_should_complete, onboarding_layout,
    ONBOARDING_BUTTON_HEIGHT, ONBOARDING_BUTTON_SIZE, ONBOARDING_MARKER_INSET,
    ONBOARDING_MAX_WIDTH, ONBOARDING_POINT_HEIGHT, ONBOARDING_POINT_SIZE, ONBOARDING_TITLE_HEIGHT,
    ONBOARDING_TITLE_SIZE,
};
use pino_ui::status::{
    select_top_element, status_from_snapshot, AudioSnapshot, AudioStatus, SnapshotState,
    StatusStabilizer, TopElement, STATUS_STABLE_MS, TARGET_SAMPLE_RATE,
};
use pino_ui::theme::{contrast_ratio, Theme};
use pino_ui::{
    shell_layout, strings, AudioMessage, InputController, InputEvent, KeyboardLayout,
    OnboardingState, PointerButton, ThemePreference, MOUSE_POINTER_ID,
};

const WINDOWS: [(f32, f32); 3] = [(1024.0, 640.0), (1280.0, 720.0), (1440.0, 900.0)];

fn window_rect(width: f32, height: f32) -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(width, height))
}

#[test]
fn onboarding_card_never_covers_keys_and_stays_in_empty_area() {
    for (width, height) in WINDOWS {
        let shell = shell_layout(window_rect(width, height));
        let card = onboarding_layout(shell.stage, shell.keyboard_band)
            .unwrap_or_else(|| panic!("kartu tidak muat pada {width}x{height}"));
        assert!(card.card.width() <= ONBOARDING_MAX_WIDTH);
        assert!((card.card.center().x - shell.stage.center().x).abs() < 0.01);
        assert!(shell.stage.contains_rect(card.card));
        assert!(card.card.bottom() < shell.keyboard_band.top());

        let keyboard = KeyboardLayout::from_area(shell.keyboard_band);
        for key in keyboard.keys() {
            assert!(
                !card.card.intersects(key.rect),
                "kartu menutupi tuts {} pada {width}x{height}",
                key.note
            );
        }
        assert_eq!(keyboard.hit_test(card.card.center()), None);
        assert_eq!(keyboard.hit_test(card.button_rect.center()), None);
        assert!(shell.stage.contains_rect(card.title_rect));
        for point in card.point_rects {
            assert!(card.card.contains_rect(point));
        }
        assert!(card.card.contains_rect(card.button_rect));
    }
}

#[test]
fn onboarding_text_fits_layout_without_clipping() {
    let shell = shell_layout(window_rect(1024.0, 640.0));
    let card = onboarding_layout(shell.stage, shell.keyboard_band).unwrap();
    let ctx = Context::default();
    let mut title_width = 0.0;
    let mut title_height = 0.0;
    let mut point_widths = Vec::new();
    let mut point_heights = Vec::new();
    let mut button_width = 0.0;
    let mut output = ctx.run_ui(RawInput::default(), |_ui| {
        ctx.fonts_mut(|fonts| {
            let title = fonts.layout_no_wrap(
                strings::ONBOARDING_TITLE.to_owned(),
                FontId::proportional(ONBOARDING_TITLE_SIZE),
                Color32::WHITE,
            );
            title_width = title.size().x;
            title_height = title.size().y;
            for text in strings::ONBOARDING_POINTS {
                let galley = fonts.layout_no_wrap(
                    text.to_owned(),
                    FontId::proportional(ONBOARDING_POINT_SIZE),
                    Color32::WHITE,
                );
                point_widths.push(galley.size().x);
                point_heights.push(galley.size().y);
            }
            let button = fonts.layout_no_wrap(
                strings::ONBOARDING_START_BUTTON.to_owned(),
                FontId::proportional(ONBOARDING_BUTTON_SIZE),
                Color32::WHITE,
            );
            button_width = button.size().x;
        });
    });
    output.textures_delta.clear();

    assert!(title_width <= card.title_rect.width(), "judul terpotong");
    assert!(
        title_height <= ONBOARDING_TITLE_HEIGHT,
        "tinggi judul {title_height} > {ONBOARDING_TITLE_HEIGHT}"
    );
    for (index, row) in card.point_rects.iter().enumerate() {
        assert!(
            point_widths[index] <= row.width() - ONBOARDING_MARKER_INSET,
            "poin {} terpotong: {} > {}",
            index + 1,
            point_widths[index],
            row.width() - ONBOARDING_MARKER_INSET
        );
        assert!(
            point_heights[index] <= ONBOARDING_POINT_HEIGHT,
            "tinggi poin {} melebihi baris",
            index + 1
        );
    }
    assert!(button_width <= card.button_rect.width() - 16.0);
    assert!(card.button_rect.height() >= ONBOARDING_BUTTON_HEIGHT);
}

#[test]
fn onboarding_completion_button_escape_and_note_rules() {
    let mut state = OnboardingState::new(false);
    assert!(state.is_visible());
    assert!(!state.is_completed());
    assert!(state.complete_by_user());
    assert!(!state.is_visible());
    assert!(state.is_completed());
    assert!(!state.complete_by_user());

    let mut escaped = OnboardingState::new(false);
    assert!(escape_completes_onboarding(true, TopElement::Onboarding));
    assert!(!escape_completes_onboarding(false, TopElement::Onboarding));
    assert!(!escape_completes_onboarding(true, TopElement::AudioError));
    assert!(!escape_completes_onboarding(
        true,
        TopElement::SettingsNotice
    ));
    assert!(escaped.complete_by_user());
    assert!(escaped.is_completed());

    let note_on = AudioMessage::NoteOn {
        note: natural_14()[0],
        velocity: 92,
    };
    let note_off = AudioMessage::NoteOff {
        note: natural_14()[0],
    };
    let failed = AudioStatus::Failed("speaker dicabut".to_string());
    let mut not_completed = OnboardingState::new(false);
    if note_on_should_complete(&failed, &note_on) {
        not_completed.complete_by_note();
    }
    assert!(
        not_completed.is_visible(),
        "audio gagal tidak boleh menandai selesai"
    );
    assert!(!note_on_should_complete(&AudioStatus::Loading, &note_on));
    assert!(!note_on_should_complete(&AudioStatus::Ready, &note_off));
    assert!(note_on_should_complete(&AudioStatus::Ready, &note_on));
    assert!(note_on_should_complete(&AudioStatus::Limited, &note_on));

    assert!(not_completed.complete_by_note());
    assert!(!not_completed.is_visible());
    assert!(not_completed.is_completed());
    assert!(!not_completed.complete_by_note());
}

#[test]
fn onboarding_copy_matches_docs_and_has_no_settings_button() {
    assert_eq!(strings::ONBOARDING_START_BUTTON, "Mulai bermain");
    assert_eq!(
        strings::ONBOARDING_POINTS,
        [
            "Mainkan 14 nada favorit dengan klik atau keyboard.",
            "Z–M untuk oktaf bawah, Q–U untuk oktaf atas.",
            "Hubungkan keyboard MIDI kapan saja.",
        ]
    );
    assert_eq!(strings::HELP_BUTTON, "Bantuan");
    assert_eq!(strings::RETRY_BUTTON, "Coba lagi");
    assert_eq!(strings::DISMISS_BUTTON, "Tutup");
    assert!(!strings::AUDIO_RUNTIME_ERROR.is_empty());
    assert!(strings::AUDIO_RUNTIME_ERROR.contains("Coba lagi"));
    assert!(!strings::RETRY_BUTTON.contains("pengaturan"));
    assert!(!strings::HELP_BUTTON.contains("pengaturan"));
}

#[test]
fn escape_closes_onboarding_and_double_escape_still_releases_notes() {
    let layout =
        KeyboardLayout::from_area(Rect::from_min_size(pos2(0.0, 0.0), vec2(1400.0, 300.0)));
    let c4 = natural_14()[0];
    let center = layout.key(c4).unwrap().rect.center();
    let mut state = OnboardingState::new(false);
    let mut input = InputController::new();
    assert_eq!(
        input
            .handle(
                InputEvent::PointerDown {
                    id: MOUSE_POINTER_ID,
                    button: PointerButton::Primary,
                    pos: center,
                },
                &layout,
                true,
            )
            .len(),
        1
    );
    assert!(input.is_pressed(c4));

    assert!(input
        .handle(InputEvent::Escape { time: 1.0 }, &layout, true)
        .is_empty());
    if escape_completes_onboarding(true, TopElement::Onboarding) {
        state.complete_by_user();
    }
    assert!(!state.is_visible());
    assert!(input.is_pressed(c4));

    let released = input.handle(InputEvent::Escape { time: 1.5 }, &layout, true);
    assert!(released.contains(&AudioMessage::NoteOff { note: c4 }));
    assert!(released.contains(&AudioMessage::AllNotesOff));
    assert!(!input.is_pressed(c4));
}

#[test]
fn show_again_does_not_change_persisted_flag() {
    let mut state = OnboardingState::new(true);
    assert!(!state.is_visible());
    state.show_again();
    assert!(state.is_visible());
    assert!(state.is_completed());
    assert!(!state.complete_by_user());
    assert!(!state.is_visible());
    assert!(state.is_completed());
}

#[test]
fn top_element_priority_is_error_then_notice_then_onboarding() {
    assert_eq!(select_top_element(true, true, true), TopElement::AudioError);
    assert_eq!(
        select_top_element(true, false, true),
        TopElement::AudioError
    );
    assert_eq!(
        select_top_element(false, true, true),
        TopElement::SettingsNotice
    );
    assert_eq!(
        select_top_element(false, true, false),
        TopElement::SettingsNotice
    );
    assert_eq!(
        select_top_element(false, false, true),
        TopElement::Onboarding
    );
    assert_eq!(select_top_element(false, false, false), TopElement::None);
}

#[test]
fn status_stabilizer_shows_loading_ready_and_errors_immediately() {
    let start = Instant::now();
    let mut stabilizer = StatusStabilizer::new(AudioStatus::Loading);
    assert!(stabilizer.update(&AudioStatus::Ready, start));
    assert_eq!(stabilizer.displayed(), &AudioStatus::Ready);

    let failed = AudioStatus::Failed("gagal".to_string());
    assert!(stabilizer.update(&failed, start + Duration::from_millis(1)));
    assert_eq!(stabilizer.displayed(), &failed);
    assert!(stabilizer.update(&AudioStatus::Loading, start + Duration::from_millis(2)));
    assert_eq!(stabilizer.displayed(), &AudioStatus::Loading);
    assert!(stabilizer.update(&AudioStatus::Limited, start + Duration::from_millis(3)));
    assert_eq!(stabilizer.displayed(), &AudioStatus::Limited);
}

#[test]
fn status_stabilizer_debounces_ready_limited_for_300ms() {
    let start = Instant::now();
    let stable = Duration::from_millis(STATUS_STABLE_MS);
    let mut stabilizer = StatusStabilizer::new(AudioStatus::Ready);
    assert!(!stabilizer.update(&AudioStatus::Limited, start));
    assert_eq!(stabilizer.displayed(), &AudioStatus::Ready);
    assert_eq!(stabilizer.pending_deadline(), Some(start + stable));
    assert!(!stabilizer.update(&AudioStatus::Limited, start + Duration::from_millis(299)));
    assert_eq!(stabilizer.displayed(), &AudioStatus::Ready);
    assert!(stabilizer.update(&AudioStatus::Limited, start + stable));
    assert_eq!(stabilizer.displayed(), &AudioStatus::Limited);

    let mut cancel = StatusStabilizer::new(AudioStatus::Ready);
    assert!(!cancel.update(&AudioStatus::Limited, start));
    assert!(!cancel.update(&AudioStatus::Ready, start + Duration::from_millis(100)));
    assert_eq!(cancel.pending_deadline(), None);
    assert!(!cancel.update(&AudioStatus::Limited, start + Duration::from_millis(200)));
    assert_eq!(cancel.displayed(), &AudioStatus::Ready);
    assert!(!cancel.update(&AudioStatus::Limited, start + Duration::from_millis(499)));
    assert!(cancel.update(&AudioStatus::Limited, start + Duration::from_millis(500)));

    let mut back = StatusStabilizer::new(AudioStatus::Limited);
    assert!(!back.update(&AudioStatus::Ready, start));
    assert!(!back.update(&AudioStatus::Ready, start + Duration::from_millis(299)));
    assert!(back.update(&AudioStatus::Ready, start + stable));
    assert_eq!(back.displayed(), &AudioStatus::Ready);
}

#[test]
fn snapshot_maps_to_ready_limited_loading_and_failed() {
    let ready = status_from_snapshot(
        AudioSnapshot {
            state: SnapshotState::Running,
            sample_rate: TARGET_SAMPLE_RATE,
            buffer_frames: 256,
        },
        "pesan",
    );
    assert_eq!(ready, AudioStatus::Ready);
    assert!(ready.is_ready());
    assert_eq!(ready.label(), "Audio siap");

    let fallback = status_from_snapshot(
        AudioSnapshot {
            state: SnapshotState::Running,
            sample_rate: TARGET_SAMPLE_RATE,
            buffer_frames: 512,
        },
        "pesan",
    );
    assert_eq!(fallback, AudioStatus::Limited);
    assert!(fallback.is_ready());
    assert_eq!(fallback.label(), "Audio terbatas");

    let other_rate = status_from_snapshot(
        AudioSnapshot {
            state: SnapshotState::Running,
            sample_rate: 44_100,
            buffer_frames: 256,
        },
        "pesan",
    );
    assert_eq!(other_rate, AudioStatus::Limited);

    let loading = status_from_snapshot(
        AudioSnapshot {
            state: SnapshotState::Stopped,
            sample_rate: 0,
            buffer_frames: 0,
        },
        "pesan",
    );
    assert_eq!(loading, AudioStatus::Loading);

    let failed = status_from_snapshot(
        AudioSnapshot {
            state: SnapshotState::Error,
            sample_rate: 48_000,
            buffer_frames: 256,
        },
        "pesan gagal",
    );
    assert_eq!(failed, AudioStatus::Failed("pesan gagal".to_string()));
    assert_eq!(failed.detail(), Some("pesan gagal"));
}

#[test]
fn statuses_have_distinct_labels_icons_and_dot_colors() {
    let statuses = [
        AudioStatus::Loading,
        AudioStatus::Ready,
        AudioStatus::Limited,
        AudioStatus::Failed("x".to_string()),
    ];
    let labels: HashSet<&str> = statuses.iter().map(AudioStatus::label).collect();
    assert_eq!(labels.len(), 4);
    for theme in [Theme::dark(), Theme::light()] {
        let dots: HashSet<[u8; 4]> = statuses
            .iter()
            .map(|status| {
                let color = status.dot_color(&theme);
                [color.r(), color.g(), color.b(), color.a()]
            })
            .collect();
        assert_eq!(dots.len(), 4);
    }
    let icons: HashSet<_> = statuses.iter().map(AudioStatus::icon).collect();
    assert_eq!(icons.len(), 4);
}

#[test]
fn theme_contrast_and_pressed_keys_are_accessible_in_both_themes() {
    for theme in [Theme::dark(), Theme::light()] {
        for background in [
            theme.window_bg,
            theme.top_bar_bg,
            theme.stage_bg,
            theme.footer_bg,
            theme.card_bg,
        ] {
            assert!(contrast_ratio(theme.text_primary, background) >= 4.5);
        }
        for key_bg in [theme.key_idle, theme.key_hover] {
            assert!(contrast_ratio(theme.key_note_label, key_bg) >= 4.5);
            assert!(contrast_ratio(theme.key_binding, key_bg) >= 4.5);
        }
        assert!(contrast_ratio(theme.key_note_label_pressed, theme.key_pressed) >= 4.5);
        assert!(contrast_ratio(theme.key_binding_pressed, theme.key_pressed) >= 4.5);
        assert_ne!(theme.key_idle, theme.key_pressed);
        assert!(contrast_ratio(theme.key_idle, theme.key_pressed) >= 1.8);
    }
    assert_eq!(
        Theme::for_preference(ThemePreference::System, true),
        Theme::dark()
    );
    assert_eq!(
        Theme::for_preference(ThemePreference::System, false),
        Theme::light()
    );
    assert_eq!(
        Theme::for_preference(ThemePreference::Light, true),
        Theme::light()
    );
    assert_eq!(
        Theme::for_preference(ThemePreference::Dark, false),
        Theme::dark()
    );
}
