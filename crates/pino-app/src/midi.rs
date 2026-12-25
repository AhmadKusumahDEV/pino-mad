//! Thread MIDI: memilih perangkat, membaca callback midir, dan memantau cabut.
//!
//! Callback hanya memakai parser `pino-input` dan `try_send` pesan `Copy` ke
//! channel worker audio; bila channel penuh, penanda atomik diisi agar worker
//! melepas semua nada dan sustain MIDI. Seluruh logika pemilihan dan jadwal
//! sambung ulang berada di `pino-input::midi_device`.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use midir::{MidiInput, MidiInputConnection, MidiInputPort};
use pino_input::midi_device::{
    select_device, DeviceSelection, MidiPortInfo, ReconnectAction, ReconnectSchedule,
};
use pino_input::{MidiDiagnostics, MidiParser};
use pino_ui::MidiStatus;

use crate::audio::WorkerEvent;

/// Interval pemeriksaan daftar port saat perangkat terhubung.
pub(crate) const PORT_CHECK_INTERVAL: Duration = Duration::from_secs(1);
/// Interval tidur loop thread MIDI; tetap responsif untuk stop dan rescan.
pub(crate) const MIDI_LOOP_INTERVAL: Duration = Duration::from_millis(100);
/// Batas waktu menunggu thread MIDI berhenti saat aplikasi ditutup.
pub(crate) const MIDI_STOP_TIMEOUT: Duration = Duration::from_millis(150);

/// Sink callback MIDI menuju worker audio, tanpa alokasi atau logging.
#[derive(Clone)]
pub(crate) struct MidiSink {
    sender: SyncSender<WorkerEvent>,
    overflow: Arc<AtomicBool>,
    diagnostics: Arc<MidiDiagnostics>,
}

impl MidiSink {
    pub(crate) fn new(
        sender: SyncSender<WorkerEvent>,
        overflow: Arc<AtomicBool>,
        diagnostics: Arc<MidiDiagnostics>,
    ) -> Self {
        Self {
            sender,
            overflow,
            diagnostics,
        }
    }

    /// Memparse satu buffer callback dan mengirim setiap event lewat try_send.
    pub(crate) fn handle_bytes(&self, device: u16, bytes: &[u8]) {
        for event in MidiParser::new(bytes, &self.diagnostics) {
            if self
                .sender
                .try_send(WorkerEvent::Midi { device, event })
                .is_err()
            {
                self.overflow.store(true, Ordering::Release);
                break;
            }
        }
    }

    /// Memberi tahu worker bahwa perangkat dengan nomor ini terputus.
    pub(crate) fn send_disconnected(&self, device: u16) {
        if self
            .sender
            .try_send(WorkerEvent::MidiDisconnected { device })
            .is_err()
        {
            self.overflow.store(true, Ordering::Release);
        }
    }
}

/// Port MIDI yang berhasil disambungkan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ConnectedPort {
    pub name: String,
    pub port_id: String,
}

/// Antarmuka perangkat MIDI yang dapat dipalsukan di test.
pub(crate) trait MidiBackend: Send + 'static {
    fn list_ports(&mut self) -> Result<Vec<MidiPortInfo>, String>;
    fn connect(
        &mut self,
        index: usize,
        device: u16,
        sink: MidiSink,
    ) -> Result<ConnectedPort, String>;
    fn is_connected(&mut self, port_id: &str) -> bool;
    fn disconnect(&mut self);
}

struct MidirBackend {
    ports: Vec<MidiInputPort>,
    names: Vec<String>,
    connection: Option<MidiInputConnection<()>>,
}

impl MidirBackend {
    fn new() -> Self {
        Self {
            ports: Vec::new(),
            names: Vec::new(),
            connection: None,
        }
    }

    fn refresh_ports(&mut self) -> Result<(), String> {
        let input = MidiInput::new("Pino").map_err(|_| "Gagal membaca port MIDI.".to_string())?;
        let ports = input.ports();
        let mut kept_ports = Vec::with_capacity(ports.len());
        let mut names = Vec::with_capacity(ports.len());
        for port in ports {
            if let Ok(name) = input.port_name(&port) {
                kept_ports.push(port);
                names.push(name);
            }
        }
        self.ports = kept_ports;
        self.names = names;
        Ok(())
    }
}

impl MidiBackend for MidirBackend {
    fn list_ports(&mut self) -> Result<Vec<MidiPortInfo>, String> {
        self.refresh_ports()?;
        Ok(self
            .names
            .iter()
            .map(|name| MidiPortInfo::new(name.as_str()))
            .collect())
    }

    fn connect(
        &mut self,
        index: usize,
        device: u16,
        sink: MidiSink,
    ) -> Result<ConnectedPort, String> {
        self.disconnect();
        let Some(port) = self.ports.get(index).cloned() else {
            return Err("Perangkat MIDI tidak ditemukan.".to_string());
        };
        let Some(name) = self.names.get(index).cloned() else {
            return Err("Perangkat MIDI tidak ditemukan.".to_string());
        };
        let port_id = port.id();
        let input =
            MidiInput::new("Pino").map_err(|_| "Gagal membuka perangkat MIDI.".to_string())?;
        let connection = input
            .connect(
                &port,
                "Pino",
                move |_timestamp, message, _data| sink.handle_bytes(device, message),
                (),
            )
            .map_err(|_| "Gagal membuka perangkat MIDI.".to_string())?;
        self.connection = Some(connection);
        Ok(ConnectedPort { name, port_id })
    }

    fn is_connected(&mut self, port_id: &str) -> bool {
        let Ok(input) = MidiInput::new("Pino") else {
            return false;
        };
        input.ports().into_iter().any(|port| port.id() == port_id)
    }

    fn disconnect(&mut self) {
        self.connection = None;
    }
}

pub(crate) type Wake = Arc<dyn Fn() + Send + Sync>;

/// State MIDI yang dibagi bersama UI, worker audio, dan thread MIDI.
pub(crate) struct MidiShared {
    status: Arc<Mutex<MidiStatus>>,
    active_device: Arc<AtomicU16>,
    rescan: Arc<AtomicBool>,
    wake: Wake,
}

impl MidiShared {
    pub(crate) fn new(wake: Wake) -> Self {
        Self {
            status: Arc::new(Mutex::new(MidiStatus::NoDevice)),
            active_device: Arc::new(AtomicU16::new(0)),
            rescan: Arc::new(AtomicBool::new(false)),
            wake,
        }
    }

    pub(crate) fn status(&self) -> MidiStatus {
        match self.status.lock() {
            Ok(status) => status.clone(),
            Err(_) => MidiStatus::Disconnected,
        }
    }

    pub(crate) fn active_device(&self) -> Option<u16> {
        match self.active_device.load(Ordering::Acquire) {
            0 => None,
            device => Some(device),
        }
    }

    pub(crate) fn wake(&self) {
        (self.wake)();
    }

    pub(crate) fn request_scan(&self) {
        self.rescan.store(true, Ordering::Release);
    }

    fn take_rescan(&self) -> bool {
        self.rescan.swap(false, Ordering::AcqRel)
    }

    fn set_active_device(&self, device: Option<u16>) {
        self.active_device
            .store(device.unwrap_or(0), Ordering::Release);
    }

    fn set_status(&self, status: MidiStatus) {
        let changed = match self.status.lock() {
            Ok(mut current) => {
                if *current != status {
                    *current = status;
                    true
                } else {
                    false
                }
            }
            Err(_) => false,
        };
        if changed {
            self.wake();
        }
    }
}

struct ConnectedState {
    device: u16,
    port_id: String,
}

/// Logika perangkat MIDI yang deterministik dan dapat diuji tanpa thread.
pub(crate) struct MidiCoordinator<B: MidiBackend> {
    backend: B,
    preferred: Option<String>,
    sink: MidiSink,
    shared: Arc<MidiShared>,
    connected: Option<ConnectedState>,
    schedule: Option<ReconnectSchedule>,
    next_port_check: Option<Instant>,
    next_device_id: u16,
    ever_connected: bool,
}

impl<B: MidiBackend> MidiCoordinator<B> {
    pub(crate) fn new(
        backend: B,
        preferred: Option<String>,
        sink: MidiSink,
        shared: Arc<MidiShared>,
    ) -> Self {
        Self {
            backend,
            preferred,
            sink,
            shared,
            connected: None,
            schedule: None,
            next_port_check: None,
            next_device_id: 1,
            ever_connected: false,
        }
    }

    pub(crate) fn start(&mut self, now: Instant) {
        self.scan_and_connect(now);
    }

    pub(crate) fn tick(&mut self, now: Instant) {
        let rescan = self.shared.take_rescan();
        if rescan && self.connected.is_none() {
            self.scan_and_connect(now);
        }
        if self.connected.is_some() {
            let due = self.next_port_check.is_some_and(|deadline| now >= deadline);
            if due {
                self.next_port_check = Some(now + PORT_CHECK_INTERVAL);
                let port_id = self.connected.as_ref().map(|state| state.port_id.clone());
                if let Some(port_id) = port_id {
                    if !self.backend.is_connected(&port_id) {
                        self.handle_lost(now);
                    }
                }
            }
            return;
        }
        let action = self.schedule.as_mut().map(|schedule| schedule.poll(now));
        match action {
            Some(ReconnectAction::Attempt) => self.scan_and_connect(now),
            Some(ReconnectAction::Stopped) => self.schedule = None,
            Some(ReconnectAction::Wait) | None => {}
        }
    }

    fn scan_and_connect(&mut self, now: Instant) {
        if self.connected.is_some() {
            return;
        }
        let ports = match self.backend.list_ports() {
            Ok(ports) => ports,
            Err(_) => {
                self.shared.set_status(MidiStatus::Disconnected);
                return;
            }
        };
        match select_device(&ports, self.preferred.as_deref()) {
            DeviceSelection::Selected(index) => self.connect_port(index, now),
            DeviceSelection::PreferredMissing => {
                self.shared.set_status(MidiStatus::Disconnected);
            }
            DeviceSelection::NoDevices => {
                let status = if self.ever_connected || self.preferred.is_some() {
                    MidiStatus::Disconnected
                } else {
                    MidiStatus::NoDevice
                };
                self.shared.set_status(status);
            }
        }
    }

    fn connect_port(&mut self, index: usize, now: Instant) {
        let device = self.allocate_device_id();
        self.shared.set_active_device(Some(device));
        match self.backend.connect(index, device, self.sink.clone()) {
            Ok(port) => {
                let name = port.name.clone();
                self.connected = Some(ConnectedState {
                    device,
                    port_id: port.port_id,
                });
                self.schedule = None;
                self.next_port_check = Some(now + PORT_CHECK_INTERVAL);
                self.ever_connected = true;
                self.shared.set_status(MidiStatus::Connected(name));
            }
            Err(_) => {
                self.shared.set_active_device(None);
                self.shared.set_status(MidiStatus::Disconnected);
                if self.schedule.is_none() {
                    self.schedule = Some(ReconnectSchedule::new(now));
                }
            }
        }
    }

    fn handle_lost(&mut self, now: Instant) {
        let Some(state) = self.connected.take() else {
            return;
        };
        self.shared.set_active_device(None);
        self.backend.disconnect();
        self.sink.send_disconnected(state.device);
        self.next_port_check = None;
        self.schedule = Some(ReconnectSchedule::new(now));
        self.shared.set_status(MidiStatus::Disconnected);
    }

    fn allocate_device_id(&mut self) -> u16 {
        let device = if self.next_device_id == 0 {
            1
        } else {
            self.next_device_id
        };
        self.next_device_id = device.wrapping_add(1);
        if self.next_device_id == 0 {
            self.next_device_id = 1;
        }
        device
    }

    pub(crate) fn stop(&mut self) {
        self.shared.set_active_device(None);
        self.connected = None;
        self.next_port_check = None;
        self.backend.disconnect();
    }

    #[cfg(test)]
    pub(crate) fn active_device(&self) -> Option<u16> {
        self.shared.active_device()
    }

    #[cfg(test)]
    pub(crate) fn connected_device(&self) -> Option<u16> {
        self.connected.as_ref().map(|state| state.device)
    }

    #[cfg(test)]
    pub(crate) fn schedule(&self) -> Option<&ReconnectSchedule> {
        self.schedule.as_ref()
    }
}

/// Pegangan thread `pino-midi` dengan penutupan berbatas waktu.
pub(crate) struct MidiService {
    shared: Arc<MidiShared>,
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
    done: Option<Receiver<()>>,
}

impl MidiService {
    pub(crate) fn start<B: MidiBackend>(
        backend: B,
        preferred: Option<String>,
        sink: MidiSink,
        shared: Arc<MidiShared>,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let (done_tx, done_rx) = mpsc::channel();
        let thread_stop = Arc::clone(&stop);
        let thread_shared = Arc::clone(&shared);
        let panic_sink = sink.clone();
        let service_shared = Arc::clone(&shared);
        let spawned = thread::Builder::new()
            .name("pino-midi".to_string())
            .spawn(move || {
                let mut coordinator =
                    MidiCoordinator::new(backend, preferred, sink, Arc::clone(&thread_shared));
                let result = catch_unwind(AssertUnwindSafe(|| {
                    coordinator.start(Instant::now());
                    while !thread_stop.load(Ordering::Acquire) {
                        coordinator.tick(Instant::now());
                        thread::sleep(MIDI_LOOP_INTERVAL);
                    }
                    coordinator.stop();
                }));
                if result.is_err() {
                    let device = thread_shared.active_device();
                    thread_shared.set_active_device(None);
                    if let Some(device) = device {
                        panic_sink.send_disconnected(device);
                    }
                    thread_shared.set_status(MidiStatus::Disconnected);
                }
                let _ = done_tx.send(());
            });
        match spawned {
            Ok(handle) => Self {
                shared: service_shared,
                stop,
                join: Some(handle),
                done: Some(done_rx),
            },
            Err(_) => {
                shared.set_status(MidiStatus::Disconnected);
                Self {
                    shared,
                    stop,
                    join: None,
                    done: None,
                }
            }
        }
    }

    pub(crate) fn request_scan(&self) {
        self.shared.request_scan();
    }

    pub(crate) fn stop_with_timeout(&mut self, timeout: Duration) {
        self.stop.store(true, Ordering::Release);
        let Some(done) = self.done.take() else {
            return;
        };
        if done.recv_timeout(timeout).is_ok() {
            if let Some(handle) = self.join.take() {
                let _ = handle.join();
            }
        } else {
            self.join.take();
        }
    }
}

impl Drop for MidiService {
    fn drop(&mut self) {
        self.stop_with_timeout(MIDI_STOP_TIMEOUT);
    }
}

pub(crate) fn spawn_midir_service(
    preferred: Option<String>,
    sink: MidiSink,
    shared: Arc<MidiShared>,
) -> MidiService {
    MidiService::start(MidirBackend::new(), preferred, sink, shared)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use std::sync::Mutex;

    use pino_input::VelocityCurve;
    use pino_ui::AudioMessage;

    use crate::audio::WorkerCore;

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

    fn process_events(
        core: &mut WorkerCore,
        events: Vec<WorkerEvent>,
        active: Option<u16>,
    ) -> Vec<pino_audio_io::AudioCommand> {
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
        let mut core = WorkerCore::new();
        let mut commands = Vec::new();
        core.set_audio_ready(true, &mut |command| commands.push(command));
        commands.clear();
        let events = drain(&h.events);
        let out = process_events(&mut core, events, Some(2));
        assert_eq!(
            out,
            vec![pino_audio_io::AudioCommand::NoteOn {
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

        h.shared.request_scan();
        h.coordinator.tick(h.at(0, 500));
        assert_eq!(h.backend.counts().1, 1);
        assert_eq!(h.backend.counts().2, 0);
        assert_eq!(h.coordinator.active_device(), Some(1));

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

        let mut core = WorkerCore::new();
        core.set_velocity_curve(VelocityCurve::Hard);
        let mut commands = Vec::new();
        core.set_audio_ready(true, &mut |command| commands.push(command));
        commands.clear();
        sink.handle_bytes(1, &[0x90, 60, 64, 0x90, 61, 100]);
        let events = drain(&h.events);
        assert_eq!(events.len(), 2);
        let out = process_events(&mut core, events, Some(1));
        assert_eq!(
            out,
            vec![pino_audio_io::AudioCommand::NoteOn {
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
        assert_eq!(
            released.first(),
            Some(&pino_audio_io::AudioCommand::NoteOff { note: 60 })
        );
        sink.handle_bytes(1, &[0x90, 62, 100]);
        let out = process_events(&mut core, drain(&h.events), Some(1));
        assert_eq!(
            out,
            vec![pino_audio_io::AudioCommand::NoteOn {
                note: 62,
                velocity: VelocityCurve::Hard.map_midi(100)
            }]
        );
    }
}
