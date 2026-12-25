//! Test parser MIDI (P3-001).

use std::sync::Arc;

use pino_core::NoteId;
use pino_input::{MidiDiagnostics, MidiEvent, MidiParser};

fn note(value: u8) -> NoteId {
    NoteId::new(value).expect("nomor MIDI valid")
}

fn parse(bytes: &[u8]) -> (Vec<MidiEvent>, u64, u64) {
    let diagnostics = MidiDiagnostics::new();
    let events = MidiParser::new(bytes, &diagnostics).collect();
    (events, diagnostics.ignored(), diagnostics.corrupt())
}

fn assert_parsed(bytes: &[u8], expected: &[MidiEvent], ignored: u64, corrupt: u64) {
    let (events, got_ignored, got_corrupt) = parse(bytes);
    assert_eq!(events.as_slice(), expected, "event untuk {bytes:02X?}");
    assert_eq!(got_ignored, ignored, "ignored untuk {bytes:02X?}");
    assert_eq!(got_corrupt, corrupt, "corrupt untuk {bytes:02X?}");
}

fn check_invariants(bytes: &[u8]) {
    let diagnostics = MidiDiagnostics::new();
    let events = MidiParser::new(bytes, &diagnostics).count();
    let ignored = diagnostics.ignored();
    let corrupt = diagnostics.corrupt();
    assert!(
        events <= bytes.len() / 2,
        "event {events} untuk {} byte",
        bytes.len()
    );
    assert!(
        ignored + corrupt <= bytes.len() as u64,
        "counter {ignored} + {corrupt} untuk {} byte: {bytes:02X?}",
        bytes.len()
    );
}

struct Lcg(u64);

impl Lcg {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u32(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (self.0 >> 32) as u32
    }

    fn next_u8(&mut self) -> u8 {
        self.next_u32() as u8
    }

    fn below(&mut self, upper: u32) -> u32 {
        self.next_u32() % upper
    }
}

#[test]
fn midi_note_on_and_off_accept_all_channels() {
    for channel in 0..16u8 {
        let on = [0x90 | channel, 60, 100];
        let off = [0x80 | channel, 60, 0];
        assert_parsed(
            &on,
            &[MidiEvent::NoteOn {
                channel,
                note: note(60),
                velocity: 100,
            }],
            0,
            0,
        );
        assert_parsed(
            &off,
            &[MidiEvent::NoteOff {
                channel,
                note: note(60),
            }],
            0,
            0,
        );

        let mut buffer = Vec::new();
        buffer.extend_from_slice(&on);
        buffer.extend_from_slice(&off);
        assert_parsed(
            &buffer,
            &[
                MidiEvent::NoteOn {
                    channel,
                    note: note(60),
                    velocity: 100,
                },
                MidiEvent::NoteOff {
                    channel,
                    note: note(60),
                },
            ],
            0,
            0,
        );
    }
}

#[test]
fn midi_note_boundaries_and_velocity_zero_and_max() {
    assert_parsed(
        &[0x90, 0, 1],
        &[MidiEvent::NoteOn {
            channel: 0,
            note: note(0),
            velocity: 1,
        }],
        0,
        0,
    );
    assert_parsed(
        &[0x9F, 127, 127],
        &[MidiEvent::NoteOn {
            channel: 15,
            note: note(127),
            velocity: 127,
        }],
        0,
        0,
    );
    assert_parsed(
        &[0x90, 60, 0],
        &[MidiEvent::NoteOff {
            channel: 0,
            note: note(60),
        }],
        0,
        0,
    );
    assert_parsed(
        &[0x93, 72, 0],
        &[MidiEvent::NoteOff {
            channel: 3,
            note: note(72),
        }],
        0,
        0,
    );
}

#[test]
fn midi_sustain_threshold_is_64_on_all_channels() {
    for channel in 0..16u8 {
        for value in 0..=127u8 {
            assert_parsed(
                &[0xB0 | channel, 64, value],
                &[MidiEvent::Sustain {
                    channel,
                    active: value >= 64,
                }],
                0,
                0,
            );
        }
    }
}

#[test]
fn midi_cc123_is_all_notes_off_and_other_cc_is_ignored() {
    for channel in 0..16u8 {
        for value in [0u8, 1, 64, 127] {
            assert_parsed(
                &[0xB0 | channel, 123, value],
                &[MidiEvent::AllNotesOff { channel }],
                0,
                0,
            );
        }
    }
    for controller in [0u8, 1, 7, 63, 65, 120, 122, 124, 127] {
        assert_parsed(&[0xB0, controller, 100], &[], 1, 0);
    }
}

#[test]
fn midi_unsupported_channel_messages_are_skipped_on_all_channels() {
    for channel in 0..16u8 {
        let mut buffer = vec![
            0xC0 | channel,
            5,
            0xD0 | channel,
            64,
            0xE0 | channel,
            0x00,
            0x40,
            0xA0 | channel,
            60,
            0x40,
        ];
        buffer.extend_from_slice(&[0x80 | channel, 60, 0]);
        assert_parsed(
            &buffer,
            &[MidiEvent::NoteOff {
                channel,
                note: note(60),
            }],
            4,
            0,
        );
    }
}

#[test]
fn midi_system_common_realtime_and_sysex_are_skipped_before_note_off() {
    let expected = [MidiEvent::NoteOff {
        channel: 0,
        note: note(60),
    }];
    let cases: &[&[u8]] = &[
        &[0xF1, 0x00],
        &[0xF2, 0x00, 0x40],
        &[0xF3, 0x05],
        &[0xF4],
        &[0xF5],
        &[0xF6],
        &[0xF7],
        &[0xF0, 0x01, 0x02, 0x03, 0xF7],
    ];
    for message in cases {
        let mut buffer = message.to_vec();
        buffer.extend_from_slice(&[0x80, 60, 0]);
        assert_parsed(&buffer, &expected, 1, 0);
    }
    for realtime in 0xF8..=0xFFu8 {
        assert_parsed(&[realtime, 0x80, 60, 0], &expected, 1, 0);
    }
}

#[test]
fn midi_realtime_inside_messages_does_not_break_parsing() {
    assert_parsed(
        &[0x90, 60, 0xF8, 100, 0x80, 60, 0],
        &[
            MidiEvent::NoteOn {
                channel: 0,
                note: note(60),
                velocity: 100,
            },
            MidiEvent::NoteOff {
                channel: 0,
                note: note(60),
            },
        ],
        1,
        0,
    );
    assert_parsed(
        &[0x90, 0xF8, 60, 0xFA, 100],
        &[MidiEvent::NoteOn {
            channel: 0,
            note: note(60),
            velocity: 100,
        }],
        2,
        0,
    );
    assert_parsed(
        &[0x90, 60, 100, 0xF8, 64, 100, 0xFE],
        &[
            MidiEvent::NoteOn {
                channel: 0,
                note: note(60),
                velocity: 100,
            },
            MidiEvent::NoteOn {
                channel: 0,
                note: note(64),
                velocity: 100,
            },
        ],
        2,
        0,
    );
    assert_parsed(
        &[0xB0, 0xF8, 64, 0xFC, 127],
        &[MidiEvent::Sustain {
            channel: 0,
            active: true,
        }],
        2,
        0,
    );
    assert_parsed(
        &[0xF2, 0x00, 0xF8, 0x40, 0x80, 60, 0],
        &[MidiEvent::NoteOff {
            channel: 0,
            note: note(60),
        }],
        2,
        0,
    );
    assert_parsed(
        &[0xF0, 1, 0xF8, 2, 0xF7, 0x80, 60, 0],
        &[MidiEvent::NoteOff {
            channel: 0,
            note: note(60),
        }],
        2,
        0,
    );
}

#[test]
fn midi_sysex_complete_truncated_aborted_and_very_long() {
    let note_off = [MidiEvent::NoteOff {
        channel: 0,
        note: note(60),
    }];
    assert_parsed(&[0xF0, 1, 2, 3, 0xF7, 0x80, 60, 0], &note_off, 1, 0);
    assert_parsed(&[0xF0, 0xF7, 0x80, 60, 0], &note_off, 1, 0);
    assert_parsed(&[0xF0, 1, 2], &[], 0, 1);
    assert_parsed(&[0xF0], &[], 0, 1);
    assert_parsed(&[0xF0, 1, 2, 0x80, 60, 0], &note_off, 0, 1);
    assert_parsed(
        &[0xF0, 1, 2, 0x90, 60, 100],
        &[MidiEvent::NoteOn {
            channel: 0,
            note: note(60),
            velocity: 100,
        }],
        0,
        1,
    );
    assert_parsed(&[0xF0, 1, 0xF0, 2, 0xF7, 0x80, 60, 0], &note_off, 1, 1);

    let mut long_complete = Vec::with_capacity(100_006);
    long_complete.push(0xF0);
    long_complete.extend((0..100_000).map(|index| (index % 128) as u8));
    long_complete.push(0xF7);
    long_complete.extend_from_slice(&[0x80, 60, 0]);
    assert_parsed(&long_complete, &note_off, 1, 0);

    let mut long_truncated = Vec::with_capacity(100_001);
    long_truncated.push(0xF0);
    long_truncated.extend((0..100_000).map(|index| (index % 128) as u8));
    assert_parsed(&long_truncated, &[], 0, 1);
}

#[test]
fn midi_running_status_works_within_one_buffer() {
    assert_parsed(
        &[0x90, 60, 100, 64, 120, 67, 0],
        &[
            MidiEvent::NoteOn {
                channel: 0,
                note: note(60),
                velocity: 100,
            },
            MidiEvent::NoteOn {
                channel: 0,
                note: note(64),
                velocity: 120,
            },
            MidiEvent::NoteOff {
                channel: 0,
                note: note(67),
            },
        ],
        0,
        0,
    );
    assert_parsed(
        &[0xB0, 64, 127, 64, 0],
        &[
            MidiEvent::Sustain {
                channel: 0,
                active: true,
            },
            MidiEvent::Sustain {
                channel: 0,
                active: false,
            },
        ],
        0,
        0,
    );
    assert_parsed(
        &[0xC0, 5, 6, 0x80, 60, 0],
        &[MidiEvent::NoteOff {
            channel: 0,
            note: note(60),
        }],
        2,
        0,
    );
}

#[test]
fn midi_running_status_is_cancelled_and_not_shared_across_buffers() {
    assert_parsed(
        &[0x90, 60, 100, 0xF6, 64, 100],
        &[MidiEvent::NoteOn {
            channel: 0,
            note: note(60),
            velocity: 100,
        }],
        1,
        2,
    );
    assert_parsed(
        &[0x90, 60, 100, 0xF0, 1, 0xF7, 64, 100],
        &[MidiEvent::NoteOn {
            channel: 0,
            note: note(60),
            velocity: 100,
        }],
        1,
        2,
    );

    let diagnostics = MidiDiagnostics::new();
    let first: Vec<MidiEvent> = MidiParser::new(&[0x90, 60, 100], &diagnostics).collect();
    assert_eq!(
        first,
        vec![MidiEvent::NoteOn {
            channel: 0,
            note: note(60),
            velocity: 100,
        }]
    );
    let second: Vec<MidiEvent> = MidiParser::new(&[64, 100], &diagnostics).collect();
    assert!(second.is_empty());
    assert_eq!(diagnostics.ignored(), 0);
    assert_eq!(diagnostics.corrupt(), 2);
}

#[test]
fn midi_corrupt_inputs_are_handled_and_resynchronized() {
    assert_parsed(&[], &[], 0, 0);
    for bytes in [
        &[0x90u8][..],
        &[0x90, 60][..],
        &[0x80][..],
        &[0x80, 60][..],
        &[0xC0][..],
        &[0xD0][..],
        &[0xB0, 64][..],
        &[0xA0, 60][..],
        &[0xE0, 0x7F][..],
        &[0xF1][..],
        &[0xF2, 0x00][..],
        &[0xF3][..],
    ] {
        assert_parsed(bytes, &[], 0, 1);
    }

    assert_parsed(&[0x3C], &[], 0, 1);
    assert_parsed(&[0x3C, 0x40, 0x00], &[], 0, 3);
    assert_parsed(&[0xF0, 0xF7, 0x3C], &[], 1, 1);

    assert_parsed(
        &[0x90, 0x3C, 0x90, 0x40, 0x7F],
        &[MidiEvent::NoteOn {
            channel: 0,
            note: note(64),
            velocity: 127,
        }],
        0,
        1,
    );
    assert_parsed(
        &[0x90, 0x90, 0x3C, 0x64],
        &[MidiEvent::NoteOn {
            channel: 0,
            note: note(60),
            velocity: 100,
        }],
        0,
        1,
    );
    assert_parsed(
        &[0xB0, 64, 0x90, 60, 100],
        &[MidiEvent::NoteOn {
            channel: 0,
            note: note(60),
            velocity: 100,
        }],
        0,
        1,
    );
    assert_parsed(
        &[0xF2, 0x00, 0x90, 60, 100],
        &[MidiEvent::NoteOn {
            channel: 0,
            note: note(60),
            velocity: 100,
        }],
        0,
        1,
    );
    assert_parsed(
        &[0x90, 60, 0xF8, 0x90, 64, 100],
        &[MidiEvent::NoteOn {
            channel: 0,
            note: note(64),
            velocity: 100,
        }],
        1,
        1,
    );
    assert_parsed(
        &[0xF2, 0x80, 60, 0],
        &[MidiEvent::NoteOff {
            channel: 0,
            note: note(60),
        }],
        0,
        1,
    );
}

#[test]
fn midi_diagnostics_are_separate_accumulating_and_lock_free() {
    let diagnostics = MidiDiagnostics::new();
    let ignored_only: Vec<MidiEvent> =
        MidiParser::new(&[0xC0, 5, 0xF6, 0xF8], &diagnostics).collect();
    assert!(ignored_only.is_empty());
    assert_eq!(diagnostics.ignored(), 3);
    assert_eq!(diagnostics.corrupt(), 0);

    let corrupt_only: Vec<MidiEvent> = MidiParser::new(&[0x90], &diagnostics).collect();
    assert!(corrupt_only.is_empty());
    assert_eq!(diagnostics.ignored(), 3);
    assert_eq!(diagnostics.corrupt(), 1);

    let shared = Arc::new(MidiDiagnostics::new());
    let handle = std::thread::spawn({
        let diagnostics = Arc::clone(&shared);
        move || {
            let buffer = [0xC0u8, 0x05, 0x90, 60, 100, 0x3C];
            let events: Vec<MidiEvent> = MidiParser::new(&buffer, &diagnostics).collect();
            assert_eq!(events.len(), 1);
            (diagnostics.ignored(), diagnostics.corrupt())
        }
    });
    let (ignored, corrupt) = handle.join().expect("thread parser selesai");
    assert_eq!((ignored, corrupt), (1, 1));
    assert_eq!((shared.ignored(), shared.corrupt()), (1, 1));
}

#[test]
fn midi_all_one_and_two_byte_inputs_never_panic() {
    for first in 0..=255u8 {
        check_invariants(&[first]);
    }
    for first in 0..=255u8 {
        for second in 0..=255u8 {
            check_invariants(&[first, second]);
        }
    }
}

#[test]
fn midi_three_byte_inputs_are_densely_sampled_without_panic() {
    const THIRD_SAMPLES: [u8; 32] = [
        0x00, 0x01, 0x3F, 0x40, 0x63, 0x64, 0x7E, 0x7F, 0x80, 0x8F, 0x90, 0x9F, 0xA0, 0xAF, 0xB0,
        0xBF, 0xC0, 0xCF, 0xD0, 0xDF, 0xE0, 0xEF, 0xF0, 0xF1, 0xF2, 0xF3, 0xF6, 0xF7, 0xF8, 0xFA,
        0xFD, 0xFF,
    ];
    for first in 0..=255u8 {
        for second in 0..=255u8 {
            for &third in &THIRD_SAMPLES {
                check_invariants(&[first, second, third]);
            }
        }
    }
}

#[test]
fn midi_random_buffers_never_panic_and_always_finish() {
    let mut rng = Lcg::new(0x1234_5678_9ABC_DEF0);
    for round in 0..8192u32 {
        let len = rng.below(96) as usize;
        let mut buffer = vec![0u8; len];
        let mode = round % 3;
        for byte in &mut buffer {
            *byte = match mode {
                0 => rng.next_u8(),
                1 => rng.next_u8() & 0x7F,
                _ => {
                    if rng.below(3) == 0 {
                        rng.next_u8()
                    } else {
                        rng.next_u8() & 0x7F
                    }
                }
            };
        }
        check_invariants(&buffer);
    }
}
