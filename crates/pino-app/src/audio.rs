//! Jembatan audio untuk `pino-app`: worker thread memuat sample, membuka
//! stream, menggabungkan event UI dan MIDI, dan meneruskan perintah ke host.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use pino_audio_io::{AudioBackend, AudioCommand, CpalHost, EngineState as HostEngineState};
use pino_input::{MidiDiagnostics, VelocityCurve};
use pino_ui::{
    status_from_snapshot, strings, AudioControl, AudioMessage, AudioSnapshot, AudioStatus,
    MidiSnapshot, MidiStatus, PressedNotes, SnapshotState,
};

use crate::assets;
use crate::midi::{
    spawn_midir_service, MidiService, MidiShared, MidiSink, Wake, MIDI_STOP_TIMEOUT,
};
use crate::worker::{PressedSnapshot, WorkerCore, WorkerEvent};

const SNAPSHOT_POLL_INTERVAL: Duration = Duration::from_millis(50);
const STOP_WAIT: Duration = Duration::from_millis(150);
/// Kapasitas tetap channel event worker (UI dan MIDI).
pub(crate) const WORKER_EVENT_CAPACITY: usize = 1024;

enum WorkerCommand {
    Retry,
    Stop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WorkerState {
    Running,
    Failed,
}

struct SharedState {
    wake: Wake,
    status: Arc<Mutex<AudioStatus>>,
    midi_shared: Arc<MidiShared>,
    pressed: Arc<PressedSnapshot>,
    midi_note_events: Arc<AtomicU64>,
    velocity_curve: Arc<AtomicU8>,
    sustain_active: Arc<AtomicBool>,
    midi_sustain_active: Arc<AtomicBool>,
    master_db: Arc<AtomicU32>,
    reverb_mix: Arc<AtomicU32>,
    ui_overflow: Arc<AtomicBool>,
    midi_overflow: Arc<AtomicBool>,
    diagnostics: Arc<MidiDiagnostics>,
}

impl SharedState {
    fn wake(&self) {
        (self.wake)();
    }
}

const CURVE_SOFT: u8 = 0;
const CURVE_LINEAR: u8 = 1;
const CURVE_HARD: u8 = 2;

fn encode_curve(curve: VelocityCurve) -> u8 {
    match curve {
        VelocityCurve::Soft => CURVE_SOFT,
        VelocityCurve::Linear => CURVE_LINEAR,
        VelocityCurve::Hard => CURVE_HARD,
    }
}

fn decode_curve(value: u8) -> VelocityCurve {
    match value {
        CURVE_SOFT => VelocityCurve::Soft,
        CURVE_HARD => VelocityCurve::Hard,
        _ => VelocityCurve::Linear,
    }
}

/// Implementasi [`AudioControl`] berbasis worker thread dan channel.
pub struct AppAudio {
    shared: Arc<SharedState>,
    events: Option<SyncSender<WorkerEvent>>,
    control: Option<Sender<WorkerCommand>>,
    worker: Option<JoinHandle<()>>,
    done: Option<Receiver<()>>,
    midi_service: Option<MidiService>,
    preferred_midi: Option<String>,
}

impl AppAudio {
    /// Memulai worker audio dan thread MIDI. `wake` dipanggil saat state berubah.
    pub(crate) fn start<F>(
        wake: F,
        preferred_midi: Option<String>,
        master_db: f32,
        reverb_mix: f32,
    ) -> Self
    where
        F: Fn() + Send + Sync + 'static,
    {
        let wake: Wake = Arc::new(wake);
        let midi_shared = Arc::new(MidiShared::new(Arc::clone(&wake)));
        let shared = Arc::new(SharedState {
            wake,
            status: Arc::new(Mutex::new(AudioStatus::Loading)),
            midi_shared,
            pressed: Arc::new(PressedSnapshot::default()),
            midi_note_events: Arc::new(AtomicU64::new(0)),
            velocity_curve: Arc::new(AtomicU8::new(encode_curve(VelocityCurve::Linear))),
            sustain_active: Arc::new(AtomicBool::new(false)),
            midi_sustain_active: Arc::new(AtomicBool::new(false)),
            master_db: Arc::new(AtomicU32::new(master_db.to_bits())),
            reverb_mix: Arc::new(AtomicU32::new(reverb_mix.to_bits())),
            ui_overflow: Arc::new(AtomicBool::new(false)),
            midi_overflow: Arc::new(AtomicBool::new(false)),
            diagnostics: Arc::new(MidiDiagnostics::new()),
        });
        let mut app = Self {
            shared,
            events: None,
            control: None,
            worker: None,
            done: None,
            midi_service: None,
            preferred_midi,
        };
        app.spawn_pipeline();
        app
    }

    fn spawn_pipeline(&mut self) {
        self.shared.ui_overflow.store(false, Ordering::Release);
        self.shared.midi_overflow.store(false, Ordering::Release);
        let (event_tx, event_rx) = mpsc::sync_channel(WORKER_EVENT_CAPACITY);
        let (control_tx, control_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let shared = Arc::clone(&self.shared);
        let spawned = thread::Builder::new()
            .name("pino-audio".to_string())
            .spawn(move || run_worker(event_rx, control_rx, shared, done_tx));
        match spawned {
            Ok(handle) => {
                self.events = Some(event_tx.clone());
                self.control = Some(control_tx);
                self.worker = Some(handle);
                self.done = Some(done_rx);
                let sink = MidiSink::new(
                    event_tx,
                    Arc::clone(&self.shared.midi_overflow),
                    Arc::clone(&self.shared.diagnostics),
                );
                self.midi_service = Some(spawn_midir_service(
                    self.preferred_midi.clone(),
                    sink,
                    Arc::clone(&self.shared.midi_shared),
                ));
            }
            Err(_) => {
                publish_status(
                    &self.shared.status,
                    AudioStatus::Failed(strings::AUDIO_WORKER_FAILED.to_string()),
                    &self.shared.wake,
                );
            }
        }
    }

    fn stop_worker(&mut self) {
        if let Some(control) = self.control.take() {
            let _ = control.send(WorkerCommand::Stop);
        }
        if let Some(done) = self.done.take() {
            if done.recv_timeout(STOP_WAIT).is_ok() {
                if let Some(handle) = self.worker.take() {
                    let _ = handle.join();
                }
            } else {
                self.worker.take();
            }
        } else {
            self.worker.take();
        }
    }

    fn stop_pipeline(&mut self) {
        self.stop_worker();
        if let Some(mut midi) = self.midi_service.take() {
            midi.stop_with_timeout(MIDI_STOP_TIMEOUT);
        }
        self.events = None;
    }
}

impl AudioControl for AppAudio {
    fn status(&self) -> AudioStatus {
        match self.shared.status.lock() {
            Ok(status) => status.clone(),
            Err(_) => AudioStatus::Failed(strings::AUDIO_RUNTIME_ERROR.to_string()),
        }
    }

    fn send(&mut self, message: AudioMessage) {
        match message {
            AudioMessage::SetMasterGainDb(db) => {
                self.shared.master_db.store(db.to_bits(), Ordering::Release);
            }
            AudioMessage::SetReverbMix(mix) => {
                self.shared
                    .reverb_mix
                    .store(mix.to_bits(), Ordering::Release);
            }
            _ => {}
        }
        if let Some(events) = self.events.as_ref() {
            if events.try_send(WorkerEvent::Ui(message)).is_err() {
                self.shared.ui_overflow.store(true, Ordering::Release);
            }
        }
    }

    fn retry(&mut self) {
        let allowed = match self.shared.status.lock() {
            Ok(mut current) if current.is_failed() => {
                *current = AudioStatus::Loading;
                true
            }
            _ => false,
        };
        if !allowed {
            return;
        }
        if let Some(control) = &self.control {
            if control.send(WorkerCommand::Retry).is_ok() {
                return;
            }
        }
        self.stop_pipeline();
        self.spawn_pipeline();
    }

    fn stop(&mut self) {
        self.stop_pipeline();
    }

    fn pressed_notes(&self) -> PressedNotes {
        self.shared.pressed.load()
    }

    fn midi_status(&self) -> MidiStatus {
        self.shared.midi_shared.status()
    }

    fn midi_snapshot(&self) -> MidiSnapshot {
        self.shared.midi_shared.snapshot()
    }

    fn midi_note_count(&self) -> u64 {
        self.shared.midi_note_events.load(Ordering::Acquire)
    }

    fn set_velocity_curve(&mut self, curve: VelocityCurve) {
        self.shared
            .velocity_curve
            .store(encode_curve(curve), Ordering::Release);
    }

    fn request_midi_scan(&mut self) {
        if let Some(midi) = &self.midi_service {
            midi.request_scan();
        }
    }

    fn request_midi_reconnect(&mut self) {
        if let Some(midi) = &self.midi_service {
            midi.request_reconnect();
        }
    }

    fn request_midi_select(&mut self, device: Option<String>) {
        self.preferred_midi = device.clone();
        if let Some(midi) = &self.midi_service {
            midi.request_select(device);
        }
    }

    fn sustain_active(&self) -> bool {
        self.shared.sustain_active.load(Ordering::Acquire)
    }

    fn midi_sustain_active(&self) -> bool {
        self.shared.midi_sustain_active.load(Ordering::Acquire)
    }
}

impl Drop for AppAudio {
    fn drop(&mut self) {
        self.stop_pipeline();
    }
}

fn run_worker(
    events: Receiver<WorkerEvent>,
    control: Receiver<WorkerCommand>,
    shared: Arc<SharedState>,
    done: Sender<()>,
) {
    let mut host = CpalHost::new();
    let initial_master_db = f32::from_bits(shared.master_db.load(Ordering::Acquire));
    let initial_reverb_mix = f32::from_bits(shared.reverb_mix.load(Ordering::Acquire));
    let mut core = WorkerCore::new(initial_master_db, initial_reverb_mix);
    let mut last_pressed = [u64::MAX; 2];
    let mut last_sustain = !core.sustain_active();
    let mut last_midi_sustain = !core.midi_sustain_active();
    let mut last_core_notes = 0u64;
    let mut published_notes = shared.midi_note_events.load(Ordering::Acquire);
    let mut last_curve = decode_curve(shared.velocity_curve.load(Ordering::Acquire));
    let mut last_master_db = initial_master_db;
    let mut last_reverb_mix = initial_reverb_mix;
    core.set_velocity_curve(last_curve);
    core.set_active_device(shared.midi_shared.active_device());
    let mut state = start_host_for_worker(
        &mut host,
        &events,
        &mut core,
        &shared,
        &mut last_curve,
        &mut last_master_db,
        &mut last_reverb_mix,
    );
    sync_shared(
        &core,
        &shared,
        &mut last_pressed,
        &mut last_sustain,
        &mut last_midi_sustain,
        &mut last_core_notes,
        &mut published_notes,
    );

    loop {
        if handle_control(
            &control,
            &events,
            &mut host,
            &mut state,
            &mut core,
            &shared,
            &mut last_curve,
            &mut last_master_db,
            &mut last_reverb_mix,
        ) {
            break;
        }
        let now = Instant::now();
        {
            let mut emit = |command| forward_to_host(&mut host, state, command);
            sync_controls(
                &mut core,
                &shared,
                &mut last_curve,
                &mut last_master_db,
                &mut last_reverb_mix,
                &mut emit,
            );
            core.poll_volume_ramp(now);
        }
        sync_shared(
            &core,
            &shared,
            &mut last_pressed,
            &mut last_sustain,
            &mut last_midi_sustain,
            &mut last_core_notes,
            &mut published_notes,
        );
        let first = match events.recv_timeout(SNAPSHOT_POLL_INTERVAL) {
            Ok(event) => Some(event),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => break,
        };
        if first.is_none() && state == WorkerState::Running {
            let new_state = refresh_runtime_status(&host, &shared);
            if new_state != state {
                state = new_state;
                let running = state == WorkerState::Running;
                let mut emit = |command| forward_to_host(&mut host, state, command);
                core.set_audio_ready(running, Instant::now(), &mut emit);
            }
        }
        {
            let mut emit = |command| forward_to_host(&mut host, state, command);
            if let Some(event) = first {
                sync_controls(
                    &mut core,
                    &shared,
                    &mut last_curve,
                    &mut last_master_db,
                    &mut last_reverb_mix,
                    &mut emit,
                );
                core.poll_volume_ramp(Instant::now());
                core.handle_event(event, &mut emit);
                while let Ok(event) = events.try_recv() {
                    sync_controls(
                        &mut core,
                        &shared,
                        &mut last_curve,
                        &mut last_master_db,
                        &mut last_reverb_mix,
                        &mut emit,
                    );
                    core.poll_volume_ramp(Instant::now());
                    core.handle_event(event, &mut emit);
                }
            }
        }
        if shared.midi_overflow.swap(false, Ordering::AcqRel) {
            let mut emit = |command| forward_to_host(&mut host, state, command);
            core.handle_midi_overflow(&mut emit);
        }
        if shared.ui_overflow.swap(false, Ordering::AcqRel) {
            let mut emit = |command| forward_to_host(&mut host, state, command);
            core.handle_ui_overflow(&mut emit);
        }
        sync_shared(
            &core,
            &shared,
            &mut last_pressed,
            &mut last_sustain,
            &mut last_midi_sustain,
            &mut last_core_notes,
            &mut published_notes,
        );
    }

    host.stop();
    let _ = done.send(());
}

#[allow(clippy::too_many_arguments)]
fn handle_control(
    control: &Receiver<WorkerCommand>,
    events: &Receiver<WorkerEvent>,
    host: &mut CpalHost,
    state: &mut WorkerState,
    core: &mut WorkerCore,
    shared: &SharedState,
    last_curve: &mut VelocityCurve,
    last_master_db: &mut f32,
    last_reverb_mix: &mut f32,
) -> bool {
    loop {
        match control.try_recv() {
            Ok(WorkerCommand::Stop) => return true,
            Ok(WorkerCommand::Retry) => {
                host.stop();
                *host = CpalHost::new();
                core.reset_state();
                publish_status(&shared.status, AudioStatus::Loading, &shared.wake);
                *state = start_host_for_worker(
                    host,
                    events,
                    core,
                    shared,
                    last_curve,
                    last_master_db,
                    last_reverb_mix,
                );
            }
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => return true,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_controls(
    core: &mut WorkerCore,
    shared: &SharedState,
    last_curve: &mut VelocityCurve,
    last_master_db: &mut f32,
    last_reverb_mix: &mut f32,
    emit: &mut impl FnMut(AudioCommand),
) {
    let curve = decode_curve(shared.velocity_curve.load(Ordering::Acquire));
    if curve != *last_curve {
        core.set_velocity_curve(curve);
        *last_curve = curve;
    }
    core.set_active_device(shared.midi_shared.active_device());
    let master_db = f32::from_bits(shared.master_db.load(Ordering::Acquire));
    if master_db.to_bits() != last_master_db.to_bits() {
        *last_master_db = master_db;
        core.set_master_gain_db(master_db, emit);
    }
    let reverb_mix = f32::from_bits(shared.reverb_mix.load(Ordering::Acquire));
    if reverb_mix.to_bits() != last_reverb_mix.to_bits() {
        *last_reverb_mix = reverb_mix;
        core.set_reverb_mix(reverb_mix, emit);
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_shared(
    core: &WorkerCore,
    shared: &SharedState,
    last_pressed: &mut [u64; 2],
    last_sustain: &mut bool,
    last_midi_sustain: &mut bool,
    last_core_notes: &mut u64,
    published_notes: &mut u64,
) {
    let bits = core.pressed_bits();
    if bits != *last_pressed {
        *last_pressed = bits;
        shared.pressed.store(bits);
        shared.wake();
    }
    let sustain = core.sustain_active();
    if sustain != *last_sustain {
        *last_sustain = sustain;
        shared.sustain_active.store(sustain, Ordering::Release);
        shared.wake();
    }
    let midi_sustain = core.midi_sustain_active();
    if midi_sustain != *last_midi_sustain {
        *last_midi_sustain = midi_sustain;
        shared
            .midi_sustain_active
            .store(midi_sustain, Ordering::Release);
        shared.wake();
    }
    let core_notes = core.midi_note_events();
    if core_notes != *last_core_notes {
        let delta = core_notes.saturating_sub(*last_core_notes);
        *published_notes = published_notes.saturating_add(delta);
        *last_core_notes = core_notes;
        shared
            .midi_note_events
            .store(*published_notes, Ordering::Release);
    }
}

fn forward_to_host(host: &mut CpalHost, state: WorkerState, command: AudioCommand) {
    if state == WorkerState::Running {
        host.send_command(command);
    }
}

#[allow(clippy::too_many_arguments)]
fn start_host_for_worker(
    host: &mut CpalHost,
    events: &Receiver<WorkerEvent>,
    core: &mut WorkerCore,
    shared: &SharedState,
    last_curve: &mut VelocityCurve,
    last_master_db: &mut f32,
    last_reverb_mix: &mut f32,
) -> WorkerState {
    match start_host(host) {
        Ok(()) => {
            drain_events_while_loading(
                events,
                core,
                shared,
                last_curve,
                last_master_db,
                last_reverb_mix,
            );
            sync_controls(
                core,
                shared,
                last_curve,
                last_master_db,
                last_reverb_mix,
                &mut |_| {},
            );
            let mut emit = |command| forward_to_host(host, WorkerState::Running, command);
            core.set_audio_ready(true, Instant::now(), &mut emit);
            publish_status(&shared.status, status_from_host(host), &shared.wake);
            WorkerState::Running
        }
        Err(message) => {
            drain_events_while_loading(
                events,
                core,
                shared,
                last_curve,
                last_master_db,
                last_reverb_mix,
            );
            sync_controls(
                core,
                shared,
                last_curve,
                last_master_db,
                last_reverb_mix,
                &mut |_| {},
            );
            publish_status(&shared.status, AudioStatus::Failed(message), &shared.wake);
            WorkerState::Failed
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn drain_events_while_loading(
    events: &Receiver<WorkerEvent>,
    core: &mut WorkerCore,
    shared: &SharedState,
    last_curve: &mut VelocityCurve,
    last_master_db: &mut f32,
    last_reverb_mix: &mut f32,
) {
    let mut drop_command = |_command: AudioCommand| {};
    while let Ok(event) = events.try_recv() {
        sync_controls(
            core,
            shared,
            last_curve,
            last_master_db,
            last_reverb_mix,
            &mut drop_command,
        );
        core.poll_volume_ramp(Instant::now());
        core.handle_event(event, &mut drop_command);
    }
    if shared.midi_overflow.swap(false, Ordering::AcqRel) {
        core.handle_midi_overflow(&mut drop_command);
    }
    if shared.ui_overflow.swap(false, Ordering::AcqRel) {
        core.handle_ui_overflow(&mut drop_command);
    }
}

fn start_host(host: &mut CpalHost) -> Result<(), String> {
    let manifest = assets::runtime_manifest()?;
    host.start(&manifest).map_err(|error| error.to_string())
}

fn refresh_runtime_status(host: &CpalHost, shared: &SharedState) -> WorkerState {
    let new_status = status_from_host(host);
    publish_status(&shared.status, new_status.clone(), &shared.wake);
    if new_status.is_failed() {
        WorkerState::Failed
    } else {
        WorkerState::Running
    }
}

fn status_from_host(host: &CpalHost) -> AudioStatus {
    let snapshot = host.snapshot();
    if snapshot.error_callbacks > 0 || snapshot.state == HostEngineState::Error {
        return AudioStatus::Failed(strings::AUDIO_RUNTIME_ERROR.to_string());
    }
    let state = match snapshot.state {
        HostEngineState::Stopped => SnapshotState::Stopped,
        HostEngineState::Running => SnapshotState::Running,
        HostEngineState::Error => SnapshotState::Error,
    };
    status_from_snapshot(
        AudioSnapshot {
            state,
            sample_rate: snapshot.sample_rate,
            buffer_frames: snapshot.buffer_frames,
        },
        strings::AUDIO_RUNTIME_ERROR,
    )
}

fn publish_status(status: &Arc<Mutex<AudioStatus>>, new_status: AudioStatus, wake: &Wake) -> bool {
    let changed = match status.lock() {
        Ok(mut current) => {
            if *current != new_status {
                *current = new_status;
                true
            } else {
                false
            }
        }
        Err(_) => false,
    };
    if changed {
        wake();
    }
    changed
}

#[cfg(test)]
#[path = "audio_tests.rs"]
mod tests;
