# P0-002 — Spike Audio cpal

**Status:** Todo
**Fase:** P0
**Depends on:** P0-001
**Handoff:** `handoffs/P0-002.md`
**Estimasi:** 1 hari

## Tujuan

Membuktikan bahwa audio output dapat dibuka dan diisi tanpa drop-out pada perangkat target, sebelum engine produksi dibangun.

## Konteks wajib

Baca hanya:

- `AGENTS.md` bagian 8.
- `docs/03-technical-architecture.md` bagian 5, 9, 10.
- `docs/06-audio-deep-dive.md` bagian 7, 8.

## Scope file

- `spikes/audio_spike/Cargo.toml`
- `spikes/audio_spike/src/main.rs`
- `docs/verification/audio-spike-results.md`

## Langkah

1. Buat binary spike yang membuka device output default via cpal.
2. Mainkan sine 440 Hz pada amplitude 0,1 selama minimal 3 detik.
3. Cetak nama device, sample rate, format, dan buffer.
4. Tangani device tidak tersedia tanpa panic.
5. Uji 44,1 kHz dan 48 kHz.
6. Catat hasil xrun sederhana.

## Acceptance criteria

- Spike berbunyi di mesin target.
- Log menampilkan format yang dipilih.
- Menjalankan tanpa perangkat audio menghasilkan error yang jelas, bukan panic.
- Hasil dicatat di dokumen verifikasi.

## Verifikasi

~~~powershell
cargo run -p audio_spike
~~~

Verifikasi manual: dengarkan nada, catat drop-out, dan catat device.

## Batas

- Jangan memakai sample piano di spike.
- Jangan membuat abstraksi engine produksi.
- Spike boleh dibuang setelah hasil dicatat.
- Maksimal 250 baris.

## Handoff

Sertakan perangkat, sample rate, buffer, dan hasil dengar.

