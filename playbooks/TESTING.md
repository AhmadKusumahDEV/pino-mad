# Playbook Testing — Pino

Panduan ini menjelaskan cara menguji tanpa menunggu semua fitur selesai. Gunakan test offline untuk logika audio, dan verifikasi manual hanya untuk hal yang benar-benar membutuhkan speaker atau perangkat.

## 1. Prinsip

- Test harus dapat berjalan di CI tanpa perangkat audio.
- Test audio tidak boleh membutuhkan speaker.
- Kegagalan test tidak boleh diabaikan dengan #[ignore] tanpa tiket.
- Test perilaku, bukan implementasi.
- Verifikasi manual dicatat dengan perangkat dan tanggal.

## 2. Test piramida

| Lapis | Contoh | Frekuensi |
|---|---|---|
| Unit | NoteId, parser MIDI, validasi note set | Setiap commit |
| Integration | Engine offline, storage, import | Setiap PR |
| Manual | Speaker, MIDI, device hot-plug | Setiap fase |

## 3. Test note dan pitch

~~~rust
#[test]
fn middle_c_is_60() {
    assert_eq!(note_name(NoteId::new(60).unwrap()), "C4");
}

#[test]
fn natural_14_has_fourteen_notes() {
    assert_eq!(natural_14().notes.len(), 14);
}
~~~

Yang harus diuji:

- Semua 128 MIDI menghasilkan nama yang benar.
- Natural 14 tepat 14 nada.
- Nada hitam dikenali.
- Note set menolak duplikat.

## 4. Test engine offline

Render ke buffer tanpa perangkat:

~~~rust
let mut engine = Engine::new(test_bank());
let mut out = vec![0.0; 48000 * 2];
engine.handle(AudioCommand::NoteOn { note: 60, velocity: 100, source: SourceId::test() });
engine.process(&mut out, 2);
assert!(out.iter().any(|s| s.abs() > 0.0));
~~~

Yang harus diuji:

- Note-on menghasilkan output.
- Note-off menurunkan output menuju nol.
- Tidak ada NaN/Inf.
- 32 voice tidak overload.
- Gain -60 dB mute.

## 5. Test klik dan diskontinuitas

Deteksi lompatan sampel:

~~~rust
fn max_delta(samples: &[f32]) -> f32 {
    samples.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max)
}
~~~

Gunakan threshold yang dikalibrasi dengan sample test. Jangan memakai threshold absolut yang tidak realistis untuk piano.

## 6. Test storage

- Save lalu load menghasilkan data yang sama.
- File rusak menghasilkan default dan backup.
- Penulisan tidak meninggalkan file sementara yang rusak.
- Migrasi schema berurutan.

## 7. Test MIDI

Gunakan byte array, bukan perangkat:

~~~rust
let events = parse_midi(&[0x90, 60, 100]);
assert_eq!(events[0], InputEvent::NoteOn { note: 60, velocity: 100, .. });
~~~

Kasus wajib:

- Note on.
- Note off.
- Velocity 0.
- CC64 on/off.
- CC123.
- Pesan tak dikenal.

## 8. Test UI

- Layout 1024 px.
- Layout 1440 px.
- Keyboard 14 nada tanpa scroll.
- Label tidak terpotong.
- Focus ring terlihat.
- Onboarding tidak menutup keyboard.

Gunakan snapshot atau screenshot manual. Jangan menguji detail piksel yang tidak penting.

## 9. Manual test wajib

| Skenario | Fase | Bukti |
|---|---|---|
| Main 10 menit tanpa stuck note | P2 | Catatan |
| Cabut MIDI saat sustain | P3 | Catatan |
| Ganti device saat note | P3 | Catatan |
| 30 menit soak | P4 | Log |
| Instalasi mesin bersih | P4 | Screenshot |
| Impor note set rusak | P6 | Pesan error |

## 10. Perintah

~~~powershell
cargo test --workspace
cargo test -p pino-audio
cargo test -p pino-input
cargo test -p pino-storage
cargo clippy --workspace --all-targets -- -D warnings
~~~

## 11. Pelaporan

Setiap hasil manual harus menyebut:

- Tanggal.
- OS dan versi.
- Perangkat audio/MIDI.
- Buffer.
- Skenario.
- Hasil.
- Masalah yang ditemukan.

