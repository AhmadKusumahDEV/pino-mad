# P2-005 — Onboarding dan Status Audio

**Status:** Todo
**Fase:** P2
**Depends on:** P2-002, P1-006
**Handoff:** `handoffs/P2-005.md`
**Estimasi:** 1 hari

## Tujuan

Membuat pengguna baru bisa menghasilkan bunyi tanpa membuka menu, dan memahami status audio.

## Konteks wajib

- `docs/02-functional-requirements.md` FR-ONB-001, FR-DIA-001, bagian 3.
- `docs/01-product-requirements.md` bagian 9.1.

## Scope file

- `crates/pino-ui/src/onboarding.rs`
- `crates/pino-ui/src/status.rs`
- `crates/pino-ui/src/app.rs`

## Langkah

1. Tampilkan kartu onboarding satu kali.
2. Tandai selesai saat tombol ditekan atau nada pertama dimainkan.
3. Tampilkan status audio: siap, memuat, terbatas, error.
4. Sediakan tombol coba lagi dan buka pengaturan saat error.
5. Pastikan onboarding tidak menutup keyboard.

## Acceptance criteria

- Pengguna baru bisa memainkan nada tanpa membuka panel.
- Onboarding tidak muncul lagi setelah selesai.
- Status audio tidak berkedip saat transisi normal.
- Error menyebut tindakan.

## Verifikasi

~~~powershell
cargo test -p pino-ui
cargo run -p pino-app
~~~

## Batas

- Jangan menambahkan tur tutorial panjang.
- Jangan mengubah audio engine.

## Handoff

Sertakan screenshot onboarding dan status error.

