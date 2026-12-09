# Agent Handbook — Pino

Ringkasan operasional untuk agent baru. Baca ini setelah AGENTS.md.

## 1. Mulai dari mana

1. Buka tasks/README.md.
2. Pilih task berstatus Todo dengan dependency Done.
3. Buka file task.
4. Baca hanya konteks wajib.
5. Kerjakan.
6. Isi handoff.
7. Perbarui status.

## 2. Jika tidak yakin

- Jangan mengarang requirement.
- Tulis pertanyaan di handoff.
- Pilih default paling konservatif.
- Jangan mengubah audio engine untuk menyiasati UI.

## 3. Jika task terlalu besar

Pecah menjadi:

- Model.
- Implementasi.
- Integrasi.
- Test.

Setiap bagian harus punya acceptance sendiri.

## 4. Jika test gagal

- Baca error.
- Tentukan apakah bug lokal atau arsitektur.
- Jangan menonaktifkan test.
- Jika arsitektur, berhenti dan tulis handoff.

## 5. Jika menemukan bug di luar scope

- Catat di handoff.
- Jangan perbaiki diam-diam.
- Buat task baru jika perlu.

## 6. Jika butuh sample

- Jangan mengunduh sample tanpa lisensi.
- Gunakan test tone untuk sementara.
- Catat kebutuhan di blocked task.

## 7. Jika butuh keputusan produk

- Cek docs/01 dan docs/05.
- Jika belum ada, catat sebagai keputusan terbuka.
- Jangan menambahkan fitur.

## 8. Definisi selesai

- Acceptance terpenuhi.
- Test lulus.
- Handoff lengkap.
- Status task diperbarui.
- Tidak ada scope creep.

## 9. Format komunikasi

Gunakan bahasa yang jelas dan langsung. Sebutkan:

- Apa yang berubah.
- Mengapa.
- Bagaimana diverifikasi.
- Apa yang belum diuji.

