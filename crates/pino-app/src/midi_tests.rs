use std::sync::atomic::AtomicUsize;
use std::sync::Mutex;

use pino_audio_io::AudioCommand;
use pino_core::settings::{DEFAULT_MASTER_DB, DEFAULT_REVERB};
use pino_input::{MidiDiagnostics, MidiPortInfo, VelocityCurve};
use pino_ui::{AudioMessage, MidiStatus};

use super::*;
use crate::worker::{WorkerCore, WorkerEvent};

#[derive(Clone)]
struct FakePort {
    name: String,
    id: String,
}

struct FakeConnection {
    device: u16,
    sink: MidiSink,
}

struct FakeState {
    ports: Vec<FakePort>,
    connected: Option<FakeConnection>,
    list_calls: usize,
    connect_calls: usize,
    disconnect_calls: usize,
    fail_connect: bool,
}

#[derive(Clone)]
struct FakeBackend {
    state: Arc<Mutex<FakeState>>,
}

impl FakeBackend {
    fn new(names: &[&str]) -> Self {
        let backend = Self {
            state: Arc::new(Mutex::new(FakeState {
                ports: Vec::new(),
                connected: None,
                list_calls: 0,
                connect_calls: 0,
                disconnect_calls: 0,
                fail_connect: false,
            })),
        };
        backend.set_ports(names);
        backend
    }

    fn set_ports(&self, names: &[&str]) {
        let ports = names
            .iter()
            .enumerate()
            .map(|(index, name)| FakePort {
                name: (*name).to_string(),
                id: format!("port-{index}-{name}"),
            })
            .collect();
        self.state.lock().unwrap().ports = ports;
    }

    fn remove_port(&self, name: &str) {
        self.state
            .lock()
            .unwrap()
            .ports
            .retain(|port| port.name != name);
    }

    fn set_fail_connect(&self, fail: bool) {
        self.state.lock().unwrap().fail_connect = fail;
    }

    fn counts(&self) -> (usize, usize, usize) {
        let state = self.state.lock().unwrap();
        (
            state.list_calls,
            state.connect_calls,
            state.disconnect_calls,
        )
    }

    fn connected_sink(&self) -> Option<(u16, MidiSink)> {
        self.state
            .lock()
            .unwrap()
            .connected
            .as_ref()
            .map(|connection| (connection.device, connection.sink.clone()))
    }
}

impl MidiBackend for FakeBackend {
    fn list_ports(&mut self) -> Result<Vec<MidiPortInfo>, String> {
        let mut state = self.state.lock().unwrap();
        state.list_calls += 1;
        Ok(state
            .ports
            .iter()
            .map(|port| MidiPortInfo::new(port.name.as_str()))
            .collect())
    }

    fn connect(
        &mut self,
        index: usize,
        device: u16,
        sink: MidiSink,
    ) -> Result<ConnectedPort, String> {
        let mut state = self.state.lock().unwrap();
        state.connect_calls += 1;
        if state.fail_connect {
            return Err("gagal".to_string());
        }
        let Some(port) = state.ports.get(index) else {
            return Err("tidak ada".to_string());
        };
        let result = ConnectedPort {
            name: port.name.clone(),
            port_id: port.id.clone(),
        };
        state.connected = Some(FakeConnection { device, sink });
        Ok(result)
    }

    fn is_connected(&mut self, port_id: &str) -> bool {
        let state = self.state.lock().unwrap();
        state.ports.iter().any(|port| port.id == port_id)
    }

    fn disconnect(&mut self) {
        let mut state = self.state.lock().unwrap();
        state.disconnect_calls += 1;
        state.connected = None;
    }
}

struct Harness {
    backend: FakeBackend,
    coordinator: MidiCoordinator<FakeBackend>,
    shared: Arc<MidiShared>,
    sink: MidiSink,
    events: Receiver<WorkerEvent>,
    wake_count: Arc<AtomicUsize>,
    start: Instant,
}

impl Harness {
    fn new(ports: &[&str], preferred: Option<&str>) -> Self {
        let backend = FakeBackend::new(ports);
        let (tx, rx) = mpsc::sync_channel::<WorkerEvent>(64);
        let overflow = Arc::new(AtomicBool::new(false));
        let diagnostics = Arc::new(MidiDiagnostics::new());
        let sink = MidiSink::new(tx, overflow, diagnostics);
        let wake_count = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&wake_count);
        let wake: Wake = Arc::new(move || {
            counter.fetch_add(1, Ordering::Relaxed);
        });
        let shared = Arc::new(MidiShared::new(wake));
        let coordinator = MidiCoordinator::new(
            backend.clone(),
            preferred.map(str::to_string),
            sink.clone(),
            Arc::clone(&shared),
        );
        Self {
            backend,
            coordinator,
            shared,
            sink,
            events: rx,
            wake_count,
            start: Instant::now(),
        }
    }

    fn at(&self, seconds: u64, millis: u64) -> Instant {
        self.start + Duration::from_secs(seconds) + Duration::from_millis(millis)
    }
}

fn drain(rx: &Receiver<WorkerEvent>) -> Vec<WorkerEvent> {
    rx.try_iter().collect()
}

fn default_core() -> WorkerCore {
    WorkerCore::new(DEFAULT_MASTER_DB, DEFAULT_REVERB)
}

fn process_events(
    core: &mut WorkerCore,
    events: Vec<WorkerEvent>,
    active: Option<u16>,
) -> Vec<AudioCommand> {
    core.set_active_device(active);
    let mut commands = Vec::new();
    for event in events {
        core.handle_event(event, &mut |command| commands.push(command));
    }
    commands
}

#[test]
fn startup_selection_honors_first_saved_missing_duplicate_and_no_ports() {
    let mut h = Harness::new(&["Keystation 49", "LPK25"], None);
    h.coordinator.start(h.start);
    assert_eq!(
        h.shared.status(),
        MidiStatus::Connected("Keystation 49".to_string())
    );
    assert_eq!(h.coordinator.active_device(), Some(1));
    assert_eq!(h.coordinator.connected_device(), Some(1));
    assert!(h.wake_count.load(Ordering::Relaxed) > 0);
    assert_eq!(h.backend.counts().1, 1);

    let mut h = Harness::new(&["Keystation 49", "LPK25"], Some("LPK25"));
    h.coordinator.start(h.start);
    assert_eq!(
        h.shared.status(),
        MidiStatus::Connected("LPK25".to_string())
    );

    let mut h = Harness::new(&["LPK25"], Some("Roland FP-30"));
    h.coordinator.start(h.start);
    assert_eq!(h.shared.status(), MidiStatus::Disconnected);
    assert_eq!(h.coordinator.active_device(), None);
    assert_eq!(h.backend.counts().1, 0, "tidak boleh fallback ke LPK25");

    let mut h = Harness::new(&[], None);
    h.coordinator.start(h.start);
    assert_eq!(h.shared.status(), MidiStatus::NoDevice);
    assert_eq!(h.backend.counts().1, 0);

    let mut h = Harness::new(&["Nama Sama", "Nama Sama"], Some("Nama Sama"));
    h.coordinator.start(h.start);
    assert_eq!(
        h.shared.status(),
        MidiStatus::Connected("Nama Sama".to_string())
    );
    assert_eq!(h.backend.counts().1, 1);
}

#[test]
fn hot_unplug_detects_after_check_interval_and_reconnect_uses_new_device_id() {
    let mut h = Harness::new(&["A"], None);
    h.coordinator.start(h.start);
    assert_eq!(h.coordinator.active_device(), Some(1));
    assert_eq!(drain(&h.events).len(), 0);

    h.backend.remove_port("A");
    h.coordinator.tick(h.at(0, 900));
    assert_eq!(
        h.shared.status(),
        MidiStatus::Connected("A".to_string()),
        "belum waktunya cek port"
    );
    h.coordinator.tick(h.at(1, 0));
    assert_eq!(h.shared.status(), MidiStatus::Disconnected);
    assert_eq!(h.coordinator.active_device(), None);
    assert_eq!(h.coordinator.connected_device(), None);
    assert_eq!(h.backend.counts().2, 1);
    let events = drain(&h.events);
    assert_eq!(events, vec![WorkerEvent::MidiDisconnected { device: 1 }]);

    h.backend.set_ports(&["A"]);
    h.coordinator.tick(h.at(2, 999));
    assert_eq!(h.shared.status(), MidiStatus::Disconnected);
    assert_eq!(h.backend.counts().1, 1);
    h.coordinator.tick(h.at(3, 0));
    assert_eq!(h.shared.status(), MidiStatus::Connected("A".to_string()));
    assert_eq!(h.coordinator.active_device(), Some(2));
    assert_eq!(h.coordinator.connected_device(), Some(2));
    assert!(h.coordinator.schedule().is_none());
    assert_eq!(h.backend.counts().1, 2);

    // Pesan terlambat dari sambungan lama diabaikan; sambungan baru diterima.
    h.sink.handle_bytes(1, &[0x90, 60, 100]);
    h.sink.handle_bytes(2, &[0x90, 60, 100]);
    let mut core = default_core();
    let mut commands = Vec::new();
    core.set_audio_ready(true, Instant::now(), &mut |command| commands.push(command));
    commands.clear();
    let events = drain(&h.events);
    let out = process_events(&mut core, events, Some(2));
    assert_eq!(
        out,
        vec![AudioCommand::NoteOn {
            note: 60,
            velocity: 100
        }]
    );
    assert_eq!(core.pressed_bits()[0] & (1 << 60), 1 << 60);
}

#[test]
fn reconnect_attempts_run_every_two_seconds_for_thirty_seconds_then_stop() {
    let mut h = Harness::new(&["A"], None);
    h.coordinator.start(h.start);
    h.backend.remove_port("A");
    h.coordinator.tick(h.at(1, 0));
    assert_eq!(h.shared.status(), MidiStatus::Disconnected);
    assert_eq!(h.coordinator.schedule().unwrap().attempts(), 0);

    h.backend.set_ports(&["A"]);
    h.backend.set_fail_connect(true);
    for attempt in 1..=15u32 {
        let seconds = 1 + u64::from(attempt) * 2;
        h.coordinator.tick(h.at(seconds, 0));
        assert_eq!(
            h.backend.counts().1,
            1 + attempt as usize,
            "percobaan sambung ulang ke-{attempt}"
        );
        assert_eq!(h.coordinator.active_device(), None);
        assert_eq!(h.shared.status(), MidiStatus::Disconnected);
        assert_eq!(
            h.coordinator.schedule().unwrap().attempts(),
            attempt,
            "attempt {attempt}"
        );
    }
    h.coordinator.tick(h.at(31, 0));
    assert!(h.coordinator.schedule().is_none());
    assert!(!h.shared.snapshot().reconnecting);
    let calls_after_stop = h.backend.counts().1;
    h.coordinator.tick(h.at(60, 0));
    assert_eq!(h.backend.counts().1, calls_after_stop);
    assert_eq!(h.coordinator.active_device(), None);
}

#[test]
fn rescan_connects_late_device_but_never_disconnects_active_one() {
    let mut h = Harness::new(&["A"], None);
    h.coordinator.start(h.start);
    assert_eq!(h.coordinator.active_device(), Some(1));

    h.backend.set_ports(&["A", "B"]);
    h.shared.request_scan();
    h.coordinator.tick(h.at(0, 500));
    assert_eq!(h.backend.counts().1, 1);
    assert_eq!(h.backend.counts().2, 0);
    assert_eq!(h.coordinator.active_device(), Some(1));
    assert_eq!(h.shared.snapshot().ports, vec!["A", "B"]);

    h.backend.remove_port("A");
    h.coordinator.tick(h.at(1, 0));
    assert_eq!(h.shared.status(), MidiStatus::Disconnected);
    h.backend.set_ports(&["A", "B"]);
    h.shared.request_scan();
    h.coordinator.tick(h.at(1, 200));
    assert_eq!(h.shared.status(), MidiStatus::Connected("A".to_string()));
    assert_eq!(h.coordinator.active_device(), Some(2));
    assert_eq!(h.backend.counts().1, 2);
}

#[test]
fn midi_thread_panic_sets_disconnected_without_killing_app() {
    struct PanicBackend;
    impl MidiBackend for PanicBackend {
        fn list_ports(&mut self) -> Result<Vec<MidiPortInfo>, String> {
            panic!("port error");
        }
        fn connect(
            &mut self,
            _index: usize,
            _device: u16,
            _sink: MidiSink,
        ) -> Result<ConnectedPort, String> {
            panic!("tidak dipanggil");
        }
        fn is_connected(&mut self, _port_id: &str) -> bool {
            false
        }
        fn disconnect(&mut self) {}
    }

    let (tx, _rx) = mpsc::sync_channel::<WorkerEvent>(8);
    let overflow = Arc::new(AtomicBool::new(false));
    let diagnostics = Arc::new(MidiDiagnostics::new());
    let sink = MidiSink::new(tx, overflow, diagnostics);
    let wake_count = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&wake_count);
    let wake: Wake = Arc::new(move || {
        counter.fetch_add(1, Ordering::Relaxed);
    });
    let shared = Arc::new(MidiShared::new(wake));
    let mut service = MidiService::start(PanicBackend, None, sink, Arc::clone(&shared));
    let deadline = Instant::now() + Duration::from_secs(1);
    while shared.status() != MidiStatus::Disconnected && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(shared.status(), MidiStatus::Disconnected);
    assert!(wake_count.load(Ordering::Relaxed) > 0);
    service.stop_with_timeout(Duration::from_millis(200));
}

#[test]
fn slow_port_close_does_not_block_service_stop() {
    struct SlowStopBackend {
        gate: Arc<(Mutex<bool>, std::sync::Condvar)>,
    }
    impl MidiBackend for SlowStopBackend {
        fn list_ports(&mut self) -> Result<Vec<MidiPortInfo>, String> {
            Ok(vec![MidiPortInfo::new("Lambat")])
        }
        fn connect(
            &mut self,
            _index: usize,
            _device: u16,
            _sink: MidiSink,
        ) -> Result<ConnectedPort, String> {
            Ok(ConnectedPort {
                name: "Lambat".to_string(),
                port_id: "slow".to_string(),
            })
        }
        fn is_connected(&mut self, _port_id: &str) -> bool {
            true
        }
        fn disconnect(&mut self) {
            let (lock, cvar) = &*self.gate;
            let mut released = lock.lock().unwrap();
            while !*released {
                released = cvar.wait(released).unwrap();
            }
        }
    }

    let (tx, _rx) = mpsc::sync_channel::<WorkerEvent>(8);
    let sink = MidiSink::new(
        tx,
        Arc::new(AtomicBool::new(false)),
        Arc::new(MidiDiagnostics::new()),
    );
    let wake: Wake = Arc::new(|| {});
    let shared = Arc::new(MidiShared::new(wake));
    let gate = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
    let mut service = MidiService::start(
        SlowStopBackend {
            gate: Arc::clone(&gate),
        },
        None,
        sink,
        Arc::clone(&shared),
    );
    let deadline = Instant::now() + Duration::from_secs(1);
    while shared.status() != MidiStatus::Connected("Lambat".to_string())
        && Instant::now() < deadline
    {
        thread::sleep(Duration::from_millis(5));
    }
    let started = Instant::now();
    service.stop_with_timeout(Duration::from_millis(100));
    assert!(
        started.elapsed() < Duration::from_millis(500),
        "stop harus berbatas waktu walau port lambat ditutup: {:?}",
        started.elapsed()
    );
    let (lock, cvar) = &*gate;
    *lock.lock().unwrap() = true;
    cvar.notify_all();
}

#[test]
fn fake_device_callback_and_velocity_curve_flow_through_worker() {
    let mut h = Harness::new(&["A"], None);
    h.coordinator.start(h.start);
    let (device, sink) = h.backend.connected_sink().expect("perangkat tersambung");
    assert_eq!(device, 1);

    let mut core = default_core();
    core.set_velocity_curve(VelocityCurve::Hard);
    let mut commands = Vec::new();
    core.set_audio_ready(true, Instant::now(), &mut |command| commands.push(command));
    commands.clear();
    sink.handle_bytes(1, &[0x90, 60, 64, 0x90, 61, 100]);
    let events = drain(&h.events);
    assert_eq!(events.len(), 2);
    let out = process_events(&mut core, events, Some(1));
    assert_eq!(
        out,
        vec![AudioCommand::NoteOn {
            note: 60,
            velocity: VelocityCurve::Hard.map_midi(64)
        }]
    );
    assert_eq!(core.out_of_range_note_on(), 1);

    // UI AllNotesOff melepas MIDI lalu MIDI tetap dapat dimainkan.
    let released = process_events(
        &mut core,
        vec![WorkerEvent::Ui(AudioMessage::AllNotesOff)],
        Some(1),
    );
    assert_eq!(released.first(), Some(&AudioCommand::NoteOff { note: 60 }));
    sink.handle_bytes(1, &[0x90, 62, 100]);
    let out = process_events(&mut core, drain(&h.events), Some(1));
    assert_eq!(
        out,
        vec![AudioCommand::NoteOn {
            note: 62,
            velocity: VelocityCurve::Hard.map_midi(100)
        }]
    );
}

#[test]
fn forced_reconnect_reattaches_glitching_cable_and_releases_old_device() {
    let mut h = Harness::new(&["A"], None);
    h.coordinator.start(h.start);
    assert_eq!(h.coordinator.active_device(), Some(1));
    h.backend.remove_port("A");
    h.backend.set_ports(&["A"]);
    h.coordinator.tick(h.at(0, 900));
    assert_eq!(
        h.shared.status(),
        MidiStatus::Connected("A".to_string()),
        "kabel goyang dengan id sama belum terdeteksi polling"
    );
    assert_eq!(h.backend.counts().2, 0);

    h.shared.request_reconnect();
    h.shared.request_reconnect();
    h.coordinator.tick(h.at(0, 950));
    assert_eq!(h.shared.status(), MidiStatus::Connected("A".to_string()));
    assert_eq!(h.coordinator.active_device(), Some(2));
    assert_eq!(h.coordinator.connected_device(), Some(2));
    assert_eq!(h.backend.counts().2, 1);
    assert_eq!(h.backend.counts().1, 2);
    assert_eq!(
        drain(&h.events),
        vec![WorkerEvent::MidiDisconnected { device: 1 }]
    );

    h.sink.handle_bytes(1, &[0x90, 60, 100]);
    h.sink.handle_bytes(2, &[0x90, 62, 100]);
    let events = drain(&h.events);
    let mut core = default_core();
    let mut commands = Vec::new();
    core.set_audio_ready(true, Instant::now(), &mut |command| commands.push(command));
    commands.clear();
    let out = process_events(&mut core, events, Some(2));
    assert_eq!(
        out,
        vec![AudioCommand::NoteOn {
            note: 62,
            velocity: 100
        }],
        "event sambungan lama harus diabaikan"
    );

    h.shared.request_reconnect();
    h.coordinator.tick(h.at(1, 0));
    assert_eq!(h.coordinator.active_device(), Some(3));
    assert_eq!(h.backend.counts().2, 2);
    assert_eq!(
        drain(&h.events),
        vec![WorkerEvent::MidiDisconnected { device: 2 }]
    );
}

#[test]
fn selection_switches_device_releases_old_and_latest_wins() {
    let mut h = Harness::new(&["A", "B", "C"], None);
    h.coordinator.start(h.start);
    assert_eq!(h.coordinator.active_device(), Some(1));
    drain(&h.events);

    h.shared.request_select(Some("B".to_string()));
    h.coordinator.tick(h.at(0, 100));
    assert_eq!(h.shared.status(), MidiStatus::Connected("B".to_string()));
    assert_eq!(h.coordinator.active_device(), Some(2));
    assert_eq!(h.backend.counts().1, 2);
    assert_eq!(h.backend.counts().2, 1);
    assert_eq!(
        drain(&h.events),
        vec![WorkerEvent::MidiDisconnected { device: 1 }]
    );

    let counts = h.backend.counts();
    h.shared.request_select(Some("B".to_string()));
    h.coordinator.tick(h.at(0, 200));
    assert_eq!(h.backend.counts().1, counts.1);
    assert_eq!(h.backend.counts().2, counts.2);
    assert_eq!(h.coordinator.active_device(), Some(2));
    assert!(drain(&h.events).is_empty());

    h.shared.request_select(Some("C".to_string()));
    h.shared.request_select(Some("A".to_string()));
    h.coordinator.tick(h.at(0, 300));
    assert_eq!(h.shared.status(), MidiStatus::Connected("A".to_string()));
    assert_eq!(h.coordinator.active_device(), Some(3));
    assert_eq!(h.backend.counts().1, 3);
    assert_eq!(h.backend.counts().2, 2);
    assert_eq!(
        drain(&h.events),
        vec![WorkerEvent::MidiDisconnected { device: 2 }]
    );

    h.shared.request_select(Some("Missing".to_string()));
    h.coordinator.tick(h.at(0, 400));
    assert_eq!(h.shared.status(), MidiStatus::Disconnected);
    assert_eq!(h.coordinator.active_device(), None);
    assert_eq!(h.coordinator.connected_device(), None);
    let snapshot = h.shared.snapshot();
    assert!(!snapshot.reconnecting);
    assert!(!snapshot.open_failed);
    assert_eq!(snapshot.ports, vec!["A", "B", "C"]);
    assert_eq!(
        h.backend.counts().1,
        3,
        "nama tersimpan hilang tidak fallback"
    );
    assert_eq!(h.backend.counts().2, 3);
    assert_eq!(
        drain(&h.events),
        vec![WorkerEvent::MidiDisconnected { device: 3 }]
    );
}

#[test]
fn auto_selection_keeps_first_device_and_switches_when_active_is_not_first() {
    let mut h = Harness::new(&["A", "B"], Some("A"));
    h.coordinator.start(h.start);
    assert_eq!(h.coordinator.active_device(), Some(1));

    h.shared.request_select(None);
    h.coordinator.tick(h.at(0, 100));
    assert_eq!(h.shared.status(), MidiStatus::Connected("A".to_string()));
    assert_eq!(h.coordinator.active_device(), Some(1));
    assert_eq!(h.backend.counts().1, 1);
    assert_eq!(h.backend.counts().2, 0);
    assert!(drain(&h.events).is_empty());

    h.shared.request_select(Some("B".to_string()));
    h.coordinator.tick(h.at(0, 200));
    assert_eq!(h.coordinator.active_device(), Some(2));
    drain(&h.events);

    h.shared.request_select(None);
    h.coordinator.tick(h.at(0, 300));
    assert_eq!(h.shared.status(), MidiStatus::Connected("A".to_string()));
    assert_eq!(h.coordinator.active_device(), Some(3));
    assert_eq!(h.backend.counts().1, 3);
    assert_eq!(h.backend.counts().2, 2);
    assert_eq!(
        drain(&h.events),
        vec![WorkerEvent::MidiDisconnected { device: 2 }]
    );
}

#[test]
fn open_failure_reports_action_state_and_rescan_recovers() {
    let mut h = Harness::new(&["A"], None);
    h.backend.set_fail_connect(true);
    h.coordinator.start(h.start);
    let snapshot = h.shared.snapshot();
    assert_eq!(snapshot.status, MidiStatus::Disconnected);
    assert!(snapshot.open_failed);
    assert!(snapshot.reconnecting);
    assert_eq!(snapshot.ports, vec!["A"]);

    h.backend.set_fail_connect(false);
    h.shared.request_reconnect();
    h.coordinator.tick(h.at(0, 500));
    let snapshot = h.shared.snapshot();
    assert_eq!(snapshot.status, MidiStatus::Connected("A".to_string()));
    assert!(!snapshot.open_failed);
    assert!(!snapshot.reconnecting);
    assert_eq!(h.coordinator.active_device(), Some(2));
    assert_eq!(h.backend.counts().1, 2);
}

#[test]
fn port_snapshot_updates_and_connects_when_device_appears_while_idle() {
    let mut h = Harness::new(&[], None);
    h.coordinator.start(h.start);
    assert_eq!(h.shared.status(), MidiStatus::NoDevice);
    assert!(h.shared.snapshot().ports.is_empty());

    h.backend.set_ports(&["Baru"]);
    h.coordinator.tick(h.at(1, 0));
    let snapshot = h.shared.snapshot();
    assert_eq!(snapshot.ports, vec!["Baru"]);
    assert_eq!(snapshot.status, MidiStatus::Connected("Baru".to_string()));
    assert_eq!(h.coordinator.active_device(), Some(1));

    h.backend.remove_port("Baru");
    h.coordinator.tick(h.at(2, 0));
    let snapshot = h.shared.snapshot();
    assert!(snapshot.ports.is_empty());
    assert_eq!(snapshot.status, MidiStatus::Disconnected);
    assert!(snapshot.reconnecting);
    assert_eq!(h.coordinator.active_device(), None);
}
