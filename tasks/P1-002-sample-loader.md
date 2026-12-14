# P1-002 — Sample Loader WAV

**Status:** Done
**Fase:** P1
**Depends on:** P1-001, P0-003
**Handoff:** `handoffs/P1-002.md`
**Estimasi:** 1 hari

## Tujuan

Memuat sample piano menjadi data PCM yang siap dipakai engine audio.

## Konteks wajib

- `docs/03-technical-architecture.md` bagian 8.2, 11.
- `docs/06-audio-deep-dive.md` bagian 6, 8, 11.

## Scope file

- `crates/pino-audio/src/sample.rs`
- `crates/pino-audio/src/lib.rs`
- `crates/pino-audio/tests/sample_loader.rs`
- `crates/pino-audio/Cargo.toml`

## Langkah

1. Definisikan `Sample`, `SampleBank`, dan `VelocityLayer`.
2. Loader WAV memakai hound.
3. Validasi sample rate, channel, dan panjang.
4. Normalisasi ke peak target -3 dBFS.
5. Resample ke 48 kHz di load time bila perlu.
6. Kembalikan error domain untuk file rusak atau hilang.

## Acceptance criteria

- Sample percobaan dimuat.
- File rusak menghasilkan error, bukan panic.
- Sample rate akhir seragam.
- Peak tidak melewati -0,1 dBFS.
- Loader tidak dipanggil dari audio thread.

## Verifikasi

~~~powershell
cargo test -p pino-audio sample_loader
~~~

## Batas

- Jangan mengimplementasikan voice atau reverb.
- Jangan membaca file dari audio callback.
- Maksimal 400 baris logika.

## Handoff

Sebutkan format input yang didukung dan batasan durasi.

