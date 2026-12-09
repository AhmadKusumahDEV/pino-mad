# P2-002 — Widget Keyboard 14 Nada

**Status:** Todo
**Fase:** P2
**Depends on:** P2-001
**Handoff:** `handoffs/P2-002.md`
**Estimasi:** 1–2 hari

## Tujuan

Menampilkan keyboard Natural 14 yang jelas, responsif, dan dapat dimainkan.

## Konteks wajib

- `docs/02-functional-requirements.md` FR-KEY-001, bagian 3.1.
- `docs/03-technical-architecture.md` bagian 12.2.
- `docs/08-initial-code-blueprint.md` bagian 7.

## Scope file

- `crates/pino-ui/src/keyboard.rs`
- `crates/pino-ui/src/lib.rs`
- `crates/pino-ui/tests/layout.rs`

## Langkah

1. Render 14 tuts dengan lebar sama.
2. Tambahkan label nada dan label tombol opsional.
3. Tambahkan state idle, hover, pressed, focus.
4. Pastikan layout responsif pada 1024–1920 px.
5. Kembalikan event input, jangan memanggil engine.

## Acceptance criteria

- Semua 14 tuts terlihat pada 1024×640.
- Tidak ada area klik bertumpuk.
- Label tetap terbaca pada lebar minimum.
- Keyboard memakai NoteId, bukan string.

## Verifikasi

~~~powershell
cargo test -p pino-ui layout
cargo run -p pino-app
~~~

Verifikasi manual: resize window dan cek setiap tuts.

## Batas

- Jangan menambahkan tuts hitam.
- Jangan menambahkan animasi kompleks.
- Jangan mengubah engine audio.

## Handoff

Sertakan screenshot 1024 px dan 1440 px.

