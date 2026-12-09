# Handoffs

Setiap task yang selesai, diblokir, atau dihentikan harus meninggalkan handoff di folder ini.

## Penamaan

Gunakan ID task:

~~~text
handoffs/P0-001.md
handoffs/P1-003.md
handoffs/P6-002.md
~~~

Satu file per task. Jangan menimpa handoff task lain.

## Isi

Gunakan template `templates/HANDOFF.md`. Contoh lengkap ada di `templates/HANDOFF_EXAMPLE.md`.

Minimal memuat:

- Status.
- Ringkasan.
- File yang berubah.
- Bukti verifikasi.
- Verifikasi manual.
- Risiko dan bagian yang belum diuji.
- Next task.

## Aturan

- Tulis handoff meskipun task diblokir.
- Jangan menyembunyikan test yang gagal.
- Jangan menyalin seluruh log; ringkas dan tunjuk perintahnya.
- Perbarui status di file task dan `tasks/README.md`.
- Jika ada keputusan baru, perbarui `docs/05-decisions-and-risks.md`.

