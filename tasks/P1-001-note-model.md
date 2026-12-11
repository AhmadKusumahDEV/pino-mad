# P1-001 — Model Note dan Natural 14

**Status:** Done
**Fase:** P1
**Depends on:** P0-001
**Handoff:** `handoffs/P1-001.md`
**Estimasi:** 0,5 hari

## Tujuan

Menyediakan model pitch tunggal yang dipakai UI, input, dan audio.

## Konteks wajib

- `docs/03-technical-architecture.md` bagian 7.
- `docs/02-functional-requirements.md` FR-NOTE-001, FR-NOTE-002.

## Scope file

- `crates/pino-core/src/note.rs`
- `crates/pino-core/src/lib.rs`
- `crates/pino-core/tests/note.rs`

## Langkah

1. Buat `NoteId(u8)` dengan validasi 0–127.
2. Turunkan `note_name`, `octave`, dan `is_black`.
3. Buat `natural_14()` dengan daftar eksplisit.
4. Buat test untuk C4, B5, C#, dan semua natural.
5. Pastikan urutan selalu menaik.

## Acceptance criteria

- C4 = MIDI 60 dan B5 = MIDI 83.
- Natural 14 tepat 14 nada.
- Nama nada benar untuk seluruh 128 MIDI.
- Tidak ada string nama nada yang disimpan sebagai sumber kebenaran.

## Verifikasi

~~~powershell
cargo test -p pino-core
~~~

## Batas

- Jangan menambahkan note set editor di task ini.
- Jangan mengubah API publik setelah task lain mulai memakainya tanpa versioning internal.

## Handoff

Sebutkan bentuk API final dan test yang ditambahkan.

