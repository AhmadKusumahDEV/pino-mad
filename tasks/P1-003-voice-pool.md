# P1-003 — Voice Pool dan Lifecycle

**Status:** Todo
**Fase:** P1
**Depends on:** P1-002
**Handoff:** `handoffs/P1-003.md`
**Estimasi:** 1–2 hari

## Tujuan

Memutar banyak nada secara bersamaan tanpa mengalokasikan voice saat runtime.

## Konteks wajib

- `docs/03-technical-architecture.md` bagian 6, 8.1, 8.8.
- `docs/02-functional-requirements.md` FR-AUD-003.

## Scope file

- `crates/pino-audio/src/voice.rs`
- `crates/pino-audio/src/engine.rs`
- `crates/pino-audio/src/lib.rs`
- `crates/pino-audio/tests/voice_pool.rs`

## Langkah

1. Buat pool 32 voice tetap.
2. Note-on mengambil voice kosong atau melakukan stealing.
3. Note-off memindahkan voice ke release.
4. Voice bebas dikembalikan ke pool setelah amplitude nol.
5. Fade 5–10 ms sebelum reuse.
6. Catat jumlah voice drop untuk diagnostik.

## Acceptance criteria

- 64 note-on berturut-turut tidak panic.
- Tidak pernah ada lebih dari 32 voice aktif.
- Voice stealing tidak menghasilkan diskontinuitas di atas threshold.
- Note-off untuk voice yang sudah di-steal tidak panic.

## Verifikasi

~~~powershell
cargo test -p pino-audio voice_pool
~~~

## Batas

- Belum perlu reverb.
- Belum perlu cpal.
- Jangan memakai Vec yang tumbuh di jalur note-on.

## Handoff

Sebutkan strategi stealing dan cara mengukur fade.

