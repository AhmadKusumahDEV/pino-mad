# P3-002 — Perangkat MIDI

**Status:** Done
**Fase:** P3
**Depends on:** P3-001, P3-004
**Handoff:** `handoffs/P3-002.md`
**Catatan pelaksanaan:** Daftar perangkat, pilihan, dan tombol refresh di panel pengaturan dipisah ke
`tasks/P3-005-midi-panel.md`.
**Estimasi:** 1–2 hari

## Tujuan

Menghubungkan keyboard MIDI ke engine yang sudah memiliki jalur sustain P3-004, aman saat perangkat
dicabut. Sustain engine, operasi all-notes-off, dan agregator sumber sudah selesai di P3-004; task
ini hanya menambahkan perangkat, parser, dan pemetaan event MIDI.

## Konteks wajib

- `docs/02-functional-requirements.md` FR-MIDI-001, FR-MIDI-002, FR-MIDI-005, FR-AUD-004.
- `docs/03-technical-architecture.md` bagian 5.4.
- `handoffs/P3-004.md` bagian cara memakai `SustainState`.
- `crates/pino-input/src/sustain.rs`, `midi.rs`, `state.rs`.
- `crates/pino-audio-io/src/command.rs`, `render.rs`.

## Scope file

- `crates/pino-input/src/midi_device.rs` (baru), `lib.rs`, `tests/midi_device.rs`.
- `crates/pino-ui/src/input.rs`, `app.rs` (meneruskan event MIDI ke state yang sama).
- `crates/pino-app/src/audio.rs` (pemetaan `AudioMessage::Sustain` sudah ada di P3-004).
- `tasks/P3-002-midi-sustain.md`, `tasks/README.md`, `tasks/FR_TRACEABILITY.md`, handoff, ADR baru.

Di luar scope: mengubah engine sustain/voice, half-pedal, MIDI clock, multi-device aktif, dan CI.
`crates/pino-audio/src/sustain.rs` tidak diperlukan lagi karena state sustain berada di
`pino-input::sustain`.

## Langkah

1. Enumerasi dan pilih satu perangkat aktif dengan midir.
2. Teruskan byte per callback ke `MidiParser` (P3-001); petakan NoteOn/NoteOff ke `KeyboardState`
   dengan `SourceId::Midi { device, channel }` dan `VelocityCurve::map_midi`.
3. Petakan CC64 ke `SustainState::press/release` dengan `SustainSource::midi(device, channel)`;
   kirim `AudioMessage::Sustain` hanya saat status gabungan berubah (Spasi dan MIDI memakai
   `SustainState` yang sama).
4. Petakan CC123 ke `release_all_from_source`; kirim `AudioCommand::Sustain(false)` dan
   `AllNotesOff` bila perlu.
5. Saat perangkat hilang: `release_all_from_device` untuk nada dan sustain, lalu reconnect sesuai
   FR-MIDI-005.
6. Simpan pilihan perangkat dan tambahkan test tanpa perangkat nyata.

## Acceptance criteria

- Perangkat MIDI umum terdeteksi dan satu perangkat aktif dapat dipilih.
- Cabut perangkat melepas semua nada dan sustain dari device itu tanpa stuck note; Spasi yang masih
  aktif tetap menahan sustain bila belum dilepas.
- Sustain Spasi dan pedal MIDI digabung OR lewat `SustainState`; melepas salah satu tidak mematikan
  sustain selama sumber lain aktif.
- Tidak ada alokasi di callback MIDI.
- Tidak ada perubahan pada engine sustain/voicing P3-004.

## Verifikasi

~~~powershell
cargo test -p pino-input
cargo test -p pino-ui
cargo test --workspace
cargo run -p pino-app
~~~

Verifikasi manual: mainkan, tahan sustain, cabut kabel.

## Batas

- Jangan menambahkan multi-device aktif.
- Jangan menambahkan MIDI clock.
- Jangan mengubah engine voice stealing atau sustain.
- Jangan menambah crate di luar daftar AGENTS.md §9 (midir sudah disetujui).

## Handoff

Sebutkan perangkat, perilaku hot-plug, dan bukti pemakaian `SustainState` bersama Spasi.
