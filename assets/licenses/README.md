# Lisensi aset audio Pino

## Sample piano — VCSL Grand Piano, Steinway B

| Item | Nilai |
|---|---|
| Pack | Versilian Community Sample Library (VCSL), "Grand Piano, Steinway B" (Joachim's Piano) |
| Pembuat | Versilian Studios LLC |
| Sumber | https://github.com/sgossner/VCSL, commit `c1ea7bcc3c7309650ab0da9d15c9cd1fbc4a4c7e` |
| Folder sumber | `Chordophones/Zithers/Grand Piano, Steinway B/Sus/` |
| Lisensi | Creative Commons Zero v1.0 Universal (CC0-1.0), teks lengkap di `VCSL-LICENSE-CC0-1.0.txt` |
| Penggunaan komersial | Boleh. README VCSL menyebut boleh dipakai "even make commercial software", tanpa royalti |
| Redistribusi di dalam aplikasi | Boleh (CC0 melepaskan hak cipta sejauh diizinkan hukum) |
| Atribusi | Tidak wajib. Pino tetap mencantumkan kredit di bawah ini |
| Keputusan | ADR-012 di `docs/05-decisions-and-risks.md` (O-02, 2026-12-09) |

Kredit yang ditampilkan:

> Sample piano: Versilian Studios — Versilian Community Sample Library (VCSL), CC0-1.0.

## Isi folder ini

| File | Asal |
|---|---|
| `VCSL-LICENSE-CC0-1.0.txt` | Salinan apa adanya dari `LICENSE` di repo VCSL |
| `VCSL-README.md` | Salinan apa adanya dari `README.md` di repo VCSL (pernyataan izin komersial) |
| `VCSL-Steinway-B-NORMALIZED.txt` | Salinan apa adanya dari catatan pembuat di folder instrumen: layer sudah dinormalisasi, gain antar layer tidak boleh digeser terpisah |

## Perubahan terhadap file sumber

File di `assets/samples/` adalah salinan one-shot 4 detik dari file sumber: frame 0–3 detik identik
bit-per-bit, 1 detik terakhir diberi fade-out, tanpa perubahan gain. Checksum SHA-256 file sumber dan
salinan dicatat di `assets/manifest.json`. Detail verifikasi ada di
`docs/verification/sample-license.md`.
