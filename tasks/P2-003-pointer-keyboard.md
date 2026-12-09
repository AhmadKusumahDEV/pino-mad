# P2-003 — Pointer dan Keyboard Komputer

**Status:** Todo
**Fase:** P2
**Depends on:** P2-002
**Handoff:** `handoffs/P2-003.md`
**Estimasi:** 1–2 hari

## Tujuan

Menghubungkan mouse, touch, dan keyboard komputer ke state note tanpa retrigger atau stuck note.

## Konteks wajib

- `docs/02-functional-requirements.md` FR-KEY-002, FR-KEY-003, FR-KEY-004.
- `docs/03-technical-architecture.md` bagian 13.1, 13.2.

## Scope file

- `crates/pino-ui/src/input.rs`
- `crates/pino-ui/src/keyboard.rs`
- `crates/pino-input/src/keymap.rs`
- `crates/pino-ui/tests/input.rs`

## Langkah

1. Pointer capture sampai up/cancel.
2. Multi-touch per pointer id.
3. Map scan code Z–M dan Q–U.
4. Abaikan auto-repeat.
5. Focus lost memicu all-notes-off.
6. Jangan memicu note saat fokus di slider.

## Acceptance criteria

- Tahan klik 5 detik = satu note-on.
- Lepas di luar tuts tetap note-off.
- Alt-Tab melepas semua note.
- Layout non-QWERTY tetap memakai posisi fisik.

## Verifikasi

~~~powershell
cargo test -p pino-input
cargo test -p pino-ui input
cargo run -p pino-app
~~~

## Batas

- Jangan mengubah MIDI.
- Jangan mengubah audio engine.
- Jangan menambahkan key binding custom.

## Handoff

Sebutkan kombinasi input yang diuji manual.

