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

use crate::worker::WorkerEvent;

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
#[path = "midi_tests.rs"]
mod tests;
