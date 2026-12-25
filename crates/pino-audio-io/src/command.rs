//! Perintah audio kecil (`Copy`) dan antrean rtrb SPSC kapasitas tetap.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use rtrb::{Consumer, Producer, RingBuffer};

/// Kapasitas antrean perintah default.
pub const COMMAND_QUEUE_CAPACITY: usize = 256;
/// Slot yang dipesan untuk perintah kritis (note-off, sustain mati, all-notes-off) agar
/// tidak dibuang oleh perintah biasa.
pub const CRITICAL_RESERVE: usize = 32;

/// Perintah kecil dari UI/main thread ke audio callback.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AudioCommand {
    NoteOn {
        note: u8,
        velocity: u8,
    },
    NoteOff {
        note: u8,
    },
    /// Menyalakan atau mematikan pedal sustain. Mati bersifat kritis.
    Sustain(bool),
    SetMasterGainDb(f32),
    SetReverbMix(f32),
    AllNotesOff,
}

impl AudioCommand {
    /// `true` untuk perintah yang diprioritaskan saat antrean penuh.
    pub fn is_critical(self) -> bool {
        matches!(
            self,
            Self::NoteOff { .. } | Self::Sustain(false) | Self::AllNotesOff
        )
    }
}

/// Sisi produser antrean perintah (dipakai UI/main thread).
pub struct CommandSender {
    producer: Producer<AudioCommand>,
    reserve: usize,
    dropped: Arc<AtomicU32>,
}

/// Sisi konsumer antrean perintah (dipakai callback audio).
pub struct CommandReceiver {
    consumer: Consumer<AudioCommand>,
}

impl CommandSender {
    /// Mengirim perintah. Jika antrean penuh, perintah biasa dibuang lebih dulu (menyisakan
    /// `reserve` slot untuk NoteOff/Sustain(false)/AllNotesOff); perintah kritis hanya dibuang
    /// bila antrean benar-benar penuh. Setiap pembuangan dicatat ke counter atomik.
    pub fn send(&mut self, command: AudioCommand) {
        let reserve = if command.is_critical() {
            0
        } else {
            self.reserve
        };
        if self.producer.slots() <= reserve {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            return;
        }
        if self.producer.push(command).is_err() {
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Jumlah perintah yang dibuang karena antrean penuh.
    pub fn dropped(&self) -> u32 {
        self.dropped.load(Ordering::Relaxed)
    }
}

impl CommandReceiver {
    /// Menguras antrean paling banyak `max` perintah, memanggil `apply` untuk tiap perintah.
    pub fn drain<F: FnMut(AudioCommand)>(&mut self, max: usize, mut apply: F) -> usize {
        let mut count = 0;
        while count < max {
            match self.consumer.pop() {
                Ok(command) => {
                    apply(command);
                    count += 1;
                }
                Err(_) => break,
            }
        }
        count
    }
}

/// Membuat pasangan sender/receiver dengan kapasitas default dan counter drop baru.
pub fn command_queue() -> (CommandSender, CommandReceiver) {
    command_queue_with(
        COMMAND_QUEUE_CAPACITY,
        CRITICAL_RESERVE,
        Arc::new(AtomicU32::new(0)),
    )
}

/// Membuat pasangan sender/receiver dengan kapasitas, reserve, dan counter yang ditentukan.
pub fn command_queue_with(
    capacity: usize,
    reserve: usize,
    dropped: Arc<AtomicU32>,
) -> (CommandSender, CommandReceiver) {
    let (producer, consumer) = RingBuffer::<AudioCommand>::new(capacity.max(1));
    (
        CommandSender {
            producer,
            reserve,
            dropped,
        },
        CommandReceiver { consumer },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sustain_off_is_critical_but_sustain_on_is_not() {
        assert!(AudioCommand::Sustain(false).is_critical());
        assert!(!AudioCommand::Sustain(true).is_critical());
        assert!(AudioCommand::NoteOff { note: 60 }.is_critical());
        assert!(AudioCommand::AllNotesOff.is_critical());
        assert!(!AudioCommand::NoteOn {
            note: 60,
            velocity: 100
        }
        .is_critical());
        assert!(!AudioCommand::SetMasterGainDb(-6.0).is_critical());
        assert!(!AudioCommand::SetReverbMix(0.2).is_critical());
    }

    #[test]
    fn sustain_off_uses_reserve_slot_and_order_is_preserved() {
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
        assert!((1..8).contains(&accepted));

        let before = sender.dropped();
        sender.send(AudioCommand::Sustain(true));
        assert_eq!(
            sender.dropped(),
            before + 1,
            "sustain nyala tidak memakai reserve"
        );
        sender.send(AudioCommand::Sustain(false));
        sender.send(AudioCommand::NoteOff { note: 60 });
        assert_eq!(
            sender.dropped(),
            before + 1,
            "sustain mati harus memakai reserve"
        );

        let mut got = Vec::new();
        let drained = receiver.drain(100, |command| got.push(command));
        assert_eq!(drained, accepted + 2);
        assert_eq!(got[accepted], AudioCommand::Sustain(false));
        assert_eq!(got[accepted + 1], AudioCommand::NoteOff { note: 60 });

        let sequence = [
            AudioCommand::NoteOn {
                note: 60,
                velocity: 100,
            },
            AudioCommand::Sustain(true),
            AudioCommand::NoteOff { note: 60 },
            AudioCommand::Sustain(false),
        ];
        for command in sequence {
            sender.send(command);
        }
        let mut ordered = Vec::new();
        receiver.drain(100, |command| ordered.push(command));
        assert_eq!(ordered, sequence);
    }
}
