# P2-001 — State Keyboard dan Input Sources

**Status:** Todo
**Fase:** P2
**Depends on:** P1-001
**Handoff:** `handoffs/P2-001.md`
**Estimasi:** 1 hari

## Tujuan

Memastikan setiap nada memiliki state yang benar meskipun ditekan oleh beberapa sumber input sekaligus.

## Konteks wajib

- `docs/02-functional-requirements.md` bagian 4.2, FR-KEY-002..004.
- `docs/03-technical-architecture.md` bagian 13.

## Scope file

- `crates/pino-input/src/lib.rs`
- `crates/pino-input/src/state.rs`
- `crates/pino-input/tests/state.rs`

## Langkah

1. Buat `SourceId` untuk mouse, keyboard, dan MIDI.
2. Simpan himpunan sumber per nada.
3. Emit note-on hanya saat sumber pertama menekan.
4. Emit note-off hanya saat sumber terakhir melepas.
5. Abaikan note-on ganda dari sumber yang sama.
6. Sediakan all-notes-off.

## Acceptance criteria

- Mouse + MIDI pada nada sama tidak stuck.
- Auto-repeat tidak menghasilkan note-on berulang.
- Focus lost melepas semua note.
- Urutan event deterministic.

## Verifikasi

~~~powershell
cargo test -p pino-input state
~~~

## Batas

- Jangan mengimplementasikan widget.
- Jangan memanggil engine langsung.

## Handoff

Sebutkan model state dan edge case yang diuji.

