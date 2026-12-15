# P0-004 — Lengkapi Sample VCSL C4–C6

**Status:** Done
**Fase:** P0
**Depends on:** P0-003, P1-002
**Handoff:** `handoffs/P0-004.md`
**Estimasi:** 0,5–1 hari

## Tujuan

Menambah sample VCSL Steinway B agar setiap nada C4–B5 (natural dan chromatic) dapat dimainkan dengan transpose paling jauh ±1 semitone.

## Latar belakang

P0-003 hanya mengunduh sample untuk spike: C4, E4, F#4, G#4, C5. Akibatnya loader P1-002 memetakan D5–B5 ke C5 dengan transpose naik 2–11 semitone, terlalu jauh dari batas aman docs/03 §8.2 dan akan terdengar tidak natural. VCSL menyampel whole-tone (C, D, E, F#, G#, A#), jadi melengkapi deret itu sampai C6 membuat semua nada C4–B5 berada dalam ±1 semitone dari sample terdekat.

## Konteks wajib

Baca hanya:

- `AGENTS.md` bagian 3, 4, 5, 7, 9, 11, 13.
- `docs/verification/sample-license.md` bagian "Pack terpilih", "File spike", "Cek peak", "Cara reproduksi".
- `docs/05-decisions-and-risks.md` ADR-012 dan ADR-013.
- `assets/manifest.json`.
- `crates/pino-audio/tests/sample_loader.rs`.
- API publik `crates/pino-core/src/note.rs` (`NoteId`, `natural_14()`) dan `crates/pino-audio/src/sample.rs` (`SampleBank::load_manifest`, `SampleBank::zone`, `Zone`). Baca signature dan doc-nya saja, bukan seluruh implementasi.

Jangan membuka file `.wav` sebagai teks.

## Scope file

Boleh membuat/mengubah:

- `assets/samples/` (hanya menambah 16 file di bawah; file lama tidak diubah)
- `assets/manifest.json`
- `docs/verification/sample-license.md`
- `crates/pino-audio/tests/sample_loader.rs`
- `handoffs/P0-004.md`
- `tasks/P0-004-sample-coverage.md`, `tasks/README.md` (status)

Jangan menyentuh `crates/*/src/`, `Cargo.toml`, `.github/`, atau lisensi di `assets/licenses/` kecuali ada teks lisensi baru.

## File yang ditambahkan

Sumber: repo `sgossner/VCSL`, commit `c1ea7bcc3c7309650ab0da9d15c9cd1fbc4a4c7e` (sama dengan P0-003), folder `Chordophones/Zithers/Grand Piano, Steinway B/Sus/`, mic close, `rr1`, layer `vl3` dan `vl4`. Keberadaan file sudah dicek lewat GitHub API pada 2026-12-14.

| Nada (MIDI) | File sumber `vl3` / `vl4` | Nama di `assets/samples/` |
|---|---|---|
| D4 (62) | `JHPiano_Sus_Close_D4_vl{3,4}_rr1.wav` | `vcsl_steinway_b_D4_vl{3,4}.wav` |
| A#4 (70) | `JHPiano_Sus_Close_A#4_vl{3,4}_rr1.wav` | `vcsl_steinway_b_As4_vl{3,4}.wav` |
| D5 (74) | `JHPiano_Sus_Close_D5_vl{3,4}_rr1.wav` | `vcsl_steinway_b_D5_vl{3,4}.wav` |
| E5 (76) | `JHPiano_Sus_Close_E5_vl{3,4}_rr1.wav` | `vcsl_steinway_b_E5_vl{3,4}.wav` |
| F#5 (78) | `JHPiano_Sus_Close_F#5_vl{3,4}_rr1.wav` | `vcsl_steinway_b_Fs5_vl{3,4}.wav` |
| G#5 (80) | `JHPiano_Sus_Close_G#5_vl{3,4}_rr1.wav` | `vcsl_steinway_b_Gs5_vl{3,4}.wav` |
| A#5 (82) | `JHPiano_Sus_Close_A#5_vl{3,4}_rr1.wav` | `vcsl_steinway_b_As5_vl{3,4}.wav` |
| C6 (84) | `JHPiano_Sus_Close_C6_vl{3,4}_rr1.wav` | `vcsl_steinway_b_C6_vl{3,4}.wav` |

Total 16 file. Unduhan sumber sekitar 76 MB; salinan yang di-commit sekitar 17 MB (16 × ±1,06 MB). Total `assets/samples/` setelah task sekitar 27 MB, sehingga Git LFS belum perlu.

URL unduhan: `https://raw.githubusercontent.com/sgossner/VCSL/<commit>/<path>`. Path harus di-encode: spasi `%20`, koma `%2C`, `#` `%23`.

## Langkah

1. Unduh 16 file sumber ke folder sementara di luar repo. Catat SHA-256, durasi, frame, dan peak setiap sumber.
2. Proses persis seperti P0-003 ("Cara reproduksi"): ambil 176.400 frame pertama (4,0 s), beri fade-out cos² pada 44.100 frame terakhir, simpan sebagai WAV PCM 24-bit stereo 44,1 kHz. Tanpa fade-in, tanpa perubahan gain, file sumber tidak diubah. Gunakan skrip sekali pakai di luar repo; jangan menambah crate ke workspace.
3. Pastikan frame 0–3 s salinan identik bit-per-bit dengan sumber, frame terakhir bernilai 0, dan peak < -0,1 dBFS.
4. Tambahkan 16 entri ke `samples` di `assets/manifest.json` dengan field yang sama seperti entri lama (`file`, `root_note`, `note_name`, `layer`, `sample_rate`, `bit_depth`, `channels`, `frames`, `duration_s`, `peak_dbfs`, `sha256`, `source{path, sha256, frames, duration_s, peak_dbfs}`). Urutkan menurut `root_note` lalu layer. `schema_version` tetap 1.
5. Perbarui `derived_notes`: setiap nada natural C4–B5 yang tidak tersampel langsung (F4, G4, A4, B4, F5, G5, A5, B5) dicatat dengan dua kandidat ±1 semitone, mengikuti format entri G4 yang sudah ada.
6. Perbarui test `sample_loader.rs`: jumlah sample menjadi 26, dan tambahkan test bahwa untuk setiap nada di `natural_14()` dan setiap layer, `SampleBank::zone` mengembalikan transpose dengan |semitone| ≤ 1. Tambahkan juga pemeriksaan untuk nada chromatic C4–B5 (MIDI 60–83).
7. Perbarui `docs/verification/sample-license.md`: tabel file (26 baris), total ukuran, rentang peak, dan catatan cakupan nada.

## Acceptance criteria

- 16 file baru ada di `assets/samples/`, dari sumber dan commit yang sama dengan P0-003.
- SHA-256 setiap file di manifest cocok dengan file di repo.
- Semua peak < -0,1 dBFS.
- Untuk semua nada MIDI 60–83 dan kedua layer, transpose terjauh ±1 semitone.
- `derived_notes` mencakup semua nada natural C4–B5 yang tidak tersampel langsung.
- File sample lama tidak berubah (checksum sama).
- Semua test workspace lulus.

## Verifikasi

~~~powershell
cargo test -p pino-audio sample_loader
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
Get-ChildItem assets/samples -File | Measure-Object -Property Length -Sum
~~~

Verifikasi manual: putar beberapa file baru (misalnya D5, A#5, C6) dan dengarkan klik atau noise di awal dan akhir.

## Batas

- Hanya 16 file di atas. Jangan menambah layer `vl2`, round robin lain, atau oktaf lain.
- Jangan mengubah kode di `crates/*/src/`. Jika test baru gagal karena logika pemetaan di loader, berhenti dan tulis handoff (jangan memperbaiki loader di task ini).
- Jangan mengubah gain atau menormalisasi ulang file.
- Jangan commit file sumber 22–32 detik.
- Jika ukuran total `assets/samples/` melebihi 50 MB, berhenti dan tanyakan soal Git LFS.

## Handoff

Isi `templates/HANDOFF.md` dengan daftar file, ukuran total, rentang peak, hasil test cakupan transpose, dan hasil dengar.
