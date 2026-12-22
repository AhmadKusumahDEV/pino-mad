//! Implementasi `AudioBackend` di atas cpal (Windows desktop).

use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    BufferSize, Device, ErrorKind, OutputCallbackInfo, SampleFormat, Stream, StreamConfig,
    SupportedStreamConfig,
};
use pino_audio::{Engine, SampleBank};

use crate::command::{
    command_queue_with, AudioCommand, CommandReceiver, CommandSender, COMMAND_QUEUE_CAPACITY,
    CRITICAL_RESERVE,
};
use crate::config::{
    buffer_candidates, select_format, FormatInfo, SampleFormatKind, TARGET_SAMPLE_RATE,
};
use crate::render::{render_callback_f32, render_callback_i16, MAX_CHUNK_FRAMES};
use crate::snapshot::{EngineState, HostSnapshot, SharedState};
use crate::{AudioBackend, AudioIoError};

/// Host audio berbasis cpal. Menyimpan stream + antrean perintah yang aktif.
pub struct CpalHost {
    stream: Option<Stream>,
    sender: Option<CommandSender>,
    shared: Arc<SharedState>,
    device_name: Option<String>,
}

impl CpalHost {
    /// Membuat host dalam keadaan berhenti.
    pub fn new() -> Self {
        Self {
            stream: None,
            sender: None,
            shared: Arc::new(SharedState::new()),
            device_name: None,
        }
    }

    /// Nama device output yang terakhir dipilih, bila ada.
    pub fn device_name(&self) -> Option<&str> {
        self.device_name.as_deref()
    }
}

impl Default for CpalHost {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioBackend for CpalHost {
    fn start(&mut self, manifest: &Path) -> Result<(), AudioIoError> {
        self.start_impl(manifest)
    }

    fn stop(&mut self) {
        self.stop_impl();
    }

    fn send_command(&mut self, command: AudioCommand) {
        if let Some(sender) = self.sender.as_mut() {
            sender.send(command);
        }
    }

    fn snapshot(&self) -> HostSnapshot {
        self.shared.snapshot()
    }
}

impl CpalHost {
    fn stop_impl(&mut self) {
        self.stream = None;
        self.sender = None;
        self.shared.failed.store(false, Ordering::Release);
        self.shared
            .state
            .store(EngineState::Stopped.to_u8(), Ordering::Release);
        self.shared.active_voices.store(0, Ordering::Relaxed);
    }

    fn start_impl(&mut self, manifest: &Path) -> Result<(), AudioIoError> {
        if self.stream.is_some() {
            return Err(AudioIoError::AlreadyRunning);
        }
        let shared = Arc::new(SharedState::new());
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or(AudioIoError::NoOutputDevice)?;
        let default_cfg =
            device
                .default_output_config()
                .map_err(|e| AudioIoError::DeviceConfig {
                    detail: e.to_string(),
                })?;
        let default_info = format_from_config(&default_cfg);
        let candidates = collect_candidates(&device, default_info)?;
        let infos: Vec<FormatInfo> = candidates.iter().map(|(_, info)| *info).collect();
        let selected = select_format(default_info, &infos)?;
        let supported = match candidates.iter().find(|(_, info)| *info == selected.format) {
            Some((config, _)) => config,
            None => {
                return Err(AudioIoError::UnsupportedFormat {
                    rate: default_info.sample_rate,
                    channels: default_info.channels,
                    format: default_info.sample_format,
                });
            }
        };

        shared
            .sample_rate
            .store(selected.format.sample_rate, Ordering::Relaxed);
        shared
            .buffer_frames
            .store(selected.buffer_frames, Ordering::Relaxed);
        shared
            .sample_format
            .store(selected.format.sample_format.to_u8(), Ordering::Relaxed);

        let mut last_error: Option<String> = None;
        for frames in buffer_candidates() {
            let loaded =
                SampleBank::load_manifest(manifest, selected.format.sample_rate).map_err(|e| {
                    AudioIoError::SampleLoad {
                        detail: e.to_string(),
                    }
                })?;
            let engine = Engine::new(loaded);
            let (sender, receiver) = command_queue_with(
                COMMAND_QUEUE_CAPACITY,
                CRITICAL_RESERVE,
                shared.dropped_events.clone(),
            );
            let mut config: StreamConfig = supported.config();
            config.buffer_size = BufferSize::Fixed(frames);
            match build_stream(
                &device,
                &config,
                selected.format.sample_format,
                engine,
                receiver,
                Arc::clone(&shared),
            ) {
                Ok(stream) => {
                    if let Err(error) = stream.play() {
                        self.shared = shared;
                        return Err(AudioIoError::PlayStream {
                            detail: error.to_string(),
                        });
                    }
                    shared.buffer_frames.store(frames, Ordering::Relaxed);
                    shared
                        .state
                        .store(EngineState::Running.to_u8(), Ordering::Release);
                    self.device_name = Some(device.to_string());
                    self.stream = Some(stream);
                    self.sender = Some(sender);
                    self.shared = shared;
                    return Ok(());
                }
                Err(error) => {
                    last_error = Some(error.to_string());
                }
            }
        }
        self.shared = shared;
        Err(AudioIoError::BuildStream {
            detail: last_error.unwrap_or_else(|| "stream output tidak tersedia".to_string()),
        })
    }
}

fn kind_from_cpal(format: SampleFormat) -> SampleFormatKind {
    match format {
        SampleFormat::F32 => SampleFormatKind::F32,
        SampleFormat::I16 => SampleFormatKind::I16,
        _ => SampleFormatKind::Other,
    }
}

fn format_from_config(config: &SupportedStreamConfig) -> FormatInfo {
    let plain = config.config();
    FormatInfo {
        sample_rate: plain.sample_rate,
        channels: plain.channels,
        sample_format: kind_from_cpal(config.sample_format()),
    }
}

fn collect_candidates(
    device: &Device,
    default: FormatInfo,
) -> Result<Vec<(SupportedStreamConfig, FormatInfo)>, AudioIoError> {
    let ranges = device
        .supported_output_configs()
        .map_err(|e| AudioIoError::DeviceConfig {
            detail: e.to_string(),
        })?;
    let mut out: Vec<(SupportedStreamConfig, FormatInfo)> = Vec::new();
    for range in ranges {
        let min_rate = range.min_sample_rate();
        let max_rate = range.max_sample_rate();
        let rates = [TARGET_SAMPLE_RATE, default.sample_rate, max_rate];
        for rate in rates {
            if rate < min_rate || rate > max_rate {
                continue;
            }
            let Some(config) = range.try_with_sample_rate(rate) else {
                continue;
            };
            let info = format_from_config(&config);
            if !out.iter().any(|(_, existing)| *existing == info) {
                out.push((config, info));
            }
        }
    }
    Ok(out)
}

fn handle_stream_error(error: cpal::Error, shared: &SharedState) {
    if error.kind() == ErrorKind::Xrun {
        shared.xruns.fetch_add(1, Ordering::Relaxed);
        return;
    }
    shared.error_callbacks.fetch_add(1, Ordering::Relaxed);
    shared.failed.store(true, Ordering::Release);
    shared
        .state
        .store(EngineState::Error.to_u8(), Ordering::Release);
}

fn build_stream(
    device: &Device,
    config: &StreamConfig,
    kind: SampleFormatKind,
    engine: Engine,
    receiver: CommandReceiver,
    shared: Arc<SharedState>,
) -> Result<Stream, AudioIoError> {
    let channels = usize::from(config.channels).max(1);
    match kind {
        SampleFormatKind::F32 => {
            let mut engine = engine;
            let mut receiver = receiver;
            let mut scratch = vec![0.0f32; MAX_CHUNK_FRAMES * 2];
            let fail = Arc::clone(&shared);
            let errs = Arc::clone(&shared);
            device
                .build_output_stream::<f32, _, _>(
                    *config,
                    move |data: &mut [f32], _info: &OutputCallbackInfo| {
                        if fail.failed.load(Ordering::Acquire) {
                            data.fill(0.0);
                            return;
                        }
                        render_callback_f32(
                            &mut engine,
                            &mut receiver,
                            &mut scratch,
                            data,
                            channels,
                        );
                        fail.update_engine(&engine);
                    },
                    move |err| handle_stream_error(err, &errs),
                    None,
                )
                .map_err(|e| AudioIoError::BuildStream {
                    detail: e.to_string(),
                })
        }
        SampleFormatKind::I16 => {
            let mut engine = engine;
            let mut receiver = receiver;
            let mut scratch = vec![0.0f32; MAX_CHUNK_FRAMES * 2];
            let fail = Arc::clone(&shared);
            let errs = Arc::clone(&shared);
            device
                .build_output_stream::<i16, _, _>(
                    *config,
                    move |data: &mut [i16], _info: &OutputCallbackInfo| {
                        if fail.failed.load(Ordering::Acquire) {
                            data.fill(0);
                            return;
                        }
                        render_callback_i16(
                            &mut engine,
                            &mut receiver,
                            &mut scratch,
                            data,
                            channels,
                        );
                        fail.update_engine(&engine);
                    },
                    move |err| handle_stream_error(err, &errs),
                    None,
                )
                .map_err(|e| AudioIoError::BuildStream {
                    detail: e.to_string(),
                })
        }
        SampleFormatKind::Other => Err(AudioIoError::BuildStream {
            detail: "format sample tidak didukung".to_string(),
        }),
    }
}
