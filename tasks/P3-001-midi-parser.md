# P3-001 — Parser MIDI

**Status:** Todo
**Fase:** P3
**Depends on:** P2-001
**Handoff:** `handoffs/P3-001.md`
**Estimasi:** 1 hari

## Tujuan

Mengubah pesan MIDI mentah menjadi event internal yang aman dan dapat diuji tanpa perangkat.

## Konteks wajib

- `docs/02-functional-requirements.md` FR-MIDI-003, FR-MIDI-004.
- `docs/03-technical-architecture.md` bagian 13.3.

## Scope file

- `crates/pino-input/src/midi.rs`
- `crates/pino-input/tests/midi.rs`

## Langkah

1. Parse note on/off semua channel.
2. Velocity 0 sebagai note off.
3. Parse CC64 dan CC123.
4. Hitung pesan tak dikenal.
5. Jangan mengalokasikan Vec per pesan.
6. Kembalikan array event fixed-size atau iterator.

## Acceptance criteria

- Semua channel 1–16 diterima.
- Velocity 0 tidak memicu note-on.
- CC64 ≥64 aktif.
- Pesan SysEx tidak crash.

## Verifikasi

~~~powershell
cargo test -p pino-input midi
~~~

## Batas

- Jangan membuka perangkat MIDI.
- Jangan menambahkan MIDI clock.
- Jangan memakai panic pada input pengguna.

## Handoff

Sebutkan pesan yang diabaikan dan counter yang tersedia.

