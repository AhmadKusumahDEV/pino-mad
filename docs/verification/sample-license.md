# Verifikasi Lisensi Sample — Pino

Task: P0-003, P0-004
Status: **O-02 diputuskan 2026-12-09: VCSL Grand Piano, Steinway B (CC0), ADR-012.** Sample spike dan
pelengkapan cakupan C4–C6 sudah ditambahkan; lihat "Pack terpilih".
Tanggal riset: 2026-12-09 (diperbarui 2026-12-14 untuk P0-004)

Dokumen ini berisi perbandingan kandidat sample pack dan, di bagian "Pack terpilih", bukti lisensi,
daftar file, checksum, dan hasil cek peak untuk pack yang dipilih Founder.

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

## Pack terpilih

**VCSL — Grand Piano, Steinway B** (Versilian Studios LLC), CC0-1.0. Keputusan Founder 2026-12-09,
dicatat sebagai ADR-012 di `docs/05-decisions-and-risks.md`.

### Bukti lisensi

- `assets/licenses/VCSL-LICENSE-CC0-1.0.txt`: teks CC0 1.0 dari `LICENSE` repo VCSL.
- `assets/licenses/VCSL-README.md`: README VCSL yang menyatakan sample boleh dipakai untuk software
  komersial tanpa royalti dan tanpa kredit.
- `assets/licenses/VCSL-Steinway-B-NORMALIZED.txt`: catatan pembuat bahwa layer sudah dinormalisasi.
- `assets/licenses/README.md`: ringkasan lisensi, sumber, kredit, dan perubahan terhadap file sumber.
- GitHub API repo `sgossner/VCSL` melaporkan lisensi `CC0-1.0`.
- Sumber dipin ke commit `c1ea7bcc3c7309650ab0da9d15c9cd1fbc4a4c7e` (branch `master`).

**Distribusi dalam aplikasi komersial:** boleh. Atribusi tidak wajib; kredit tetap dicantumkan.

### File sample

Sumber: `Chordophones/Zithers/Grand Piano, Steinway B/Sus/`, mic close, round robin `rr1`, layer
`vl3` (lembut) dan `vl4` (keras). Semua sumber: WAV PCM stereo, 44.100 Hz, 24-bit, 12–32 detik, dan
sudah dipotong rapat di attack (sampel pertama −75 sampai −99 dBFS).

P0-003 menambahkan 5 nada spike (C4, E4, F#4, G#4, C5); P0-004 melengkapinya menjadi whole-tone
C4–C6 dengan 8 nada tambahan (D4, A#4, D5, E5, F#5, G#5, A#5, C6). Root sample sekarang berada
setiap 2 semitone, sehingga setiap nada MIDI 60–83 hanya perlu transpose ±1 semitone.

Salinan di `assets/samples/`: one-shot 4,0 detik (176.400 frame), stereo, 44.100 Hz, 24-bit. Frame
0–3 detik identik bit-per-bit dengan sumber (diperiksa dengan perbandingan array), 1 detik terakhir
fade-out cos², frame terakhir bernilai 0, tanpa fade-in dan tanpa perubahan gain. Total 26 file,
±27,5 MB. Sepuluh file P0-003 tidak diubah (SHA-256 sama).

| File | Nada (MIDI) | Layer | Peak dBFS | SHA-256 salinan | File sumber | Durasi sumber | SHA-256 sumber |
|---|---|---|---|---|---|---|---|
| `vcsl_steinway_b_C4_vl3.wav` | C4 (60) | vl3 | -1.86 | `e5808950450ecf1d…` | `JHPiano_Sus_Close_C4_vl3_rr1.wav` | 31.6 s | `1e7ec3baf2c9bb78…` |
| `vcsl_steinway_b_C4_vl4.wav` | C4 (60) | vl4 | -2.54 | `bd485a58051e573d…` | `JHPiano_Sus_Close_C4_vl4_rr1.wav` | 24.1 s | `685f41c6e8e8e466…` |
| `vcsl_steinway_b_D4_vl3.wav` | D4 (62) | vl3 | -3.21 | `7049510a854063f4…` | `JHPiano_Sus_Close_D4_vl3_rr1.wav` | 25.8 s | `62f07ca9027742ac…` |
| `vcsl_steinway_b_D4_vl4.wav` | D4 (62) | vl4 | -2.84 | `1939046a174a26a8…` | `JHPiano_Sus_Close_D4_vl4_rr1.wav` | 28.2 s | `08edd002d175a05d…` |
| `vcsl_steinway_b_E4_vl3.wav` | E4 (64) | vl3 | -2.28 | `86f832c984d2d386…` | `JHPiano_Sus_Close_E4_vl3_rr1.wav` | 28.2 s | `27cdbe9e92b07d04…` |
| `vcsl_steinway_b_E4_vl4.wav` | E4 (64) | vl4 | -2.22 | `8eb0a36931cc2bdf…` | `JHPiano_Sus_Close_E4_vl4_rr1.wav` | 27.4 s | `8dddd495a900b4c1…` |
| `vcsl_steinway_b_Fs4_vl3.wav` | F#4 (66) | vl3 | -3.11 | `503325e29928e268…` | `JHPiano_Sus_Close_F#4_vl3_rr1.wav` | 27.8 s | `f1e94953958c04dd…` |
| `vcsl_steinway_b_Fs4_vl4.wav` | F#4 (66) | vl4 | -2.14 | `1d037c9ea339a1fd…` | `JHPiano_Sus_Close_F#4_vl4_rr1.wav` | 30.6 s | `7edd6ac1d1ce7535…` |
| `vcsl_steinway_b_Gs4_vl3.wav` | G#4 (68) | vl3 | -1.07 | `05d0c3e3d115ebb3…` | `JHPiano_Sus_Close_G#4_vl3_rr1.wav` | 25.4 s | `654604eb87a5907f…` |
| `vcsl_steinway_b_Gs4_vl4.wav` | G#4 (68) | vl4 | -0.34 | `8f91974d03979e07…` | `JHPiano_Sus_Close_G#4_vl4_rr1.wav` | 22.3 s | `d02644f6902698a6…` |
| `vcsl_steinway_b_As4_vl3.wav` | A#4 (70) | vl3 | -4.21 | `dd6ab336a8f14f96…` | `JHPiano_Sus_Close_A#4_vl3_rr1.wav` | 24.8 s | `da064ffab82a822b…` |
| `vcsl_steinway_b_As4_vl4.wav` | A#4 (70) | vl4 | -3.14 | `2803b07827363d1f…` | `JHPiano_Sus_Close_A#4_vl4_rr1.wav` | 22.5 s | `dea791ede308fd45…` |
| `vcsl_steinway_b_C5_vl3.wav` | C5 (72) | vl3 | -0.57 | `d6d6a676b1abf93a…` | `JHPiano_Sus_Close_C5_vl3_rr1.wav` | 28.9 s | `c1251ce77aac2a28…` |
| `vcsl_steinway_b_C5_vl4.wav` | C5 (72) | vl4 | -0.56 | `5e21164dff39644e…` | `JHPiano_Sus_Close_C5_vl4_rr1.wav` | 22.9 s | `0275bfb13af31cc0…` |
| `vcsl_steinway_b_D5_vl3.wav` | D5 (74) | vl3 | -4.33 | `91cf69e8a7c0ef10…` | `JHPiano_Sus_Close_D5_vl3_rr1.wav` | 21.8 s | `ef6aa60760ae682b…` |
| `vcsl_steinway_b_D5_vl4.wav` | D5 (74) | vl4 | -2.64 | `aa197d2ce43c2a73…` | `JHPiano_Sus_Close_D5_vl4_rr1.wav` | 18.4 s | `8a07194281470d1f…` |
| `vcsl_steinway_b_E5_vl3.wav` | E5 (76) | vl3 | -5.96 | `c3943510b2e225b6…` | `JHPiano_Sus_Close_E5_vl3_rr1.wav` | 19.2 s | `f6b18118f8634013…` |
| `vcsl_steinway_b_E5_vl4.wav` | E5 (76) | vl4 | -4.34 | `66750dfe4c4170ed…` | `JHPiano_Sus_Close_E5_vl4_rr1.wav` | 17.1 s | `707f4aee717d845f…` |
| `vcsl_steinway_b_Fs5_vl3.wav` | F#5 (78) | vl3 | -2.34 | `b5f08b0b941e6d69…` | `JHPiano_Sus_Close_F#5_vl3_rr1.wav` | 17.4 s | `30ae5b3b74fe543e…` |
| `vcsl_steinway_b_Fs5_vl4.wav` | F#5 (78) | vl4 | -1.65 | `5e67c65b6ebd6a3e…` | `JHPiano_Sus_Close_F#5_vl4_rr1.wav` | 14.6 s | `0d96590304bf9480…` |
| `vcsl_steinway_b_Gs5_vl3.wav` | G#5 (80) | vl3 | -3.04 | `9259ae71570b6bea…` | `JHPiano_Sus_Close_G#5_vl3_rr1.wav` | 16.4 s | `1d3959d90d2832bf…` |
| `vcsl_steinway_b_Gs5_vl4.wav` | G#5 (80) | vl4 | -3.73 | `04f4e7c7a4781657…` | `JHPiano_Sus_Close_G#5_vl4_rr1.wav` | 13.7 s | `57a5a31891005ed2…` |
| `vcsl_steinway_b_As5_vl3.wav` | A#5 (82) | vl3 | -4.31 | `f5d672232cca3838…` | `JHPiano_Sus_Close_A#5_vl3_rr1.wav` | 14.4 s | `34634f370b67ec4e…` |
| `vcsl_steinway_b_As5_vl4.wav` | A#5 (82) | vl4 | -4.67 | `85a60ca04d24420c…` | `JHPiano_Sus_Close_A#5_vl4_rr1.wav` | 15.8 s | `5dd05a835c976317…` |
| `vcsl_steinway_b_C6_vl3.wav` | C6 (84) | vl3 | -4.81 | `4db2e6dcc74391ee…` | `JHPiano_Sus_Close_C6_vl3_rr1.wav` | 17.5 s | `5c162458135f81ae…` |
| `vcsl_steinway_b_C6_vl4.wav` | C6 (84) | vl4 | -3.10 | `38512102f4ececda…` | `JHPiano_Sus_Close_C6_vl4_rr1.wav` | 12.9 s | `a82af5b0bfef82f7…` |

Checksum lengkap ada di `assets/manifest.json` (`sha256` dan `source.sha256`).

Delapan nada natural tidak tersampel langsung: F4, G4, A4, B4, F5, G5, A5, dan B5. Manifest mencatat
dua kandidat ±1 semitone untuk masing-masing (`derived_notes`), mis. G4 dari F#4 +1 atau G#4 −1.
Loader memilih root terdekat, dan bila jarak seri memilih root yang lebih tinggi (pitch turun). Pilihan
akhir ditentukan lewat uji dengar (R-03). Dengan root whole-tone C4–C6, semua MIDI 60–83 berada dalam
±1 semitone; test `sample_loader_keeps_transpose_within_one_semitone_c4_to_b5` memeriksa keduanya.

### Cek peak

Peak salinan −5,96 sampai −0,34 dBFS, sama dengan sumber karena gain tidak diubah. Semua di bawah
batas −0,1 dBFS. Tiga belas dari 26 file berada di atas target −3 dBFS docs/06 §8, tetapi tidak
dinormalisasi ulang: catatan pembuat melarang menggeser gain per layer, dan headroom polifoni diatur
oleh voice gain −6 dB dan master −6 dB (docs/06 §8). Jika engine butuh trim, pakai satu gain tetap
yang sama untuk semua sample.

### Cara reproduksi

1. Unduh file sumber dari `https://raw.githubusercontent.com/sgossner/VCSL/<commit>/<path>`.
2. Cocokkan SHA-256 dengan `source.sha256` di manifest.
3. Ambil 176.400 frame pertama, kalikan 44.100 frame terakhir dengan `cos²(t·π/2)`, `t` dari 0 ke 1,
   simpan sebagai PCM 24-bit dengan format yang sama.

Pemotongan dan pengukuran memakai skrip Python sekali pakai (numpy) di luar repo; tidak ada crate
baru di workspace.

## Sumber

- https://sfzinstruments.github.io/pianos
- https://github.com/sgossner/VCSL (README, `Chordophones/Zithers/Grand Piano, Steinway B/NORMALIZED.txt`)
- https://versilian-studios.com/vcsl-keys/
- https://sfzinstruments.github.io/pianos/salamander
- https://archive.org/details/SalamanderGrandPianoV3
- https://theremin.music.uiowa.edu/mis.html, https://theremin.music.uiowa.edu/MISpiano.html
- https://github.com/sfzinstruments/SplendidGrandPiano
