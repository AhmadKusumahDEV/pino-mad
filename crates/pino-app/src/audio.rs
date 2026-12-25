//! Jembatan audio untuk `pino-app`: worker thread memuat sample, membuka
//! stream, menggabungkan event UI dan MIDI, dan meneruskan perintah ke host.

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use pino_audio_io::{AudioBackend, AudioCommand, CpalHost, EngineState as HostEngineState};
use pino_core::NoteId;
use pino_input::{
    InputRouter, MidiDiagnostics, MidiEvent, RoutedEvent, RoutedEvents, VelocityCurve,
};
use pino_ui::{
    status_from_snapshot, strings, AudioControl, AudioMessage, AudioSnapshot, AudioStatus,
    MidiStatus, PressedNotes, SnapshotState,
};

use crate::assets;
use crate::midi::{
    spawn_midir_service, MidiService, MidiShared, MidiSink, Wake, MIDI_STOP_TIMEOUT,
};

const SNAPSHOT_POLL_INTERVAL: Duration = Duration::from_millis(50);
const STOP_WAIT: Duration = Duration::from_millis(150);
/// Kapasitas tetap channel event worker (UI dan MIDI).
pub(crate) const WORKER_EVENT_CAPACITY: usize = 1024;

/// Event kecil Copy dari UI atau callback MIDI menuju worker audio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum WorkerEvent {
    Ui(AudioMessage),
    Midi { device: u16, event: MidiEvent },
    MidiDisconnected { device: u16 },
}

enum WorkerCommand {
    Retry,
    Stop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WorkerState {
    Running,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EventOrigin {
    Ui,
    Midi,
    MidiControl,
}

struct SharedState {
    wake: Wake,
    status: Arc<Mutex<AudioStatus>>,
    midi_shared: Arc<MidiShared>,
    pressed: Arc<PressedSnapshot>,
    midi_note_events: Arc<AtomicU64>,
    velocity_curve: Arc<AtomicU8>,
    sustain_active: Arc<AtomicBool>,
    ui_overflow: Arc<AtomicBool>,
    midi_overflow: Arc<AtomicBool>,
    diagnostics: Arc<MidiDiagnostics>,
}

impl SharedState {
    fn wake(&self) {
        (self.wake)();
    }
}

/// Snapshot bit 128 nada dengan seqlock atomik tanpa lock.
#[derive(Default)]
pub(crate) struct PressedSnapshot {
    version: AtomicU64,
    low: AtomicU64,
    high: AtomicU64,
}

impl PressedSnapshot {
    pub(crate) fn store(&self, bits: [u64; 2]) {
        let version = self.version.load(Ordering::Relaxed);
        self.version
            .store(version.wrapping_add(1), Ordering::Release);
        self.low.store(bits[0], Ordering::Relaxed);
        self.high.store(bits[1], Ordering::Relaxed);
        self.version
            .store(version.wrapping_add(2), Ordering::Release);
    }

    pub(crate) fn load(&self) -> PressedNotes {
        loop {
            let before = self.version.load(Ordering::Acquire);
            if before & 1 != 0 {
                std::hint::spin_loop();
                continue;
            }
            let low = self.low.load(Ordering::Relaxed);
            let high = self.high.load(Ordering::Relaxed);
            let after = self.version.load(Ordering::Acquire);
            if before == after && after & 1 == 0 {
                return PressedNotes::from_bits([low, high]);
            }
        }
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

/// Gerbang audio siap: nada yang ditekan sebelum siap tidak dibunyikan
/// terlambat dan pelepasannya tidak dikirim ke engine.
struct EngineGate {
    ready: bool,
    sounding: [u64; 2],
}

impl EngineGate {
    const fn new() -> Self {
        Self {
            ready: false,
            sounding: [0; 2],
        }
    }

    fn set_ready(&mut self, ready: bool) {
        self.ready = ready;
        self.sounding = [0; 2];
    }

    fn note_on(&mut self, note: NoteId, velocity: u8) -> Option<AudioCommand> {
        if !self.ready {
            return None;
        }
        let raw = usize::from(note.value());
        self.sounding[raw / 64] |= 1u64 << (raw % 64);
        Some(AudioCommand::NoteOn {
            note: note.value(),
            velocity,
        })
    }

    fn note_off(&mut self, note: NoteId) -> Option<AudioCommand> {
        if !self.ready {
            return None;
        }
        let raw = usize::from(note.value());
        let mask = 1u64 << (raw % 64);
        if self.sounding[raw / 64] & mask == 0 {
            return None;
        }
        self.sounding[raw / 64] &= !mask;
        Some(AudioCommand::NoteOff { note: note.value() })
    }

    fn sustain(&self, active: bool) -> Option<AudioCommand> {
        self.ready.then_some(AudioCommand::Sustain(active))
    }

    fn all_notes_off(&mut self) -> Option<AudioCommand> {
        if !self.ready {
            return None;
        }
        self.sounding = [0; 2];
        Some(AudioCommand::AllNotesOff)
    }
}

/// Inti worker murni: routing gabungan, gate audio siap, dan counter.
pub(crate) struct WorkerCore {
    router: InputRouter,
    gate: EngineGate,
    midi_note_events: u64,
}

impl WorkerCore {
    pub(crate) fn new() -> Self {
        Self {
            router: InputRouter::new(),
            gate: EngineGate::new(),
            midi_note_events: 0,
        }
    }

    pub(crate) fn set_audio_ready(&mut self, ready: bool, emit: &mut impl FnMut(AudioCommand)) {
        if self.gate.ready == ready {
            return;
        }
        self.gate.set_ready(ready);
        if ready {
            emit(AudioCommand::Sustain(self.router.is_sustain_active()));
        }
    }

    pub(crate) fn reset_state(&mut self) {
        self.router.clear_state();
        self.gate.set_ready(false);
    }

    pub(crate) fn set_active_device(&mut self, device: Option<u16>) {
        self.router.set_active_device(device);
    }

    pub(crate) fn set_velocity_curve(&mut self, curve: VelocityCurve) {
        self.router.set_velocity_curve(curve);
    }

    pub(crate) fn handle_event(&mut self, event: WorkerEvent, emit: &mut impl FnMut(AudioCommand)) {
        match event {
            WorkerEvent::Ui(message) => self.handle_ui(message, emit),
            WorkerEvent::Midi { device, event } => self.handle_midi(device, event, emit),
            WorkerEvent::MidiDisconnected { device } => {
                let events = self.router.disconnect_device(device);
                self.emit_routed(events, EventOrigin::MidiControl, emit);
            }
        }
    }

    pub(crate) fn handle_midi_overflow(&mut self, emit: &mut impl FnMut(AudioCommand)) {
        let events = self.router.release_all_midi();
        self.emit_routed(events, EventOrigin::MidiControl, emit);
    }

    pub(crate) fn handle_ui_overflow(&mut self, emit: &mut impl FnMut(AudioCommand)) {
        let events = self.router.release_all_ui();
        self.emit_routed(events, EventOrigin::Ui, emit);
    }

    fn handle_ui(&mut self, message: AudioMessage, emit: &mut impl FnMut(AudioCommand)) {
        match message {
            AudioMessage::NoteOn { note, velocity } => {
                let event = self.router.ui_note_on(note, velocity);
                self.emit_one(event, EventOrigin::Ui, emit);
            }
            AudioMessage::NoteOff { note } => {
                let event = self.router.ui_note_off(note);
                self.emit_one(event, EventOrigin::Ui, emit);
            }
            AudioMessage::Sustain(active) => {
                let event = self.router.ui_sustain(active);
                self.emit_one(event, EventOrigin::Ui, emit);
            }
            AudioMessage::AllNotesOff => {
                let events = self.router.ui_all_notes_off();
                self.emit_routed(events, EventOrigin::Ui, emit);
            }
            AudioMessage::SetMasterGainDb(db) => {
                if self.gate.ready {
                    emit(AudioCommand::SetMasterGainDb(db));
                }
            }
            AudioMessage::SetReverbMix(mix) => {
                if self.gate.ready {
                    emit(AudioCommand::SetReverbMix(mix));
                }
            }
        }
    }

    fn handle_midi(&mut self, device: u16, event: MidiEvent, emit: &mut impl FnMut(AudioCommand)) {
        match event {
            MidiEvent::NoteOn {
                channel,
                note,
                velocity,
            } => {
                let routed = self.router.midi_note_on(device, channel, note, velocity);
                self.emit_one(routed, EventOrigin::Midi, emit);
            }
            MidiEvent::NoteOff { channel, note } => {
                let routed = self.router.midi_note_off(device, channel, note);
                self.emit_one(routed, EventOrigin::Midi, emit);
            }
            MidiEvent::Sustain { channel, active } => {
                let routed = self.router.midi_sustain(device, channel, active);
                self.emit_one(routed, EventOrigin::Midi, emit);
            }
            MidiEvent::AllNotesOff { channel } => {
                let events = self.router.midi_all_notes_off(device, channel);
                self.emit_routed(events, EventOrigin::Midi, emit);
            }
        }
    }

    fn emit_one(
        &mut self,
        event: Option<RoutedEvent>,
        origin: EventOrigin,
        emit: &mut impl FnMut(AudioCommand),
    ) {
        let Some(event) = event else {
            return;
        };
        match event {
            RoutedEvent::NoteOn { note, velocity } => {
                if let Some(command) = self.gate.note_on(note, velocity) {
                    if origin == EventOrigin::Midi {
                        self.midi_note_events = self.midi_note_events.saturating_add(1);
                    }
                    emit(command);
                }
            }
            RoutedEvent::NoteOff { note } => {
                if let Some(command) = self.gate.note_off(note) {
                    emit(command);
                }
            }
            RoutedEvent::Sustain(active) => {
                if let Some(command) = self.gate.sustain(active) {
                    emit(command);
                }
            }
            RoutedEvent::AllNotesOff => {
                if let Some(command) = self.gate.all_notes_off() {
                    emit(command);
                }
            }
        }
    }

    fn emit_routed(
        &mut self,
        events: RoutedEvents,
        origin: EventOrigin,
        emit: &mut impl FnMut(AudioCommand),
    ) {
        for event in events {
            self.emit_one(Some(event), origin, emit);
        }
    }

    pub(crate) fn pressed_bits(&self) -> [u64; 2] {
        self.router.pressed_bits()
    }

    pub(crate) fn sustain_active(&self) -> bool {
        self.router.is_sustain_active()
    }

    pub(crate) fn midi_note_events(&self) -> u64 {
        self.midi_note_events
    }

    #[cfg(test)]
    pub(crate) fn out_of_range_note_on(&self) -> u64 {
        self.router.out_of_range_note_on()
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
    pub(crate) fn start<F>(wake: F, preferred_midi: Option<String>) -> Self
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

    fn sustain_active(&self) -> bool {
        self.shared.sustain_active.load(Ordering::Acquire)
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
    let mut core = WorkerCore::new();
    let mut last_pressed = [u64::MAX; 2];
    let mut last_sustain = !core.sustain_active();
    let mut last_core_notes = 0u64;
    let mut published_notes = shared.midi_note_events.load(Ordering::Acquire);
    let mut last_curve = decode_curve(shared.velocity_curve.load(Ordering::Acquire));
    core.set_velocity_curve(last_curve);
    core.set_active_device(shared.midi_shared.active_device());
    let mut state = start_host_for_worker(&mut host, &events, &mut core, &shared, &mut last_curve);
    sync_shared(
        &core,
        &shared,
        &mut last_pressed,
        &mut last_sustain,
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
        ) {
            break;
        }
        sync_shared(
            &core,
            &shared,
            &mut last_pressed,
            &mut last_sustain,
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
                core.set_audio_ready(running, &mut emit);
            }
        }
        {
            let mut emit = |command| forward_to_host(&mut host, state, command);
            if let Some(event) = first {
                sync_controls(&mut core, &shared, &mut last_curve);
                core.handle_event(event, &mut emit);
                while let Ok(event) = events.try_recv() {
                    sync_controls(&mut core, &shared, &mut last_curve);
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
            &mut last_core_notes,
            &mut published_notes,
        );
    }

    host.stop();
    let _ = done.send(());
}

fn handle_control(
    control: &Receiver<WorkerCommand>,
    events: &Receiver<WorkerEvent>,
    host: &mut CpalHost,
    state: &mut WorkerState,
    core: &mut WorkerCore,
    shared: &SharedState,
    last_curve: &mut VelocityCurve,
) -> bool {
    loop {
        match control.try_recv() {
            Ok(WorkerCommand::Stop) => return true,
            Ok(WorkerCommand::Retry) => {
                host.stop();
                *host = CpalHost::new();
                core.reset_state();
                publish_status(&shared.status, AudioStatus::Loading, &shared.wake);
                *state = start_host_for_worker(host, events, core, shared, last_curve);
            }
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => return true,
        }
    }
}

fn sync_controls(core: &mut WorkerCore, shared: &SharedState, last_curve: &mut VelocityCurve) {
    let curve = decode_curve(shared.velocity_curve.load(Ordering::Acquire));
    if curve != *last_curve {
        core.set_velocity_curve(curve);
        *last_curve = curve;
    }
    core.set_active_device(shared.midi_shared.active_device());
}

fn sync_shared(
    core: &WorkerCore,
    shared: &SharedState,
    last_pressed: &mut [u64; 2],
    last_sustain: &mut bool,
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

fn start_host_for_worker(
    host: &mut CpalHost,
    events: &Receiver<WorkerEvent>,
    core: &mut WorkerCore,
    shared: &SharedState,
    last_curve: &mut VelocityCurve,
) -> WorkerState {
    match start_host(host) {
        Ok(()) => {
            drain_events_while_loading(events, core, shared, last_curve);
            let mut emit = |command| forward_to_host(host, WorkerState::Running, command);
            core.set_audio_ready(true, &mut emit);
            publish_status(&shared.status, status_from_host(host), &shared.wake);
            WorkerState::Running
        }
        Err(message) => {
            drain_events_while_loading(events, core, shared, last_curve);
            publish_status(&shared.status, AudioStatus::Failed(message), &shared.wake);
            WorkerState::Failed
        }
    }
}

fn drain_events_while_loading(
    events: &Receiver<WorkerEvent>,
    core: &mut WorkerCore,
    shared: &SharedState,
    last_curve: &mut VelocityCurve,
) {
    let mut drop_command = |_command: AudioCommand| {};
    while let Ok(event) = events.try_recv() {
        sync_controls(core, shared, last_curve);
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
mod tests {
    use super::*;
    use pino_input::MidiEvent;
    use pino_ui::MidiStatus;
    use std::sync::atomic::AtomicUsize;

    fn note(value: u8) -> NoteId {
        NoteId::new(value).expect("nomor MIDI valid")
    }

    fn midi_note_on(device: u16, channel: u8, value: u8, velocity: u8) -> WorkerEvent {
        WorkerEvent::Midi {
            device,
            event: MidiEvent::NoteOn {
                channel,
                note: note(value),
                velocity,
            },
        }
    }

    fn midi_note_off(device: u16, channel: u8, value: u8) -> WorkerEvent {
        WorkerEvent::Midi {
            device,
            event: MidiEvent::NoteOff {
                channel,
                note: note(value),
            },
        }
    }

    fn midi_sustain(device: u16, channel: u8, active: bool) -> WorkerEvent {
        WorkerEvent::Midi {
            device,
            event: MidiEvent::Sustain { channel, active },
        }
    }

    fn send_event(core: &mut WorkerCore, event: WorkerEvent) -> Vec<AudioCommand> {
        let mut out = Vec::new();
        core.handle_event(event, &mut |command| out.push(command));
        out
    }

    fn set_ready(core: &mut WorkerCore, ready: bool) -> Vec<AudioCommand> {
        let mut out = Vec::new();
        core.set_audio_ready(ready, &mut |command| out.push(command));
        out
    }

    fn midi_overflow(core: &mut WorkerCore) -> Vec<AudioCommand> {
        let mut out = Vec::new();
        core.handle_midi_overflow(&mut |command| out.push(command));
        out
    }

    fn ui_overflow(core: &mut WorkerCore) -> Vec<AudioCommand> {
        let mut out = Vec::new();
        core.handle_ui_overflow(&mut |command| out.push(command));
        out
    }

    #[test]
    fn copy_event_and_snapshot_round_trip() {
        fn assert_copy<T: Copy>() {}
        assert_copy::<WorkerEvent>();
        assert_copy::<MidiEvent>();

        let snapshot = PressedSnapshot::default();
        assert!(snapshot.load().is_empty());
        snapshot.store([1 << 60, 1 << 1]);
        let loaded = snapshot.load();
        assert!(loaded.contains(note(60)));
        assert!(loaded.contains(note(65)));
        assert!(!loaded.contains(note(62)));
        assert_eq!(loaded.bits(), [1 << 60, 1 << 1]);
    }

    #[test]
    fn loading_and_failed_audio_update_state_without_sounding_then_resync() {
        let mut core = WorkerCore::new();
        core.set_active_device(Some(1));
        assert!(send_event(&mut core, midi_note_on(1, 0, 60, 100)).is_empty());
        assert!(send_event(&mut core, midi_sustain(1, 0, true)).is_empty());
        assert_eq!(core.pressed_bits()[0] & (1 << 60), 1 << 60);
        assert!(core.sustain_active());
        assert_eq!(core.midi_note_events(), 0);

        // Siap: hanya status sustain sekarang yang dikirim, bukan NoteOn lama.
        assert_eq!(
            set_ready(&mut core, true),
            vec![AudioCommand::Sustain(true)]
        );
        assert_eq!(core.midi_note_events(), 0);

        // Pelepasan sustain dan nada yang tidak pernah berbunyi tetap konsisten.
        assert_eq!(
            send_event(&mut core, midi_sustain(1, 0, false)),
            vec![AudioCommand::Sustain(false)]
        );
        assert!(send_event(&mut core, midi_note_off(1, 0, 60)).is_empty());
        assert_eq!(core.pressed_bits()[0] & (1 << 60), 0);

        // Nada baru saat siap benar-benar berbunyi dan dihitung.
        assert_eq!(
            send_event(&mut core, midi_note_on(1, 0, 60, 100)),
            vec![AudioCommand::NoteOn {
                note: 60,
                velocity: 100
            }]
        );
        assert_eq!(core.midi_note_events(), 1);
        assert_eq!(
            send_event(&mut core, midi_note_off(1, 0, 60)),
            vec![AudioCommand::NoteOff { note: 60 }]
        );

        // Gagal lalu siap lagi: status sustain dikirim, tidak ada note lama.
        assert_eq!(send_event(&mut core, midi_note_on(1, 0, 62, 90)).len(), 1);
        assert!(set_ready(&mut core, false).is_empty());
        assert_eq!(
            set_ready(&mut core, true),
            vec![AudioCommand::Sustain(false)]
        );
        assert!(send_event(&mut core, midi_note_off(1, 0, 62)).is_empty());
        assert_eq!(core.midi_note_events(), 2);
    }

    #[test]
    fn retry_reset_clears_old_notes_sustain_and_keeps_midi_playable() {
        let mut core = WorkerCore::new();
        core.set_active_device(Some(1));
        let _ = set_ready(&mut core, true);
        let _ = send_event(
            &mut core,
            WorkerEvent::Ui(AudioMessage::NoteOn {
                note: note(60),
                velocity: 92,
            }),
        );
        let _ = send_event(&mut core, midi_note_on(1, 0, 62, 100));
        let _ = send_event(&mut core, midi_sustain(1, 0, true));
        assert!(core.sustain_active());
        assert_ne!(core.pressed_bits(), [0, 0]);
        let notes_before = core.midi_note_events();

        core.reset_state();
        assert_eq!(core.pressed_bits(), [0, 0]);
        assert!(!core.sustain_active());
        assert_eq!(core.midi_note_events(), notes_before);

        assert_eq!(
            set_ready(&mut core, true),
            vec![AudioCommand::Sustain(false)]
        );
        assert!(send_event(&mut core, midi_note_off(1, 0, 62)).is_empty());
        assert_eq!(
            send_event(&mut core, midi_note_on(1, 0, 64, 100)),
            vec![AudioCommand::NoteOn {
                note: 64,
                velocity: 100
            }]
        );
    }

    #[test]
    fn disconnect_while_chord_and_pedal_held_releases_only_that_device() {
        let mut core = WorkerCore::new();
        core.set_active_device(Some(1));
        let _ = set_ready(&mut core, true);
        let _ = send_event(
            &mut core,
            WorkerEvent::Ui(AudioMessage::NoteOn {
                note: note(60),
                velocity: 92,
            }),
        );
        let _ = send_event(&mut core, midi_note_on(1, 0, 60, 100));
        let _ = send_event(&mut core, midi_note_on(1, 0, 64, 100));
        let _ = send_event(&mut core, midi_note_on(1, 0, 67, 100));
        let _ = send_event(&mut core, midi_sustain(1, 0, true));

        core.set_active_device(None);
        let released = send_event(&mut core, WorkerEvent::MidiDisconnected { device: 1 });
        assert_eq!(
            released,
            vec![
                AudioCommand::NoteOff { note: 64 },
                AudioCommand::NoteOff { note: 67 },
                AudioCommand::Sustain(false),
            ]
        );
        assert!(core.pressed_bits()[0] & (1 << 60) != 0, "C4 UI tetap");
        assert!(!core.sustain_active());
        assert!(send_event(&mut core, midi_note_on(1, 0, 62, 100)).is_empty());

        // Sambungan baru memakai nomor device baru; nada langsung berbunyi.
        core.set_active_device(Some(2));
        assert_eq!(
            send_event(&mut core, midi_note_on(2, 0, 62, 100)),
            vec![AudioCommand::NoteOn {
                note: 62,
                velocity: 100
            }]
        );
        assert_eq!(
            send_event(&mut core, WorkerEvent::Ui(AudioMessage::AllNotesOff)),
            vec![
                AudioCommand::NoteOff { note: 60 },
                AudioCommand::NoteOff { note: 62 },
                AudioCommand::AllNotesOff,
            ]
        );
    }

    #[test]
    fn ui_all_notes_off_releases_midi_and_next_midi_note_plays_while_unfocused() {
        let mut core = WorkerCore::new();
        core.set_active_device(Some(3));
        let _ = set_ready(&mut core, true);
        let _ = send_event(&mut core, midi_note_on(3, 0, 60, 100));
        let _ = send_event(&mut core, midi_sustain(3, 0, true));
        let released = send_event(&mut core, WorkerEvent::Ui(AudioMessage::AllNotesOff));
        assert_eq!(
            released,
            vec![
                AudioCommand::NoteOff { note: 60 },
                AudioCommand::Sustain(false),
                AudioCommand::AllNotesOff,
            ]
        );
        assert_eq!(core.pressed_bits(), [0, 0]);
        assert_eq!(
            send_event(&mut core, midi_note_on(3, 0, 64, 100)),
            vec![AudioCommand::NoteOn {
                note: 64,
                velocity: 100
            }]
        );
    }

    #[test]
    fn ui_and_midi_share_note_through_worker_in_both_release_orders() {
        // UI dulu, MIDI terakhir.
        let mut core = WorkerCore::new();
        core.set_active_device(Some(1));
        let _ = set_ready(&mut core, true);
        assert_eq!(
            send_event(
                &mut core,
                WorkerEvent::Ui(AudioMessage::NoteOn {
                    note: note(60),
                    velocity: 92,
                })
            ),
            vec![AudioCommand::NoteOn {
                note: 60,
                velocity: 92
            }]
        );
        assert!(send_event(&mut core, midi_note_on(1, 0, 60, 100)).is_empty());
        assert!(send_event(
            &mut core,
            WorkerEvent::Ui(AudioMessage::NoteOff { note: note(60) })
        )
        .is_empty());
        assert_eq!(
            send_event(&mut core, midi_note_off(1, 0, 60)),
            vec![AudioCommand::NoteOff { note: 60 }]
        );

        // MIDI dulu, UI terakhir.
        let mut core = WorkerCore::new();
        core.set_active_device(Some(1));
        let _ = set_ready(&mut core, true);
        assert_eq!(
            send_event(&mut core, midi_note_on(1, 0, 64, 80)),
            vec![AudioCommand::NoteOn {
                note: 64,
                velocity: 80
            }]
        );
        assert!(send_event(
            &mut core,
            WorkerEvent::Ui(AudioMessage::NoteOn {
                note: note(64),
                velocity: 92,
            })
        )
        .is_empty());
        assert!(send_event(&mut core, midi_note_off(1, 0, 64)).is_empty());
        assert_eq!(
            send_event(
                &mut core,
                WorkerEvent::Ui(AudioMessage::NoteOff { note: note(64) })
            ),
            vec![AudioCommand::NoteOff { note: 64 }]
        );
    }

    #[test]
    fn velocity_curve_setting_and_midi_cc123_apply_in_worker() {
        let mut core = WorkerCore::new();
        core.set_active_device(Some(1));
        let _ = set_ready(&mut core, true);
        core.set_velocity_curve(VelocityCurve::Soft);
        assert_eq!(
            send_event(&mut core, midi_note_on(1, 0, 60, 64)),
            vec![AudioCommand::NoteOn {
                note: 60,
                velocity: VelocityCurve::Soft.map_midi(64),
            }]
        );
        assert_eq!(
            send_event(&mut core, midi_note_on(1, 0, 61, 100)),
            vec![],
            "nada di luar Natural 14 diabaikan"
        );
        assert_eq!(core.out_of_range_note_on(), 1);
        let _ = send_event(&mut core, midi_sustain(1, 0, true));
        let released = send_event(
            &mut core,
            WorkerEvent::Midi {
                device: 1,
                event: MidiEvent::AllNotesOff { channel: 0 },
            },
        );
        assert_eq!(
            released,
            vec![
                AudioCommand::NoteOff { note: 60 },
                AudioCommand::Sustain(false),
            ]
        );
        assert_eq!(core.pressed_bits(), [0, 0]);
    }

    #[test]
    fn overflow_release_preserves_other_source_and_ui_channel_full_sets_flag() {
        let mut core = WorkerCore::new();
        core.set_active_device(Some(1));
        let _ = set_ready(&mut core, true);
        let _ = send_event(
            &mut core,
            WorkerEvent::Ui(AudioMessage::NoteOn {
                note: note(60),
                velocity: 92,
            }),
        );
        let _ = send_event(&mut core, midi_note_on(1, 0, 62, 100));
        let _ = send_event(&mut core, midi_sustain(1, 0, true));
        let _ = send_event(&mut core, WorkerEvent::Ui(AudioMessage::Sustain(true)));

        assert_eq!(
            midi_overflow(&mut core),
            vec![AudioCommand::NoteOff { note: 62 }]
        );
        assert!(core.pressed_bits()[0] & (1 << 60) != 0);
        assert!(core.sustain_active());
        assert_eq!(send_event(&mut core, midi_note_on(1, 0, 64, 100)).len(), 1);

        // Channel UI penuh dengan kapasitas 1 mengisi penanda atomik.
        let (tx, _rx) = mpsc::sync_channel::<WorkerEvent>(1);
        let overflow = AtomicBool::new(false);
        let event = WorkerEvent::Ui(AudioMessage::NoteOn {
            note: note(67),
            velocity: 92,
        });
        assert!(tx.try_send(event).is_ok());
        assert!(tx.try_send(event).is_err());
        overflow.store(true, Ordering::Release);
        assert!(overflow.load(Ordering::Acquire));

        // UI overflow hanya melepas UI; MIDI tetap.
        let ui_released = ui_overflow(&mut core);
        assert!(ui_released.contains(&AudioCommand::NoteOff { note: 60 }));
        assert!(ui_released.contains(&AudioCommand::Sustain(false)));
        assert!(!ui_released.contains(&AudioCommand::NoteOff { note: 64 }));
        assert!(core.pressed_bits()[1] & 1 != 0);
        assert!(!core.sustain_active());
    }

    #[test]
    fn midi_channel_full_sets_atomic_and_worker_releases_all_midi() {
        let (tx, rx) = mpsc::sync_channel::<WorkerEvent>(2);
        let overflow = Arc::new(AtomicBool::new(false));
        let diagnostics = Arc::new(MidiDiagnostics::new());
        let sink = MidiSink::new(tx, Arc::clone(&overflow), diagnostics);
        sink.handle_bytes(
            1,
            &[
                0x90, 60, 100, // NoteOn C4
                0x90, 64, 100, // NoteOn E4
                0x90, 67, 100, // NoteOn G4 -> penuh
                0x90, 72, 100, // tidak dikirim
            ],
        );
        assert!(overflow.load(Ordering::Acquire));
        assert_eq!(rx.try_iter().count(), 2);

        // Worker memproses dua event yang sempat masuk lalu melepas semua MIDI.
        let (tx2, rx2) = mpsc::sync_channel::<WorkerEvent>(8);
        let overflow2 = Arc::new(AtomicBool::new(false));
        let diagnostics2 = Arc::new(MidiDiagnostics::new());
        let sink2 = MidiSink::new(tx2, Arc::clone(&overflow2), diagnostics2);
        let mut core = WorkerCore::new();
        core.set_active_device(Some(1));
        let _ = set_ready(&mut core, true);
        let _ = send_event(
            &mut core,
            WorkerEvent::Ui(AudioMessage::NoteOn {
                note: note(60),
                velocity: 92,
            }),
        );
        sink2.handle_bytes(1, &[0x90, 62, 100, 0x90, 64, 100]);
        let mut commands = Vec::new();
        for event in rx2.try_iter() {
            core.handle_event(event, &mut |command| commands.push(command));
        }
        assert_eq!(commands.len(), 2);
        assert!(!overflow2.load(Ordering::Acquire));
        let released = midi_overflow(&mut core);
        assert_eq!(
            released,
            vec![
                AudioCommand::NoteOff { note: 62 },
                AudioCommand::NoteOff { note: 64 },
            ]
        );
        assert!(core.pressed_bits()[0] & (1 << 60) != 0);
    }

    #[test]
    fn status_retry_helper_only_accepts_failed_state() {
        let status = Arc::new(Mutex::new(AudioStatus::Failed("gagal".to_string())));
        let wake_count = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&wake_count);
        let wake: Wake = Arc::new(move || {
            counter.fetch_add(1, Ordering::Relaxed);
        });
        assert!(!publish_status(
            &status,
            AudioStatus::Failed("gagal".to_string()),
            &wake
        ));
        assert_eq!(wake_count.load(Ordering::Relaxed), 0);
        assert!(publish_status(&status, AudioStatus::Loading, &wake));
        assert_eq!(status.lock().unwrap().clone(), AudioStatus::Loading);
        assert_eq!(wake_count.load(Ordering::Relaxed), 1);
        assert_eq!(MidiStatus::NoDevice, MidiStatus::default());
    }

    #[test]
    fn worker_wake_only_fires_on_snapshot_or_sustain_changes() {
        let wake_count = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&wake_count);
        let wake: Wake = Arc::new(move || {
            counter.fetch_add(1, Ordering::Relaxed);
        });
        let shared = SharedState {
            wake: Arc::clone(&wake),
            status: Arc::new(Mutex::new(AudioStatus::Loading)),
            midi_shared: Arc::new(MidiShared::new(wake)),
            pressed: Arc::new(PressedSnapshot::default()),
            midi_note_events: Arc::new(AtomicU64::new(0)),
            velocity_curve: Arc::new(AtomicU8::new(CURVE_LINEAR)),
            sustain_active: Arc::new(AtomicBool::new(false)),
            ui_overflow: Arc::new(AtomicBool::new(false)),
            midi_overflow: Arc::new(AtomicBool::new(false)),
            diagnostics: Arc::new(MidiDiagnostics::new()),
        };
        let mut core = WorkerCore::new();
        core.set_active_device(Some(1));
        let mut last_pressed = [u64::MAX; 2];
        let mut last_sustain = !core.sustain_active();
        let mut last_core_notes = 0;
        let mut published_notes = 0;
        let mut sync = |core: &WorkerCore| {
            sync_shared(
                core,
                &shared,
                &mut last_pressed,
                &mut last_sustain,
                &mut last_core_notes,
                &mut published_notes,
            );
        };
        sync(&core);
        let initial = wake_count.load(Ordering::Relaxed);
        assert_eq!(
            initial, 2,
            "pressed dan sustain awal masing-masing diumumkan"
        );
        sync(&core);
        assert_eq!(
            wake_count.load(Ordering::Relaxed),
            initial,
            "tidak bangun saat state tidak berubah"
        );

        let _ = send_event(&mut core, midi_note_on(1, 0, 60, 100));
        sync(&core);
        assert_eq!(wake_count.load(Ordering::Relaxed), initial + 1);
        let after_note = wake_count.load(Ordering::Relaxed);
        sync(&core);
        assert_eq!(wake_count.load(Ordering::Relaxed), after_note);
        assert_eq!(shared.midi_note_events.load(Ordering::Acquire), 0);

        let _ = send_event(&mut core, midi_sustain(1, 0, true));
        sync(&core);
        assert_eq!(wake_count.load(Ordering::Relaxed), after_note + 1);
        assert!(shared.sustain_active.load(Ordering::Acquire));
    }
}
