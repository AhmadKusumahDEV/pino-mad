//! Jembatan audio untuk `pino-app`: worker thread memuat sample, membuka
//! stream, dan meneruskan pesan kecil ke antrean rtrb tanpa memblokir UI.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use pino_audio_io::{AudioBackend, AudioCommand, CpalHost, EngineState};
use pino_ui::{strings, AudioControl, AudioMessage, AudioStatus};

use crate::assets;

const SNAPSHOT_POLL_INTERVAL: Duration = Duration::from_millis(50);
const STOP_WAIT: Duration = Duration::from_millis(150);

enum WorkerCommand {
    Audio(AudioMessage),
    Stop,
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
        let (command_tx, command_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let status = Arc::new(Mutex::new(AudioStatus::Loading));
        let worker_status = Arc::clone(&status);

        match thread::Builder::new()
            .name("pino-audio".to_string())
            .spawn(move || run_worker(command_rx, worker_status, done_tx))
        {
            Ok(handle) => Self {
                commands: Some(command_tx),
                status,
                worker: Some(handle),
                done: Some(done_rx),
            },
            Err(_) => {
                publish_status(
                    &status,
                    AudioStatus::Failed(strings::AUDIO_WORKER_FAILED.to_string()),
                );
                Self {
                    commands: None,
                    status,
                    worker: None,
                    done: None,
                }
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
    if let Err(message) = start_host(&mut host) {
        publish_status(&status, AudioStatus::Failed(message));
        let _ = done.send(());
        return;
    }
    publish_status(&status, AudioStatus::Ready);

    loop {
        match commands.recv_timeout(SNAPSHOT_POLL_INTERVAL) {
            Ok(WorkerCommand::Audio(message)) => forward_message(&mut host, message),
            Ok(WorkerCommand::Stop) => break,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        refresh_runtime_status(&host, &status);
    }

    host.stop();
    let _ = done.send(());
}

fn start_host(host: &mut CpalHost) -> Result<(), String> {
    let manifest = assets::runtime_manifest()?;
    host.start(&manifest).map_err(|error| error.to_string())
}

fn forward_message(host: &mut CpalHost, message: AudioMessage) {
    let command = match message {
        AudioMessage::NoteOn { note, velocity } => AudioCommand::NoteOn {
            note: note.value(),
            velocity,
        },
        AudioMessage::NoteOff { note } => AudioCommand::NoteOff { note: note.value() },
        AudioMessage::AllNotesOff => AudioCommand::AllNotesOff,
    };
    host.send_command(command);
}

fn refresh_runtime_status(host: &CpalHost, status: &Arc<Mutex<AudioStatus>>) {
    let snapshot = host.snapshot();
    if snapshot.state == EngineState::Error || snapshot.error_callbacks > 0 {
        publish_status(
            status,
            AudioStatus::Failed(strings::AUDIO_RUNTIME_ERROR.to_string()),
        );
    }
}

fn publish_status(status: &Arc<Mutex<AudioStatus>>, new_status: AudioStatus) {
    if let Ok(mut current) = status.lock() {
        if *current != new_status {
            *current = new_status;
        }
    }
}
