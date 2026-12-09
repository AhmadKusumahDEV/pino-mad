# P1-005 — Reverb Realtime-safe

**Status:** Todo
**Fase:** P1
**Depends on:** P1-004
**Handoff:** `handoffs/P1-005.md`
**Estimasi:** 1–2 hari

## Tujuan

Menambahkan ruang suara yang membuat piano terdengar lebih hidup, tanpa menambah klik atau latency berlebih.

## Konteks wajib

- `docs/03-technical-architecture.md` bagian 8.7.
- `docs/06-audio-deep-dive.md` bagian 12.
- `docs/02-functional-requirements.md` FR-AUD-005.

## Scope file

- `crates/pino-audio/src/reverb.rs`
- `crates/pino-audio/tests/reverb.rs`

## Langkah

1. Implementasikan Freeverb sederhana.
2. Alokasikan delay line saat startup.
3. Parameter wet, room size, dan damping.
4. Smooth wet 20–50 ms.
5. Pastikan wet 0 identik dengan bypass.
6. Uji sample rate 44,1 kHz dan 48 kHz.

## Acceptance criteria

- Wet 0 menghasilkan output yang sama dengan bypass.
- Perubahan wet tidak menimbulkan zipper.
- Tidak ada alokasi di `process`.
- Reverb tidak menambah latency lebih dari satu buffer.

## Verifikasi

~~~powershell
cargo test -p pino-audio reverb
~~~

## Batas

- Jangan memakai convolution/FFT.
- Jangan menambah parameter yang tidak ada di FR.
- Jangan mengubah mixer selain titik sisip reverb.

## Handoff

Sebutkan default dan cara menguji bypass.

