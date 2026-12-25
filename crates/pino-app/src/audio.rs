//! Jembatan audio untuk `pino-app`: worker thread memuat sample, membuka
//! stream, meneruskan pesan kecil ke antrean rtrb, dan bisa dimulai ulang.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use pino_audio_io::{AudioBackend, AudioCommand, CpalHost, EngineState as HostEngineState};
use pino_ui::{
    status_from_snapshot, strings, AudioControl, AudioMessage, AudioSnapshot, AudioStatus,
    SnapshotState,
};

use crate::assets;

const SNAPSHOT_POLL_INTERVAL: Duration = Duration::from_millis(50);
const STOP_WAIT: Duration = Duration::from_millis(150);

enum WorkerCommand {
    Audio(AudioMessage),
    Retry,
    Stop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WorkerState {
    Running,
    Failed,
}

/// Implementasi [`AudioControl`] berbasis worker thread dan channel.
pub struct AppAudio {
    commands: Option<Sender<WorkerCommand>>,
    status: Arc<Mutex<AudioStatus>>,
    worker: Option<JoinHandle<()>>,
    done: Option<Receiver<()>>,
}

impl AppAudio {
    /// Memulai worker audio. Window tetap responsif selama sample dimuat.
    pub fn start() -> Self {
        let status = Arc::new(Mutex::new(AudioStatus::Loading));
        let mut app = Self {
            commands: None,
            status,
            worker: None,
            done: None,
        };
        app.spawn_worker();
        app
    }

    fn spawn_worker(&mut self) {
        let (command_tx, command_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let worker_status = Arc::clone(&self.status);
        match thread::Builder::new()
            .name("pino-audio".to_string())
            .spawn(move || run_worker(command_rx, worker_status, done_tx))
        {
            Ok(handle) => {
                self.commands = Some(command_tx);
                self.worker = Some(handle);
                self.done = Some(done_rx);
            }
            Err(_) => {
                publish_status(
                    &self.status,
                    AudioStatus::Failed(strings::AUDIO_WORKER_FAILED.to_string()),
                );
            }
        }
    }

    fn stop_worker(&mut self) {
        if let Some(commands) = self.commands.take() {
            let _ = commands.send(WorkerCommand::Stop);
        }
        if let Some(done) = self.done.take() {
            if done.recv_timeout(STOP_WAIT).is_ok() {
                if let Some(handle) = self.worker.take() {
                    let _ = handle.join();
                }
            } else {
                // Worker masih memuat sample dan tidak dapat dibatalkan; lepaskan
                // agar penutupan window tidak tertahan.
                self.worker.take();
            }
        }
    }
}

impl AudioControl for AppAudio {
    fn status(&self) -> AudioStatus {
        match self.status.lock() {
            Ok(status) => status.clone(),
            Err(_) => AudioStatus::Failed(strings::AUDIO_RUNTIME_ERROR.to_string()),
        }
    }

    fn send(&mut self, message: AudioMessage) {
        if let Some(commands) = self.commands.as_ref() {
            let _ = commands.send(WorkerCommand::Audio(message));
        }
    }

    fn retry(&mut self) {
        let allowed = match self.status.lock() {
            Ok(mut current) if current.is_failed() => {
                *current = AudioStatus::Loading;
                true
            }
            _ => false,
        };
        if !allowed {
            return;
        }
        if let Some(commands) = &self.commands {
            if commands.send(WorkerCommand::Retry).is_ok() {
                return;
            }
        }
        // Channel worker sudah tidak hidup; bersihkan lalu mulai worker baru.
        self.commands = None;
        self.done = None;
        self.worker.take();
        self.spawn_worker();
    }

    fn stop(&mut self) {
        self.stop_worker();
    }
}

impl Drop for AppAudio {
    fn drop(&mut self) {
        self.stop_worker();
    }
}

fn run_worker(
    commands: Receiver<WorkerCommand>,
    status: Arc<Mutex<AudioStatus>>,
    done: Sender<()>,
) {
    let mut host = CpalHost::new();
    let mut state = start_host_or_status(&mut host, &status);

    loop {
        let command = if state == WorkerState::Running {
            match commands.recv_timeout(SNAPSHOT_POLL_INTERVAL) {
                Ok(command) => Some(command),
                Err(RecvTimeoutError::Timeout) => {
                    state = refresh_runtime_status(&host, &status);
                    None
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match commands.recv() {
                Ok(command) => Some(command),
                Err(_) => break,
            }
        };
        let Some(command) = command else {
            continue;
        };
        match command {
            WorkerCommand::Audio(message) => {
                if state == WorkerState::Running {
                    forward_message(&mut host, message);
                }
            }
            WorkerCommand::Retry => {
                // Hentikan stream lama lebih dulu agar tidak ada dua stream hidup.
                host.stop();
                host = CpalHost::new();
                publish_status(&status, AudioStatus::Loading);
                state = start_host_or_status(&mut host, &status);
            }
            WorkerCommand::Stop => break,
        }
    }

    host.stop();
    let _ = done.send(());
}

fn start_host_or_status(host: &mut CpalHost, status: &Arc<Mutex<AudioStatus>>) -> WorkerState {
    match start_host(host) {
        Ok(()) => {
            publish_status(status, status_from_host(host));
            WorkerState::Running
        }
        Err(message) => {
            publish_status(status, AudioStatus::Failed(message));
            WorkerState::Failed
        }
    }
}

fn start_host(host: &mut CpalHost) -> Result<(), String> {
    let manifest = assets::runtime_manifest()?;
    host.start(&manifest).map_err(|error| error.to_string())
}

fn forward_message(host: &mut CpalHost, message: AudioMessage) {
    host.send_command(audio_command(message));
}

fn audio_command(message: AudioMessage) -> AudioCommand {
    match message {
        AudioMessage::NoteOn { note, velocity } => AudioCommand::NoteOn {
            note: note.value(),
            velocity,
        },
        AudioMessage::NoteOff { note } => AudioCommand::NoteOff { note: note.value() },
        AudioMessage::Sustain(active) => AudioCommand::Sustain(active),
        AudioMessage::AllNotesOff => AudioCommand::AllNotesOff,
        AudioMessage::SetMasterGainDb(db) => AudioCommand::SetMasterGainDb(db),
        AudioMessage::SetReverbMix(mix) => AudioCommand::SetReverbMix(mix),
    }
}

fn refresh_runtime_status(host: &CpalHost, status: &Arc<Mutex<AudioStatus>>) -> WorkerState {
    let new_status = status_from_host(host);
    publish_status(status, new_status.clone());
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

fn publish_status(status: &Arc<Mutex<AudioStatus>>, new_status: AudioStatus) {
    if let Ok(mut current) = status.lock() {
        if *current != new_status {
            *current = new_status;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_only_accepts_failed_state_and_ignores_repeat_clicks() {
        let (tx, rx) = mpsc::channel::<WorkerCommand>();
        let status = Arc::new(Mutex::new(AudioStatus::Failed("gagal".to_string())));
        let mut audio = AppAudio {
            commands: Some(tx),
            status,
            worker: None,
            done: None,
        };

        audio.retry();
        assert_eq!(audio.status(), AudioStatus::Loading);
        assert!(matches!(rx.try_recv(), Ok(WorkerCommand::Retry)));

        audio.retry();
        assert_eq!(audio.status(), AudioStatus::Loading);
        assert!(rx.try_recv().is_err());

        publish_status(&audio.status, AudioStatus::Failed("lagi".to_string()));
        audio.retry();
        assert!(matches!(rx.try_recv(), Ok(WorkerCommand::Retry)));
    }

    #[test]
    fn audio_messages_map_to_sustain_and_all_notes_off_commands() {
        assert_eq!(
            audio_command(AudioMessage::Sustain(true)),
            AudioCommand::Sustain(true)
        );
        assert_eq!(
            audio_command(AudioMessage::Sustain(false)),
            AudioCommand::Sustain(false)
        );
        assert_eq!(
            audio_command(AudioMessage::AllNotesOff),
            AudioCommand::AllNotesOff
        );
    }
}
