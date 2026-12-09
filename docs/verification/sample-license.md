# Verifikasi Lisensi Sample — Pino

Task: P0-003
Status: **Menunggu keputusan O-02 (Founder)**. Belum ada file sample yang diunduh.
Tanggal riset: 2026-12-09

Dokumen ini berisi perbandingan kandidat sample pack. Setelah Founder memilih, bagian
"Pack terpilih" diisi dengan bukti lisensi, daftar file, checksum, dan hasil cek peak.

## Kebutuhan

- Piano akustik, sample one-shot untuk C4–B5 natural (MVP) dan chromatic C4–B5 (MVP 2).
- Minimal 2 velocity layer (ADR-005, O-03 default 2).
- Lisensi tertulis yang mengizinkan redistribusi di dalam aplikasi, termasuk komersial.
- Spike P0-002 butuh C4, E4, G4, C5.

## Perbandingan kandidat

Semua data diambil dari halaman sumber dan listing GitHub API, tanpa mengunduh sample.
"Belum dicek" berarti sumber tidak menyebutkannya; nilai itu diukur setelah unduh.

| # | Pack | Lisensi | Komersial dalam app | Atribusi | Nada C4–B5 tersampel langsung | Layer | Rate / bit | Ukuran |
|---|---|---|---|---|---|---|---|---|
| 1 | VCSL — Grand Piano, Steinway B (Joachim's Piano), Versilian Studios | CC0-1.0 | Ya, eksplisit | Tidak wajib | Whole-tone: C, D, E, F#, G#, A# (oktaf 4 dan 5). G4 = F#4/G#4 ±1 semitone | 3 (vl2–vl4), 1 RR | Belum dicek (WAV) | ±211 MB untuk oktaf 4–5 (36 file, sustain panjang); spike ±71 MB sebelum dipotong |
| 2 | Salamander Grand Piano V3 (Yamaha C5), Alexander Holm | CC-BY-3.0 | Ya (CC-BY mengizinkan) | **Wajib** (nama penulis, judul, link lisensi) | Minor third: C, D#, F#, A. C4 dan C5 langsung; E4, G4 ±1 semitone | 16 | 48 kHz/24-bit (atau rilis 44,1 kHz/16-bit) | Arsip 1,18 GB (24-bit) atau 394 MB (16-bit); versi FLAC per file ada di repo sfzinstruments |
| 3 | University of Iowa MIS — Steinway model B | Tanpa nama lisensi; teks: "may be downloaded and used for any projects, without restrictions" | Tersirat, tidak eksplisit menyebut komersial | Tidak disebut (diminta memberi kabar) | Chromatic penuh A0–C8 | 3 (pp, mf, ff) | 44,1 kHz/16-bit stereo AIFF | ±4,9 MB per file; C4–B5 chromatic ×3 ≈ 350 MB mentah |
| 4 | Splendid Grand Piano (AKAI), sfzinstruments | Klaim "Public Domain" di README, tanpa file LICENSE | Tidak disebut | Tidak disebut | Mayoritas chromatic (sebagian terlihat) | 4 (+1 hasil filter) | Belum dicek (FLAC) | 77–256 MB (sumber bertentangan) |
| 5 | VCSL — Upright Piano, Yamaha | CC0-1.0 | Ya, eksplisit | Tidak wajib | Hanya C dan G (C4, G4, C5, G5) | 3, 2 RR | Belum dicek (WAV) | ±2,5–3,7 MB per file C4 |

Dikecualikan: Scarypiano (CC0, tetapi sample Iowa yang sengaja diproses menjadi suara "monster"),
LivingRoom Upright (CC-BY-SA-4.0, share-alike berisiko untuk aplikasi komersial), Piano in 162 dan
Church Steinway (lisensi tidak tertulis di indeks sfzinstruments), VCSL Grand Piano Kawai (ditandai
"LEGACY", pola nada tidak beraturan: F4, G4, A4 tidak ada).

## Penilaian risiko lisensi

| # | Risiko lisensi | Catatan |
|---|---|---|
| 1 | Rendah | CC0 + README menyatakan boleh untuk software komersial tanpa kredit. Catatan teknis: layer sudah dinormalisasi; dinamika harus dibentuk ulang lewat kurva velocity. |
| 2 | Rendah | Lisensi standar dan jelas. Kewajiban atribusi harus muncul di layar Tentang dan `assets/licenses/`. |
| 3 | Sedang | Izin luas tetapi bukan lisensi formal; tidak eksplisit menyebut redistribusi komersial. Perlu konfirmasi tertulis dari EMS Iowa agar aman. |
| 4 | Tinggi | Asal klaim domain publik ("dirilis AKAI awal 2000") tidak dapat diverifikasi; tidak ada teks lisensi. Sesuai AGENTS.md §11 tidak dipakai. |
| 5 | Rendah | Lisensi sama dengan #1, tetapi cakupan nada terlalu jarang (interval kwint). |

## Rekomendasi agent (bukan keputusan)

**Kandidat 1 — VCSL Steinway B.** Lisensi paling bersih (CC0, komersial eksplisit, tanpa
atribusi), 3 layer cukup untuk ADR-005 (pakai 2 dari 3, misal vl3/vl4), C4/E4/C5 tersampel
langsung, dan file dapat diunduh satuan dari GitHub tanpa arsip besar. Kekurangannya: G4 dan nada
ganjil lain dipitch ±1 semitone (sesuai rencana R-03), dan kualitas belum diuji dengar.

Alternatif bila kualitas #1 kurang saat blind test (R-08): **Kandidat 2 — Salamander**, dengan
konsekuensi atribusi wajib dan E4/G4 harus dipitch.

## Rencana setelah O-02 diputuskan

1. Unduh hanya file spike (contoh untuk #1: `JHPiano_Sus_Close_{C4,E4,F#4,G#4,C5}_vl{3,4}_rr1.wav`
   dari `github.com/sgossner/VCSL`, total ±71 MB) ke folder sementara.
2. Simpan teks lisensi dan README sumber di `assets/licenses/`.
3. Catat checksum SHA-256 file asli, lalu buat salinan one-shot 3–4 detik dengan fade-out
   (file asli tidak diubah) di `assets/samples/`.
4. Isi `assets/manifest.json`: root note (MIDI), layer, sample rate, bit depth, durasi, checksum.
5. Ukur peak; harus di bawah -0,1 dBFS (target -3 dBFS sesuai docs/06 §8, tanpa normalisasi ulang yang destruktif).

## Sumber

- https://sfzinstruments.github.io/pianos
- https://github.com/sgossner/VCSL (README, `Chordophones/Zithers/Grand Piano, Steinway B/NORMALIZED.txt`)
- https://versilian-studios.com/vcsl-keys/
- https://sfzinstruments.github.io/pianos/salamander
- https://archive.org/details/SalamanderGrandPianoV3
- https://theremin.music.uiowa.edu/mis.html, https://theremin.music.uiowa.edu/MISpiano.html
- https://github.com/sfzinstruments/SplendidGrandPiano
