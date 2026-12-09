# P1-004 — Envelope, Gain, dan Mixer

**Status:** Todo
**Fase:** P1
**Depends on:** P1-003
**Handoff:** `handoffs/P1-004.md`
**Estimasi:** 1 hari

## Tujuan

Membuat perubahan volume dan pelepasan nada halus, tanpa klik, dengan gain staging yang aman.

## Konteks wajib

- `docs/06-audio-deep-dive.md` bagian 8, 9, 10.
- `docs/02-functional-requirements.md` FR-AUD-005, FR-AUD-006.

## Scope file

- `crates/pino-audio/src/envelope.rs`
- `crates/pino-audio/src/gain.rs`
- `crates/pino-audio/src/mixer.rs`
- `crates/pino-audio/tests/envelope_gain.rs`

## Langkah

1. Buat envelope ADSR sederhana.
2. Buat smoothed gain satu-pole.
3. Buat bus stereo dry.
4. Tambahkan soft limiter.
5. Pastikan gain -60 dB menjadi mute.
6. Test impulse untuk mendeteksi diskontinuitas.

## Acceptance criteria

- Offline render tidak mengandung NaN/Inf.
- Gain -60 dB menghasilkan output nol.
- Perubahan gain tidak menimbulkan zipper.
- 32 voice tidak melewati [-1, 1] setelah limiter.

## Verifikasi

~~~powershell
cargo test -p pino-audio envelope_gain
~~~

## Batas

- Jangan mengubah voice selection.
- Jangan menambahkan reverb.
- Jangan memakai floating point yang tidak stabil untuk envelope.

## Handoff

Sebutkan nilai default attack, release, dan limiter.

