# P4-002 — Error Handling dan Recovery

**Status:** Todo
**Fase:** P4
**Depends on:** P2-004, P3-003
**Handoff:** `handoffs/P4-002.md`
**Estimasi:** 2 hari

## Tujuan

Memastikan kegagalan audio, storage, dan MIDI tidak mematikan aplikasi.

## Konteks wajib

- `docs/02-functional-requirements.md` FR-DIA-004, bagian 12.
- `docs/03-technical-architecture.md` bagian 17.

## Scope file

- `crates/pino-app/src/error.rs`
- `crates/pino-ui/src/error_banner.rs`
- `crates/pino-storage/src/recovery.rs`

## Langkah

1. Definisikan error domain dengan thiserror.
2. Tangani sample hilang.
3. Tangani konfigurasi rusak.
4. Tangani device hilang.
5. Tangani disk penuh saat save.
6. Tampilkan pesan yang menyebut tindakan.

## Acceptance criteria

- Semua kegagalan di atas tidak menutup aplikasi.
- Tidak ada dialog spam.
- File rusak dipindahkan, bukan dihapus.
- Pengguna dapat membuka pengaturan dari banner error.

## Verifikasi

~~~powershell
cargo test -p pino-app
cargo test -p pino-storage
~~~

## Batas

- Jangan menambahkan crash reporter.
- Jangan menambahkan telemetry.
- Jangan menelan error tanpa log.

## Handoff

Sertakan daftar skenario dan hasil manual.

