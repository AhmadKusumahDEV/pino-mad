# P3-004 — Sustain Pedal

**Status:** Done
**Fase:** P3
**Depends on:** P1-004, P2-006
**Handoff:** `handoffs/P3-004.md`
**Estimasi:** 1 hari

## Tujuan

Menambahkan sustain pedal dari tombol Spasi ke engine audio tanpa alokasi di callback, dengan
jalur yang sama siap dipakai pedal MIDI pada P3-002. Selama Spasi ditahan, nada yang dilepas tetap
berbunyi; begitu Spasi dilepas, semua voice yang ditahan masuk release normal. Semua jalur
all-notes-off mematikan sustain dan melepas seluruh voice, termasuk yang ditahan dan nada tertunda
di Stealing.

Pecahan dari P3-002 agar setiap task tetap kecil. P3-002 kini hanya perangkat MIDI dan bergantung
pada P3-001 dan P3-004.

## Konteks wajib

- `AGENTS.md` bagian 3, 4, 5, 6, 7, 8, 10, 12, 13 dan `.agents/skills/pino-audio/SKILL.md`.
- `docs/02-functional-requirements.md` FR-AUD-004, FR-KEY-003, FR-KEY-004, bagian 4.2 dan 4.3.
- `docs/06-audio-deep-dive.md` bagian 11.
- `tasks/P3-002-midi-sustain.md`, `tasks/README.md`, `tasks/DEPENDENCY_GRAPH.md`,
  `tasks/FR_TRACEABILITY.md`, `tasks/ROADMAP_COVERAGE.md`.
- `crates/pino-audio/src/engine.rs`, `voice.rs`, `tests/voice_pool.rs`.
- `crates/pino-audio-io/src/command.rs`, `render.rs`.
- `crates/pino-input/src/state.rs`, `lib.rs`.
- `crates/pino-ui/src/input.rs`, `app.rs`, `strings.rs`, `crates/pino-app/src/audio.rs`.

## Scope file

- `crates/pino-audio/src/engine.rs`, `voice.rs`, `tests/sustain.rs`.
- `crates/pino-audio-io/src/command.rs`, `render.rs`.
- `crates/pino-input/src/sustain.rs` (baru), `lib.rs`, `tests/sustain.rs`.
- `crates/pino-ui/src/input.rs`, `app.rs`, `strings.rs`, `tests/input.rs`, `tests/sustain.rs`.
- `crates/pino-app/src/audio.rs`.
- `tasks/P3-004-sustain.md`, `P3-002-midi-sustain.md`, `README.md`,
  `DEPENDENCY_GRAPH.md`, `FR_TRACEABILITY.md`, `ROADMAP_COVERAGE.md`.
- `handoffs/P3-004.md`, `docs/05-decisions-and-risks.md` (ADR-024).

Di luar scope: perangkat MIDI dan midir (P3-002), half-pedal, urutan pemilihan voice stealing, loop
sample, panel pengaturan, dan CI. Tidak ada crate baru.

## Langkah

1. Tulis rencana dan jawab delapan pertanyaan AGENTS.md §8 di handoff.
2. Engine: `set_sustain(bool)` dengan flag ditahan pada voice/pending; note-off menahan saat aktif,
   melepas dengan envelope normal saat dimatikan, nada yang masih ditekan tetap berbunyi.
3. Tangani voice stealing tertunda, nada berulang saat versi lama ditahan, voice dipakai ulang tanpa
   mewarisi tanda ditahan, sustain tidak menghidupkan voice Releasing, dan nilai sama idempoten.
4. Tambah operasi all-notes-off nyata di engine (mematikan sustain, melepas voice ditahan dan
   membatalkan pending Stealing) lalu pakai untuk `AudioCommand::AllNotesOff`.
5. Tambah `AudioCommand::Sustain(bool)`: sustain mati kritis memakai slot cadangan, sustain nyala
   tidak; urutan terhadap note-on/off terjaga lewat antrean FIFO.
6. `pino-input`: `SustainState` fixed-capacity dengan OR sumber Spasi dan MIDI per device/channel;
   hanya mengeluarkan perubahan gabungan; bisa melepas satu sumber, satu device, dan semuanya.
7. UI: Spasi fisik = sustain, ulangan otomatis dan Ctrl/Alt/Win diabaikan, fokus kontrol lewat Tab
   memblokir sustain, keyup selalu diproses, semua jalur all-notes-off membersihkan sustain, status
   sustain tidak kedaluwarsa saat audio Memuat dan dikirim ulang sebelum nada tertunda, footer
   menampilkan petunjuk/status sustain.
8. Tambah test offline tanpa perangkat/window untuk seluruh perilaku di atas, lalu perbarui task,
   tabel, ADR, dan handoff.

## Acceptance criteria

- Spasi ditahan menahan note-off; Spasi dilepas melepas semua voice yang ditahan dengan release
  normal, nada yang tombolnya masih ditekan tetap berbunyi, tanpa alokasi dan tanpa lonjakan sampel.
- Voice stealing yang nadanya dilepas saat sustain aktif tetap memulai nada baru dalam status
  ditahan; nada sama yang ditekan ulang melepas versi lama; voice dipakai ulang tidak mewarisi tanda
  ditahan; sustain tidak menghidupkan voice Releasing; nilai sama berulang idempoten.
- `AudioCommand::AllNotesOff` mematikan sustain dan melepas semua voice termasuk yang ditahan dan
  pending Stealing; `Sustain(false)` memakai slot cadangan, `Sustain(true)` tidak.
- `SustainState` fixed-capacity, tanpa alokasi, OR Spasi + MIDI, tidak bisa tersangkut aktif saat
  kapasitas penuh.
- Spasi tidak membunyikan nada dan tidak menutup onboarding; fokus kontrol lewat Tab mengaktifkan
  kontrol dan bukan sustain; keyup Spasi selalu diproses.
- Fokus window hilang, panel dibuka, Escape dua kali, "Coba lagi", dan window ditutup mematikan
  sustain; Spasi tertahan tidak menyalakan sustain lagi sampai ditekan ulang.
- Sustain saat audio Memuat tidak masuk antrean tertunda yang kedaluwarsa; setiap audio siap
  mengirim volume, reverb, sustain sekarang, lalu nada tertunda.
- Footer memuat petunjuk menahan Spasi dan keterangan teks saat sustain aktif; muat di 1024 px.
- Batas keras 8 detik FR-AUD-004 terpenuhi oleh sample one-shot 4 detik tanpa timer tambahan dan
  dicatat di ADR untuk ditinjau ulang saat loop sample/longer sample dipakai.
- Semua perintah verifikasi lulus; satu commit lokal di `feat/p3-004-sustain`.

## Verifikasi

~~~powershell
cargo test -p pino-audio
cargo test -p pino-audio-io
cargo test -p pino-input
cargo test -p pino-ui
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p pino-app
~~~

Verifikasi manual: jalankan `pino-app` 8 detik dengan `APPDATA` sementara, pastikan tidak crash.
Verifikasi visual/audio dengar diserahkan ke orkestrator/user.

## Batas

- Jangan menambah crate atau dependensi.
- Jangan menambah alokasi/lock/I/O di callback audio.
- Jangan mengubah perangkat MIDI/midir, half-pedal, urutan voice stealing, loop sample, panel
  pengaturan, atau CI.
- Jangan menambah timer batas keras 8 detik; cukup catat di ADR.

## Handoff

Lihat `handoffs/P3-004.md`.
