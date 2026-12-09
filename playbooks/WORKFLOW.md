# Workflow Agent — Pino

Panduan alur kerja dari memilih task sampai handoff.

## 1. Siklus satu task

~~~text
Pilih task
   ↓
Cek dependency
   ↓
Baca konteks wajib
   ↓
Tulis rencana
   ↓
Implementasi
   ↓
Verifikasi
   ↓
Handoff
   ↓
Update status
~~~

## 2. Sebelum mulai

- Pastikan dependency Done.
- Pastikan task tidak sedang In Progress.
- Baca scope file.
- Siapkan perintah verifikasi.
- Catat baseline test jika ada.

## 3. Saat implementasi

- Ubah file sesuai scope.
- Jangan memperbaiki hal di luar scope tanpa mencatat.
- Jalankan test setelah perubahan kecil.
- Jangan menonaktifkan test.
- Jangan menambah dependensi tanpa catatan.

## 4. Setelah implementasi

- Jalankan format, clippy, dan test.
- Lakukan verifikasi manual yang diminta.
- Tulis handoff.
- Perbarui status task.
- Perbarui tasks/README.md.

## 5. Jika blocked

Tulis handoff dengan:

- Penyebab.
- Bukti.
- Keputusan yang dibutuhkan.
- Task lain yang dapat dikerjakan sementara.

## 6. Jika menemukan bug lain

- Catat di handoff.
- Jangan perbaiki diam-diam.
- Buat task baru bila perlu.

## 7. Jika perlu subagent

- Gunakan satu task per subagent.
- Gunakan templates/TASK_ASSIGNMENT.md.
- Berikan maksimal 10 file.
- Minta handoff di handoffs/<ID>.md.

## 8. Jika perlu memperbarui dokumen

- Perubahan perilaku: docs/02.
- Keputusan: docs/05.
- Arsitektur: docs/03.
- Audio: docs/06.
- Roadmap: docs/04.

## 9. Review

Gunakan templates/CODE_REVIEW.md. Fokus pada risiko audio, stuck note, scope creep, dan test yang hilang.

