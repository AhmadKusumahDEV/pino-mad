# P4-003 — Packaging Windows

**Status:** Todo
**Fase:** P4
**Depends on:** P2-005, P4-002
**Handoff:** `handoffs/P4-003.md`
**Estimasi:** 2 hari

## Tujuan

Menghasilkan installer Windows yang dapat dijalankan di mesin tanpa Rust.

## Konteks wajib

- `docs/03-technical-architecture.md` bagian 19.
- `docs/01-product-requirements.md` bagian 14.

## Scope file

- `installer/`
- `crates/pino-app/build.rs`
- `docs/release/README.md`

## Langkah

1. Siapkan icon dan metadata versi.
2. Bundle asset sample.
3. Buat installer Inno Setup di `installer/pino.iss`. CI (ADR-011) memanggil `iscc /DAppVersion=<versi> /O<root>/dist installer/pino.iss` dan mengunggah `dist/*.exe`; skrip harus memakai `AppVersion` dan path relatif dari root repo.
4. Uji instalasi di mesin bersih.
5. Uji uninstall.
6. Catat code signing bila tersedia.

## Acceptance criteria

- Installer berjalan tanpa Rust.
- Aplikasi dapat dimainkan offline.
- Asset ditemukan setelah instalasi.
- Uninstall tidak menghapus data pengguna tanpa konfirmasi.
- Ukuran installer tercatat.

## Verifikasi

~~~powershell
cargo build --release -p pino-app
~~~

Verifikasi manual: instal, mainkan, tutup, uninstall.

## Batas

- Jangan menambahkan auto-update.
- Jangan menambahkan installer macOS/Linux.
- Jangan menambahkan layanan background.

## Handoff

Sertakan ukuran, OS uji, dan hasil clean install.

