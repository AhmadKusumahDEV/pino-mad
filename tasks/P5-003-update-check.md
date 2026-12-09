# P5-003 — Update Check Opt-in

**Status:** Todo
**Fase:** P5
**Depends on:** P4-003
**Handoff:** `handoffs/P5-003.md`
**Estimasi:** 1–2 hari

## Tujuan

Memberi tahu pengguna tentang versi baru tanpa mengirim data bermain atau memaksa pembaruan.

## Konteks wajib

- `docs/01-product-requirements.md` bagian 7.2.
- `docs/02-functional-requirements.md` bagian 14.

## Scope file

- `crates/pino-app/src/update_check.rs`
- `crates/pino-ui/src/update_banner.rs`
- `docs/release/update-policy.md`

## Langkah

1. Tambahkan pengaturan opt-in, default mati.
2. Kirim hanya versi aplikasi dan OS.
3. Tampilkan tautan unduhan jika ada versi baru.
4. Jangan mengunduh atau memasang otomatis.
5. Tangani offline tanpa error mengganggu.

## Acceptance criteria

- Default tidak melakukan network call.
- Opt-out menghentikan pemeriksaan.
- Tidak ada data bermain yang dikirim.
- Banner dapat ditutup.

## Verifikasi

~~~powershell
cargo test -p pino-app update_check
~~~

## Batas

- Jangan menambahkan telemetry.
- Jangan menambahkan auto-update.
- Jangan menambahkan akun.

## Handoff

Sertakan payload yang dikirim dan kebijakan privasi.

