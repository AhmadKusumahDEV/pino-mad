# P0-003 — Lisensi Sample dan Manifest

**Status:** Blocked (menunggu O-02)
**Fase:** P0
**Depends on:** -
**Handoff:** `handoffs/P0-003.md`
**Estimasi:** 1–2 hari

## Tujuan

Memastikan sample piano boleh didistribusikan dan mendokumentasikan metadata yang dibutuhkan engine.

## Konteks wajib

- `docs/06-audio-deep-dive.md` bagian 3, 8, 11.
- `docs/05-decisions-and-risks.md` R-08.

## Scope file

- `assets/licenses/`
- `assets/samples/` (hanya file yang boleh disimpan)
- `assets/manifest.json`
- `docs/verification/sample-license.md`

## Langkah

1. Pilih sample pack dengan lisensi tertulis.
2. Simpan bukti lisensi dan atribusi.
3. Siapkan sample C4, E4, G4, C5 untuk spike.
4. Catat root note, layer, sample rate, bit depth, durasi, dan checksum.
5. Pastikan peak tidak clipping.
6. Catat apakah sample boleh didistribusikan dalam aplikasi komersial.

## Acceptance criteria

- Ada dokumen lisensi yang dapat dibaca.
- Ada minimal 4 sample untuk spike.
- Manifest valid dan sesuai file.
- Peak sample berada di bawah -0,1 dBFS.
- Tidak ada sample dengan lisensi tidak jelas.

## Verifikasi

~~~powershell
Get-ChildItem assets/samples -File
Get-Content assets/manifest.json
~~~

Verifikasi manual: putar sample di pemutar audio dan dengarkan noise/klik.

## Batas

- Jangan mengunduh sample tanpa lisensi.
- Jangan mengubah sample secara destruktif.
- Jika lisensi tidak jelas, ubah status menjadi Blocked.

## Handoff

Sebutkan sumber, lisensi, dan batasan penggunaan.

