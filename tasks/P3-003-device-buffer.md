# P3-003 — Device Picker dan Buffer

**Status:** Todo
**Fase:** P3
**Depends on:** P1-006, P2-004
**Handoff:** `handoffs/P3-003.md`
**Estimasi:** 1–2 hari

## Tujuan

Memberi pengguna kontrol atas output audio dan buffer tanpa merusak sesi.

## Konteks wajib

- `docs/02-functional-requirements.md` FR-AUD-008, bagian 3.2.
- `docs/06-audio-deep-dive.md` bagian 7.

## Scope file

- `crates/pino-ui/src/settings_audio.rs`
- `crates/pino-audio-io/src/config.rs`
- `crates/pino-audio-io/src/device.rs`

## Langkah

1. Tampilkan daftar output device.
2. Tampilkan sample rate dan buffer.
3. Ganti device dengan fade out.
4. Kembalikan ke device sebelumnya jika gagal.
5. Fallback ke 512 frame setelah xrun.
6. Simpan pilihan.

## Acceptance criteria

- Ganti device saat idle berhasil.
- Ganti device saat note berbunyi tidak crash.
- Error kembali ke device sebelumnya.
- Pengaturan bertahan setelah restart.

## Verifikasi

~~~powershell
cargo test -p pino-audio-io
cargo run -p pino-app
~~~

## Batas

- Jangan menambahkan sample rate bebas.
- Jangan merestart stream dari audio callback.
- Jangan menambah driver ASIO khusus.

## Handoff

Sebutkan device, buffer, dan skenario gagal yang diuji.

