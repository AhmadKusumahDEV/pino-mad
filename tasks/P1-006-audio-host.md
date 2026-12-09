# P1-006 — Audio Host cpal

**Status:** Todo
**Fase:** P1
**Depends on:** P0-002, P1-004
**Handoff:** `handoffs/P1-006.md`
**Estimasi:** 2 hari

## Tujuan

Menghubungkan engine audio ke perangkat output dengan lifecycle yang aman.

## Konteks wajib

- `docs/03-technical-architecture.md` bagian 5, 6, 10.
- `docs/02-functional-requirements.md` FR-AUD-001, FR-AUD-008, FR-AUD-009.

## Scope file

- `crates/pino-audio-io/src/lib.rs`
- `crates/pino-audio-io/src/cpal_host.rs`
- `crates/pino-audio-io/tests/config.rs`

## Langkah

1. Buat trait `AudioBackend`.
2. Implementasi cpal untuk device output.
3. Dukung format f32 dan konversi i16.
4. Hubungkan command queue ke engine.
5. Tangani start/stop dan device hilang.
6. Kembalikan snapshot status.

## Acceptance criteria

- Stream dapat dimulai dan dihentikan.
- Format yang tidak didukung menghasilkan error jelas.
- Device hilang tidak crash.
- Tidak ada alokasi di callback.
- UI thread tidak memblokir audio.

## Verifikasi

~~~powershell
cargo test -p pino-audio-io
cargo run -p pino-app
~~~

Verifikasi manual: mainkan note, cabut device, ganti device.

## Batas

- Jangan mengimplementasikan MIDI.
- Jangan mengubah engine internal.
- Jangan memakai `unwrap()` pada pembukaan device.

## Handoff

Sebutkan device yang diuji dan perilaku saat dicabut.

