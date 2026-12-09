# P5-001 — Aksesibilitas Dasar

**Status:** Todo
**Fase:** P5
**Depends on:** P2-005
**Handoff:** `handoffs/P5-001.md`
**Estimasi:** 2 hari

## Tujuan

Membuat aplikasi dapat digunakan tanpa mouse dan tetap terbaca pada konfigurasi yang berbeda.

## Konteks wajib

- `docs/02-functional-requirements.md` FR-KEY-005.
- `docs/01-product-requirements.md` bagian 7.2.

## Scope file

- `crates/pino-ui/src/accessibility.rs`
- `crates/pino-ui/src/focus.rs`
- `crates/pino-ui/tests/accessibility.rs`

## Langkah

1. Pastikan semua kontrol dapat dicapai dengan Tab.
2. Tambahkan focus ring yang jelas.
3. Aktifkan kontrol dengan Enter/Space.
4. Pastikan panah kiri/kanan memindahkan fokus tuts tanpa memicu nada.
5. Periksa kontras teks dan ukuran target.

## Acceptance criteria

- Seluruh alur utama dapat diselesaikan dengan keyboard saja.
- Focus ring terlihat pada tema terang dan gelap.
- Tidak ada focus trap.
- Tutss dapat dimainkan dengan Enter/Space saat fokus.

## Verifikasi

~~~powershell
cargo test -p pino-ui accessibility
cargo run -p pino-app
~~~

## Batas

- Jangan mengubah layout utama.
- Jangan menambahkan screen reader khusus.
- Jangan mengubah engine audio.

## Handoff

Sertakan hasil uji keyboard-only dan screenshot focus ring.

