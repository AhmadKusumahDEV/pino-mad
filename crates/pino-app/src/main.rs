// Build release Windows tidak membuka jendela console tambahan.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod audio;

use std::process::ExitCode;

use eframe::egui;
use pino_ui::{strings, PinoApp};

use crate::audio::AppAudio;

fn main() -> ExitCode {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(strings::APP_NAME)
            .with_inner_size(egui::vec2(1280.0, 720.0))
            .with_min_inner_size(egui::vec2(1024.0, 640.0)),
        centered: true,
        ..Default::default()
    };
    match eframe::run_native(
        strings::APP_NAME,
        options,
        Box::new(|cc| {
            let audio = Box::new(AppAudio::start());
            Ok(Box::new(PinoApp::new(cc, audio)))
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {error}", strings::STARTUP_FAILED);
            ExitCode::FAILURE
        }
    }
}
