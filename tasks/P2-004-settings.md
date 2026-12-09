# P2-004 — Settings Persistence

**Status:** Todo
**Fase:** P2
**Depends on:** P0-001
**Handoff:** `handoffs/P2-004.md`
**Estimasi:** 1 hari

## Tujuan

Menyimpan preferensi pengguna secara aman dan tahan terhadap file rusak.

## Konteks wajib

- `docs/02-functional-requirements.md` FR-SET-001..003.
- `docs/03-technical-architecture.md` bagian 14.

## Scope file

- `crates/pino-storage/src/lib.rs`
- `crates/pino-storage/src/settings.rs`
- `crates/pino-storage/tests/settings.rs`
- `crates/pino-core/src/settings.rs`

## Langkah

1. Definisikan schema settings versi 1.
2. Tentukan path data per OS di satu modul.
3. Tulis atomik melalui file sementara + rename.
4. Tangani file rusak dengan backup.
5. Debounce autosave 500 ms.
6. Jangan menulis data biner ke JSON.

## Acceptance criteria

- Settings bertahan setelah restart.
- File rusak tidak menghapus data lama.
- Path benar di Windows.
- Default dipakai jika file hilang.

## Verifikasi

~~~powershell
cargo test -p pino-storage
~~~

## Batas

- Jangan mengimplementasikan note set.
- Jangan menambahkan database.
- Jangan menulis di UI thread setiap frame.

## Handoff

Sertakan contoh settings.json final.

