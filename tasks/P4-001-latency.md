# P4-001 — Instrumentasi Latency

**Status:** Todo
**Fase:** P4
**Depends on:** P1-006
**Handoff:** `handoffs/P4-001.md`
**Estimasi:** 1 hari

## Tujuan

Mengukur waktu dari input ke suara agar target p95 dapat diverifikasi, bukan ditebak.

## Konteks wajib

- `docs/02-functional-requirements.md` FR-PERF-001.
- `docs/06-audio-deep-dive.md` bagian 7.

## Scope file

- `crates/pino-audio/src/timing.rs`
- `crates/pino-app/src/diagnostics.rs`
- `docs/verification/latency.md`

## Langkah

1. Catat timestamp input saat event diterima.
2. Catat timestamp blok output.
3. Hitung selisih dan simpan histogram sederhana.
4. Laporkan p50/p95 setelah 100 note.
5. Simpan hasil ke dokumen verifikasi.

## Acceptance criteria

- Timestamp memakai monotonic clock.
- Overhead pengukuran tidak terasa di audio callback.
- p50/p95 dapat dibaca.
- Hasil untuk buffer 128/256/512 tercatat.

## Verifikasi

~~~powershell
cargo test -p pino-audio timing
cargo run -p pino-app
~~~

## Batas

- Jangan memakai wall clock.
- Jangan menulis log di callback.
- Jangan menjadikan pengukuran sebagai fitur pengguna MVP.

## Handoff

Sertakan tabel hasil per buffer dan perangkat.

