// Build release Windows tidak membuka jendela console tambahan.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use pino_audio_io::{AudioBackend, AudioCommand, CpalHost};
use pino_core::natural_14;

fn main() -> ExitCode {
    println!("Pino v{} — demo audio tanpa UI", env!("CARGO_PKG_VERSION"));
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("Galat audio: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/manifest.json");
    play_demo(&manifest)
}

fn play_demo(manifest: &Path) -> Result<(), String> {
    let mut host = CpalHost::new();
    host.start(manifest).map_err(|error| error.to_string())?;
    let running = host.snapshot();
    println!(
        "Device: {}",
        host.device_name().unwrap_or("(nama tidak diketahui)")
    );
    println!(
        "Audio: {:?}, {} Hz, format {:?}, buffer {} frame",
        running.state, running.sample_rate, running.sample_format, running.buffer_frames
    );

    // Tangga nada natural 14: C4–B5.
    for note in natural_14() {
        host.send_command(AudioCommand::NoteOn {
            note: note.value(),
            velocity: 90,
        });
        thread::sleep(Duration::from_millis(320));
        host.send_command(AudioCommand::NoteOff { note: note.value() });
        thread::sleep(Duration::from_millis(40));
    }

    // Akor C mayor: C4–E4–G4.
    let chord = [60u8, 64, 67];
    for note in chord {
        host.send_command(AudioCommand::NoteOn { note, velocity: 90 });
    }
    thread::sleep(Duration::from_millis(1400));
    for note in chord {
        host.send_command(AudioCommand::NoteOff { note });
    }
    thread::sleep(Duration::from_millis(900));

    let snapshot = host.snapshot();
    println!(
        "Snapshot: state={:?}, active_voices={}, voice_drops={}, dropped_events={}, \
         xruns={}, error_callbacks={}",
        snapshot.state,
        snapshot.active_voices,
        snapshot.voice_drops,
        snapshot.dropped_events,
        snapshot.xruns,
        snapshot.error_callbacks
    );
    host.stop();
    let stopped = host.snapshot();
    println!("Dihentikan: state={:?}", stopped.state);
    Ok(())
}
