// Build release Windows tidak membuka jendela console tambahan.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod audio;
mod midi;
mod settings;
mod worker;

use std::process::ExitCode;

use eframe::egui;
use pino_ui::{strings, PinoApp, SettingsControl};

use crate::audio::AppAudio;
use crate::settings::AppSettings;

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
            let settings = AppSettings::open_default();
            let preferred_midi = settings.midi_device();
            let sound = settings.sound();
            let repaint_ctx = cc.egui_ctx.clone();
            let audio = Box::new(AppAudio::start(
                move || repaint_ctx.request_repaint(),
                preferred_midi,
                sound.master_db,
                sound.reverb,
            ));
            let settings = Box::new(settings);
            Ok(Box::new(PinoApp::new(cc, audio, settings)))
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {error}", strings::STARTUP_FAILED);
            ExitCode::FAILURE
        }
    }
}
