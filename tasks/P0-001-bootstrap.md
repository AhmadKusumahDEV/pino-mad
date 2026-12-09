# P0-001 — Bootstrap Workspace Rust

**Status:** Todo
**Fase:** P0
**Depends on:** -
**Handoff:** `handoffs/P0-001.md`
**Estimasi:** 0,5–1 hari

## Tujuan

Menyiapkan workspace Rust yang dapat dibangun, diuji, dan di-lint sebelum fitur apa pun ditambahkan.

## Konteks wajib

Baca hanya:

- `AGENTS.md` bagian 1, 4, 5, 7, 9, 10.
- `docs/08-initial-code-blueprint.md` bagian 1–3.
- `docs/03-technical-architecture.md` bagian 15.

## Scope file

Boleh membuat/mengubah:

- `Cargo.toml`
- `rust-toolchain.toml`
- `crates/pino-core/Cargo.toml`
- `crates/pino-core/src/lib.rs`
- `crates/pino-app/Cargo.toml`
- `crates/pino-app/src/main.rs`
- `.gitignore`
- `.github/workflows/ci.yml`

Jangan menyentuh engine audio, UI, atau storage.

## Langkah

1. Buat workspace dengan crate `pino-core` dan binary `pino-app`.
2. Tambahkan `NoteId` minimal dan test nama nada.
3. Buat window kosong dengan eframe atau hanya binary yang mencetak versi.
4. `.gitignore` sudah ada (setup repo); tambahkan entri hanya bila perlu.
5. CI sudah ada di `.github/workflows/ci.yml` (ADR-011) dan aktif otomatis saat `Cargo.toml` muncul. Jangan menulis ulang; cukup pastikan job `check` dan `desktop` hijau setelah push.
6. Pastikan build release Windows tidak membuka console tambahan.

## Acceptance criteria

- `cargo build` berhasil.
- `cargo test` berhasil.
- `cargo fmt --check` berhasil.
- `cargo clippy -- -D warnings` berhasil.
- Binary `pino-app` dapat dijalankan.
- CI (ADR-011) hijau untuk job `check` dan `desktop`.

## Verifikasi

~~~powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p pino-app
~~~

## Batas

- Maksimal 400 baris perubahan.
- Jangan menambahkan cpal, egui, atau midir jika belum diperlukan; jika window kosong memakai eframe, itu boleh.
- Jangan membuat semua crate kosong sekaligus; hanya crate yang dipakai.

## Handoff

Isi `templates/HANDOFF.md` dengan versi Rust, perintah yang lulus, dan keputusan struktur.

