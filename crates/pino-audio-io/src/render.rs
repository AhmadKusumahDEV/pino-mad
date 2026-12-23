//! Render callback realtime-safe dan konversi format/kanal tanpa alokasi.

use pino_audio::Engine;
use pino_core::NoteId;

use crate::command::{AudioCommand, CommandReceiver};

/// Batas perintah yang diproses per potongan callback.
pub const MAX_EVENTS_PER_CALLBACK: usize = 256;
/// Ukuran maksimum satu potongan stereo (frame) yang diproses per iterasi callback.
pub const MAX_CHUNK_FRAMES: usize = 512;

/// Menjalankan satu perintah ke API publik `Engine`. Tanpa alokasi.
pub fn apply_command(engine: &mut Engine, command: AudioCommand) {
    match command {
        AudioCommand::NoteOn { note, velocity } => {
            if let Some(note) = NoteId::new(note) {
                engine.note_on(note, velocity);
            }
        }
        AudioCommand::NoteOff { note } => {
            if let Some(note) = NoteId::new(note) {
                engine.note_off(note);
            }
        }
        AudioCommand::SetMasterGainDb(db) => engine.set_master_gain_db(db),
        AudioCommand::SetReverbMix(mix) => engine.set_reverb_mix(mix),
        AudioCommand::AllNotesOff => {
            for value in 0..=127u8 {
                if let Some(note) = NoteId::new(value) {
                    engine.note_off(note);
                }
            }
        }
    }
}

/// Konversi f32 ke i16: clamp [-1, 1], skala 32767, bulatkan; non-finite menjadi 0.
pub fn sample_to_i16(sample: f32) -> i16 {
    if !sample.is_finite() {
        return 0;
    }
    (sample.clamp(-1.0, 1.0) * 32767.0).round() as i16
}

/// Memetakan potongan stereo interleaved ke output f32 dengan `channels` kanal:
/// 1 kanal = rata-rata L/R; 2 kanal = L/R; >2 = L/R di kanal 0/1 dan sisanya 0.
pub fn write_f32_chunk(stereo: &[f32], out: &mut [f32], channels: usize) {
    if channels == 0 {
        return;
    }
    let frames = stereo.len() / 2;
    let max_frames = out.len() / channels;
    let count = frames.min(max_frames);
    for f in 0..count {
        let left = stereo[2 * f];
        let right = stereo[2 * f + 1];
        let base = f * channels;
        match channels {
            1 => out[base] = 0.5 * (left + right),
            2 => {
                out[base] = left;
                out[base + 1] = right;
            }
            _ => {
                out[base] = left;
                out[base + 1] = right;
                for channel in 2..channels {
                    out[base + channel] = 0.0;
                }
            }
        }
    }
}

/// Seperti `write_f32_chunk`, tetapi mengonversi tiap sample ke i16.
pub fn write_i16_chunk(stereo: &[f32], out: &mut [i16], channels: usize) {
    if channels == 0 {
        return;
    }
    let frames = stereo.len() / 2;
    let max_frames = out.len() / channels;
    let count = frames.min(max_frames);
    for f in 0..count {
        let left = stereo[2 * f];
        let right = stereo[2 * f + 1];
        let base = f * channels;
        match channels {
            1 => out[base] = sample_to_i16(0.5 * (left + right)),
            2 => {
                out[base] = sample_to_i16(left);
                out[base + 1] = sample_to_i16(right);
            }
            _ => {
                out[base] = sample_to_i16(left);
                out[base + 1] = sample_to_i16(right);
                for channel in 2..channels {
                    out[base + channel] = 0;
                }
            }
        }
    }
}

/// Render satu callback stereo interleaved f32; memproses per potongan `scratch`.
/// Tidak mengalokasikan memori; `scratch` minimal `MAX_CHUNK_FRAMES * 2` sample.
pub fn render_callback_f32(
    engine: &mut Engine,
    receiver: &mut CommandReceiver,
    scratch: &mut [f32],
    data: &mut [f32],
    channels: usize,
) {
    let max_chunk = MAX_CHUNK_FRAMES.min(scratch.len() / 2);
    if channels == 0 || max_chunk == 0 {
        data.fill(0.0);
        return;
    }
    let frames_total = data.len() / channels;
    let mut offset = 0;
    while offset < frames_total {
        let chunk = (frames_total - offset).min(max_chunk);
        let stereo = &mut scratch[..chunk * 2];
        receiver.drain(MAX_EVENTS_PER_CALLBACK, |command| {
            apply_command(engine, command);
        });
        engine.process(stereo);
        let out = &mut data[offset * channels..(offset + chunk) * channels];
        write_f32_chunk(stereo, out, channels);
        offset += chunk;
    }
    let used = frames_total * channels;
    if used < data.len() {
        data[used..].fill(0.0);
    }
}

/// Render satu callback stereo interleaved i16; memproses per potongan `scratch`.
/// Tidak mengalokasikan memori; `scratch` minimal `MAX_CHUNK_FRAMES * 2` sample.
pub fn render_callback_i16(
    engine: &mut Engine,
    receiver: &mut CommandReceiver,
    scratch: &mut [f32],
    data: &mut [i16],
    channels: usize,
) {
    let max_chunk = MAX_CHUNK_FRAMES.min(scratch.len() / 2);
    if channels == 0 || max_chunk == 0 {
        data.fill(0);
        return;
    }
    let frames_total = data.len() / channels;
    let mut offset = 0;
    while offset < frames_total {
        let chunk = (frames_total - offset).min(max_chunk);
        let stereo = &mut scratch[..chunk * 2];
        receiver.drain(MAX_EVENTS_PER_CALLBACK, |command| {
            apply_command(engine, command);
        });
        engine.process(stereo);
        let out = &mut data[offset * channels..(offset + chunk) * channels];
        write_i16_chunk(stereo, out, channels);
        offset += chunk;
    }
    let used = frames_total * channels;
    if used < data.len() {
        data[used..].fill(0);
    }
}
