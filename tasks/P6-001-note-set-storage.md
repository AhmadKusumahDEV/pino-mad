# P6-001 — Model dan Storage Note Set

**Status:** Todo
**Fase:** P6
**Depends on:** P1-001, P2-004
**Handoff:** `handoffs/P6-001.md`
**Estimasi:** 2 hari

## Tujuan

Menyediakan data note set yang tervalidasi dan dapat disimpan tanpa mengubah engine audio.

## Konteks wajib

- `docs/07-mvp2-custom-note-set.md` bagian 3, 8, 10, 11.
- `docs/03-technical-architecture.md` bagian 14.2.

## Scope file

- `crates/pino-core/src/note_set.rs`
- `crates/pino-storage/src/note_sets.rs`
- `crates/pino-core/tests/note_set.rs`

## Langkah

1. Definisikan NoteSet dengan BTreeSet.
2. Batasi 1–24 nada dalam MIDI 60–83.
3. Validasi nama 1–40 karakter.
4. Buat built-in Natural 14.
5. Simpan ke notesets.json secara atomik.
6. Tambahkan migrasi skema.

## Acceptance criteria

- Duplikat dan nada di luar rentang ditolak.
- 20 preset dapat disimpan dan dimuat.
- File rusak tidak menghapus preset lain.
- Natural 14 tidak bisa dihapus.

## Verifikasi

~~~powershell
cargo test -p pino-core note_set
cargo test -p pino-storage note_sets
~~~

## Batas

- Jangan membuat editor UI.
- Jangan mengubah engine.
- Jangan memperluas rentang nada.

## Handoff

Sertakan contoh notesets.json dan pesan error.

