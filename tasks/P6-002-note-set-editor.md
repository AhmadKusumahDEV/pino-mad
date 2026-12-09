# P6-002 — Editor Note Set

**Status:** Todo
**Fase:** P6
**Depends on:** P6-001, P2-002
**Handoff:** `handoffs/P6-002.md`
**Estimasi:** 2–3 hari

## Tujuan

Memberi pengguna cara membuat dan mengedit note set dengan pratinjau yang jelas.

## Konteks wajib

- `docs/07-mvp2-custom-note-set.md` bagian 4, 5, 8.
- `docs/02-functional-requirements.md` FR-NOTE-003.

## Scope file

- `crates/pino-ui/src/note_set_editor.rs`
- `crates/pino-ui/src/note_set_list.rs`
- `crates/pino-ui/tests/note_set_editor.rs`

## Langkah

1. Tampilkan daftar note set.
2. Tambahkan form nama dan grid chromatic.
3. Tampilkan pratinjau keyboard.
4. Implementasikan simpan, duplikasi, dan hapus.
5. Tangani draft dirty.
6. Tampilkan pesan validasi.

## Acceptance criteria

- Pengguna dapat membuat set 8 nada dan memainkannya.
- Batal mengembalikan draft.
- Hapus preset aktif beralih ke Natural 14.
- Semua pesan error sesuai dokumen.

## Verifikasi

~~~powershell
cargo test -p pino-ui note_set
cargo run -p pino-app
~~~

## Batas

- Jangan menambahkan rekaman.
- Jangan menambahkan sequencer.
- Jangan mengubah layout keyboard MVP sebelum P6-003.

## Handoff

Sertakan screenshot editor dan daftar validasi.

