# P6-004 — Impor dan Ekspor Note Set

**Status:** Todo
**Fase:** P6
**Depends on:** P6-001
**Handoff:** `handoffs/P6-004.md`
**Estimasi:** 1 hari

## Tujuan

Memungkinkan pengguna memindahkan note set tanpa membuka celah keamanan.

## Konteks wajib

- `docs/07-mvp2-custom-note-set.md` bagian 9.
- `docs/02-functional-requirements.md` bagian 14.

## Scope file

- `crates/pino-storage/src/import_export.rs`
- `crates/pino-storage/tests/import_export.rs`
- `crates/pino-ui/src/note_set_io.rs`

## Langkah

1. Definisikan format ekspor versi 1.
2. Batasi ukuran file 256 KB.
3. Validasi skema dan nilai.
4. Buat ID baru saat impor.
5. Tangani nama bentrok.
6. Jangan menimpa tanpa konfirmasi.

## Acceptance criteria

- Ekspor dapat diimpor kembali.
- File 300 KB ditolak.
- JSON rusak ditolak tanpa crash.
- Data pengguna lama tidak hilang.

## Verifikasi

~~~powershell
cargo test -p pino-storage import_export
~~~

## Batas

- Jangan menambahkan cloud.
- Jangan mengeksekusi path dari file.
- Jangan menambahkan format biner.

## Handoff

Sertakan contoh file ekspor dan pesan error.

