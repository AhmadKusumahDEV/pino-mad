# Quick Start — Agent

Instruksi terpendek untuk memulai pekerjaan.

## Jika baru pertama kali

1. Baca `AGENTS.md`.
2. Buka `tasks/README.md`.
3. Ambil `P0-001`.
4. Baca hanya `tasks/P0-001-bootstrap.md`.
5. Kerjakan.
6. Tulis `handoffs/P0-001.md`.
7. Jalankan verifikasi.
8. Perbarui status.

## Jika melanjutkan

1. Cek task dengan status In Progress.
2. Baca handoff terakhir.
3. Lanjutkan dari bagian yang belum selesai.

## Jika mengambil task baru

1. Pastikan dependency Done.
2. Baca task.
3. Baca konteks wajib.
4. Jangan membaca seluruh repo.
5. Kerjakan.

## Jangan

- Memulai UI sebelum audio spike.
- Menambah tuts hitam ke MVP.
- Menambah dependensi tanpa catatan.
- Menonaktifkan test.
- Menulis kode di luar scope.
- Mengambil keputusan produk sendiri.

## Perintah

~~~powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
~~~

