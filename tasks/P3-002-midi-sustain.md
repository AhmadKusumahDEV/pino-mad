# P3-002 — MIDI Device dan Sustain

**Status:** Todo
**Fase:** P3
**Depends on:** P3-001, P1-004
**Handoff:** `handoffs/P3-002.md`
**Estimasi:** 2 hari

## Tujuan

Menghubungkan keyboard MIDI ke engine dengan sustain yang benar dan aman saat perangkat dicabut.

## Konteks wajib

- `docs/02-functional-requirements.md` FR-MIDI-001, FR-MIDI-002, FR-MIDI-005, FR-AUD-004.
- `docs/03-technical-architecture.md` bagian 5.4.

## Scope file

- `crates/pino-input/src/midi_device.rs`
- `crates/pino-audio/src/sustain.rs`
- `crates/pino-input/tests/midi_device.rs`

## Langkah

1. Enumerasi perangkat dengan midir.
2. Pilih satu perangkat aktif.
3. Teruskan event ke antrean.
4. Gabungkan sustain Space dan MIDI dengan OR.
5. Lepas semua note saat perangkat hilang.
6. Simpan pilihan perangkat.

## Acceptance criteria

- Perangkat MIDI umum terdeteksi.
- Cabut perangkat tidak meninggalkan stuck note.
- Sustain dilepas saat perangkat hilang.
- Tidak ada alokasi di callback MIDI.

## Verifikasi

~~~powershell
cargo test -p pino-input
cargo run -p pino-app
~~~

Verifikasi manual: mainkan, tahan sustain, cabut kabel.

## Batas

- Jangan menambahkan multi-device aktif.
- Jangan menambahkan MIDI clock.
- Jangan mengubah engine voice stealing.

## Handoff

Sebutkan perangkat dan perilaku hot-plug.

