//! Test host audio tanpa perangkat: konfigurasi murni, antrean, konversi, render potongan.

use std::path::Path;
use std::sync::atomic::AtomicU32;
use std::sync::Arc;

use pino_audio::{Engine, SampleBank};
use pino_audio_io::{
    buffer_candidates, command_queue_with, render_callback_f32, render_callback_i16, sample_to_i16,
    select_format, write_f32_chunk, write_i16_chunk, AudioCommand, AudioIoError, FormatInfo,
    SampleFormatKind, BUFFER_FRAMES_PRIMARY, MAX_CHUNK_FRAMES,
};

fn fmt(rate: u32, channels: u16, format: SampleFormatKind) -> FormatInfo {
    FormatInfo {
        sample_rate: rate,
        channels,
        sample_format: format,
    }
}

#[test]
fn config_prefers_48k_stereo_f32() {
    let default = fmt(44_100, 2, SampleFormatKind::I16);
    let supported = [
        fmt(44_100, 2, SampleFormatKind::I16),
        fmt(48_000, 2, SampleFormatKind::I16),
        fmt(48_000, 2, SampleFormatKind::F32),
    ];
    let selected = select_format(default, &supported).expect("format target");
    assert_eq!(selected.format.sample_rate, 48_000);
    assert_eq!(selected.format.channels, 2);
    assert_eq!(selected.format.sample_format, SampleFormatKind::F32);
    assert!(!selected.needs_resample);
    assert_eq!(selected.buffer_frames, BUFFER_FRAMES_PRIMARY);
    assert_eq!(buffer_candidates(), [256, 512]);
}

#[test]
fn config_falls_back_to_device_rate_and_supported_format() {
    let default = fmt(44_100, 2, SampleFormatKind::I16);
    let supported = [
        fmt(48_000, 2, SampleFormatKind::I16),
        fmt(44_100, 2, SampleFormatKind::I16),
    ];
    let selected = select_format(default, &supported).expect("fallback rate device");
    assert_eq!(selected.format.sample_rate, 44_100);
    assert_eq!(selected.format.sample_format, SampleFormatKind::I16);
    assert!(selected.needs_resample);

    let supported2 = [
        fmt(48_000, 2, SampleFormatKind::I16),
        fmt(44_100, 2, SampleFormatKind::I16),
        fmt(44_100, 2, SampleFormatKind::F32),
    ];
    let selected2 = select_format(default, &supported2).expect("f32 diutamakan");
    assert_eq!(selected2.format.sample_rate, 44_100);
    assert_eq!(selected2.format.sample_format, SampleFormatKind::F32);
    assert!(selected2.needs_resample);
}

#[test]
fn config_rejects_unsupported_format() {
    let default = fmt(48_000, 2, SampleFormatKind::Other);
    let err = select_format(default, &[fmt(48_000, 2, SampleFormatKind::Other)])
        .expect_err("format lain harus ditolak");
    match err {
        AudioIoError::UnsupportedFormat {
            rate,
            channels,
            format,
        } => {
            assert_eq!(
                (rate, channels, format),
                (48_000, 2, SampleFormatKind::Other)
            );
        }
        other => panic!("error salah: {other:?}"),
    }
    assert!(err.to_string().contains("tidak didukung"));

    let err = select_format(default, &[]).expect_err("daftar kosong harus ditolak");
    assert!(matches!(err, AudioIoError::UnsupportedFormat { .. }));
}

#[test]
fn conversion_i16_clamps_and_rounds() {
    assert_eq!(sample_to_i16(0.0), 0);
    assert_eq!(sample_to_i16(1.0), 32767);
    assert_eq!(sample_to_i16(-1.0), -32767);
    assert_eq!(sample_to_i16(2.0), 32767);
    assert_eq!(sample_to_i16(-2.0), -32767);
    assert_eq!(sample_to_i16(0.5), 16384);
    assert_eq!(sample_to_i16(f32::NAN), 0);
    assert_eq!(sample_to_i16(f32::INFINITY), 0);
}

#[test]
fn channel_mapping_maps_stereo_to_device_channels() {
    let stereo = [0.5f32, -0.5, 0.25, 0.75];

    let mut mono = [0.0f32; 2];
    write_f32_chunk(&stereo, &mut mono, 1);
    assert_eq!(mono, [0.0, 0.5]);

    let mut two = [0.0f32; 4];
    write_f32_chunk(&stereo, &mut two, 2);
    assert_eq!(two, [0.5, -0.5, 0.25, 0.75]);

    let mut four = [9.0f32; 8];
    write_f32_chunk(&stereo, &mut four, 4);
    assert_eq!(four, [0.5, -0.5, 0.0, 0.0, 0.25, 0.75, 0.0, 0.0]);

    let mut i16_two = [0i16; 4];
    write_i16_chunk(&stereo, &mut i16_two, 2);
    assert_eq!(i16_two, [16384, -16384, 8192, 24575]);

    let mut i16_mono = [0i16; 2];
    write_i16_chunk(&stereo, &mut i16_mono, 1);
    assert_eq!(i16_mono, [0, 16384]);
}

#[test]
fn queue_orders_commands_and_reserves_note_off_slots() {
    let dropped = Arc::new(AtomicU32::new(0));
    let (mut sender, mut receiver) = command_queue_with(8, 2, Arc::clone(&dropped));

    let mut accepted = 0usize;
    loop {
        let before = sender.dropped();
        sender.send(AudioCommand::SetReverbMix(accepted as f32));
        if sender.dropped() > before {
            break;
        }
        accepted += 1;
        assert!(accepted < 64, "antrean tidak pernah penuh");
    }
    assert!(accepted >= 1);
    assert!(accepted < 8, "reserve harus menyisakan slot");

    let before = sender.dropped();
    sender.send(AudioCommand::NoteOff { note: 60 });
    sender.send(AudioCommand::AllNotesOff);
    assert_eq!(
        sender.dropped(),
        before,
        "note-off harus memakai slot cadangan"
    );

    let mut got = Vec::new();
    let drained = receiver.drain(100, |cmd| got.push(cmd));
    assert_eq!(drained, accepted + 2);
    for (i, cmd) in got[..accepted].iter().enumerate() {
        assert_eq!(*cmd, AudioCommand::SetReverbMix(i as f32));
    }
    assert_eq!(got[accepted], AudioCommand::NoteOff { note: 60 });
    assert_eq!(got[accepted + 1], AudioCommand::AllNotesOff);

    let mut limited = Vec::new();
    sender.send(AudioCommand::SetReverbMix(1.0));
    sender.send(AudioCommand::SetReverbMix(2.0));
    let first = receiver.drain(1, |cmd| limited.push(cmd));
    assert_eq!(first, 1);
    assert_eq!(limited, [AudioCommand::SetReverbMix(1.0)]);
    let rest = receiver.drain(10, |cmd| limited.push(cmd));
    assert_eq!(rest, 1);
    assert_eq!(limited[1], AudioCommand::SetReverbMix(2.0));
}

#[test]
fn render_callback_processes_chunks_larger_than_scratch() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/manifest.json");
    let bank = SampleBank::load_manifest(&manifest, 48_000).expect("manifest assets");
    let mut engine = Engine::new(bank);
    let dropped = Arc::new(AtomicU32::new(0));
    let (mut sender, mut receiver) = command_queue_with(16, 4, dropped);
    sender.send(AudioCommand::NoteOn {
        note: 60,
        velocity: 100,
    });
    sender.send(AudioCommand::SetMasterGainDb(-6.0));

    let mut scratch = vec![0.0f32; MAX_CHUNK_FRAMES * 2];
    let channels = 2;
    let frames = MAX_CHUNK_FRAMES * 2 + 37;
    let mut out = vec![0.0f32; frames * channels];
    render_callback_f32(&mut engine, &mut receiver, &mut scratch, &mut out, channels);
    assert_eq!(engine.active_voices(), 1);
    assert!(out.iter().all(|x| x.is_finite()));
    assert!(out.iter().any(|&x| x != 0.0));

    let frames_i16 = 600;
    let mut out16 = vec![0i16; frames_i16 * 3];
    render_callback_i16(&mut engine, &mut receiver, &mut scratch, &mut out16, 3);
    assert!(out16.as_chunks::<3>().0.iter().all(|frame| frame[2] == 0));
    assert!(out16.as_chunks::<3>().0.iter().any(|frame| frame[0] != 0));
    assert!(out16.iter().all(|x| *x > i16::MIN && *x < i16::MAX));
}
