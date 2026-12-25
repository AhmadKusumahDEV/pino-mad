//! Test pemilihan perangkat MIDI dan jadwal sambung ulang murni (P3-002).

use std::time::{Duration, Instant};

use pino_input::{
    select_device, DeviceSelection, MidiPortInfo, ReconnectAction, ReconnectSchedule,
    RECONNECT_INTERVAL, RECONNECT_WINDOW,
};

fn ports(names: &[&str]) -> Vec<MidiPortInfo> {
    names.iter().map(|name| MidiPortInfo::new(*name)).collect()
}

#[test]
fn device_selection_prefers_saved_name_and_never_falls_back() {
    let available = ports(&["Keystation 49", "LPK25", "Keystation 49"]);

    assert_eq!(
        select_device(&available, Some("LPK25")),
        DeviceSelection::Selected(1)
    );
    assert_eq!(
        select_device(&available, Some("Keystation 49")),
        DeviceSelection::Selected(0),
        "nama kembar memilih port pertama tanpa panic"
    );
    assert_eq!(
        select_device(&available, Some("Roland FP-30")),
        DeviceSelection::PreferredMissing,
        "nama tersimpan yang hilang tidak boleh memakai perangkat lain"
    );
    assert_eq!(
        select_device(&available, Some("")),
        DeviceSelection::PreferredMissing
    );
}

#[test]
fn device_selection_uses_first_port_when_never_chosen_and_handles_empty_list() {
    let available = ports(&["Keystation 49", "LPK25"]);
    assert_eq!(
        select_device(&available, None),
        DeviceSelection::Selected(0)
    );
    assert_eq!(select_device(&[], None), DeviceSelection::NoDevices);
    assert_eq!(
        select_device(&[], Some("Keystation 49")),
        DeviceSelection::PreferredMissing
    );
    assert_eq!(MidiPortInfo::new("Keystation 49").name(), "Keystation 49");
}

#[test]
fn reconnect_schedule_attempts_every_two_seconds_for_thirty_seconds_then_stops() {
    let start = Instant::now();
    let mut schedule = ReconnectSchedule::new(start);
    assert_eq!(schedule.attempts(), 0);
    assert_eq!(
        schedule.poll(start + Duration::from_millis(1999)),
        ReconnectAction::Wait
    );
    assert_eq!(schedule.next_attempt_at(), Some(start + RECONNECT_INTERVAL));

    for attempt in 1..=15u32 {
        let now = start + RECONNECT_INTERVAL * attempt;
        assert_eq!(
            schedule.poll(now),
            ReconnectAction::Attempt,
            "percobaan ke-{attempt} pada +{} detik",
            attempt * 2
        );
        assert_eq!(schedule.attempts(), attempt);
        if attempt < 15 {
            assert_eq!(
                schedule.poll(now + Duration::from_millis(500)),
                ReconnectAction::Wait
            );
        }
    }

    let deadline = start + RECONNECT_WINDOW;
    assert_eq!(schedule.poll(deadline), ReconnectAction::Stopped);
    assert!(schedule.is_finished());
    assert_eq!(schedule.next_attempt_at(), None);
    assert_eq!(schedule.poll(deadline), ReconnectAction::Stopped);
    assert_eq!(
        schedule.poll(deadline + Duration::from_secs(60)),
        ReconnectAction::Stopped
    );
    assert_eq!(schedule.attempts(), 15);
}

#[test]
fn reconnect_schedule_does_not_attempt_after_a_long_pause_past_deadline() {
    let start = Instant::now();
    let mut schedule = ReconnectSchedule::new(start);
    assert_eq!(
        schedule.poll(start + Duration::from_secs(31)),
        ReconnectAction::Stopped
    );
    assert_eq!(schedule.attempts(), 0);
    assert!(schedule.is_finished());
}
