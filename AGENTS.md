# AGENTS.md — Pino

Dokumen ini adalah kontrak kerja untuk semua agent dan developer yang mengerjakan Pino. Baca file ini sebelum menyentuh kode. Dokumen produk ada di `docs/`; dokumen ini mengatur **cara bekerja**, bukan mengganti requirement.

## 1. Ringkasan proyek

Pino adalah aplikasi piano desktop native berbasis Rust. MVP menampilkan 14 nada natural C4–B5, memakai sample piano, dan harus terasa responsif. Rilis pertama ditargetkan untuk Windows. Android/APK dan website bukan bagian MVP pertama.

Arsitektur lengkap ada di `docs/03-technical-architecture.md`. Spesifikasi audio ada di `docs/06-audio-deep-dive.md`.

## 2. Sumber kebenaran

Gunakan urutan ini saat ada konflik:

1. `AGENTS.md` untuk aturan kerja.
2. `docs/02-functional-requirements.md` untuk perilaku yang dapat diuji.
3. `docs/01-product-requirements.md` untuk ruang lingkup dan prioritas.
4. `docs/03-technical-architecture.md` dan `docs/06-audio-deep-dive.md` untuk keputusan teknis.
5. `docs/05-decisions-and-risks.md` untuk keputusan terbuka.
6. `tasks/` untuk paket kerja yang sedang dikerjakan.

Jika requirement bertentangan, jangan memilih sendiri. Catat konflik di handoff dan pilih default paling konservatif yang tidak merusak audio.

## 3. Prinsip yang tidak boleh dilanggar

### Produk

- MVP hanya 14 nada natural C4–B5. Jangan menambahkan tuts hitam ke UI MVP.
- Sample chromatic C4–B5 tetap disiapkan untuk MVP 2, tetapi tidak ditampilkan.
- Tidak ada login, cloud, rekaman, sequencer, atau marketplace pada MVP.
- UI MVP berbahasa Indonesia.
- Aplikasi harus dapat dimainkan offline.

### Audio

- Audio callback harus realtime-safe: tanpa alokasi heap, tanpa lock, tanpa file I/O, tanpa logging sinkron, dan tanpa decode.
- Semua perubahan gain harus memakai ramp atau smoothing.
- Jangan memotong voice secara instan. Gunakan fade 5–10 ms.
- Jangan mengubah sample rate atau merestart stream saat note set berubah.
- Jangan memakai `unwrap()` pada jalur runtime yang dapat gagal karena input pengguna atau device.
- Jangan menambah dependensi audio baru tanpa mencatat alasannya di `docs/05-decisions-and-risks.md`.

### Arsitektur

- Engine audio tidak boleh bergantung pada egui, cpal, atau OS API.
- UI hanya mengirim event kecil ke audio; UI tidak memegang state internal voice.
- Semua pitch memakai MIDI note number; nama nada adalah fungsi turunan.
- Data persisten memakai `schema_version` dan penulisan atomik.
- Kegagalan audio tidak boleh mematikan UI.

## 4. Struktur kerja

Gunakan alur berikut untuk setiap task:

1. Pilih satu task dari `tasks/README.md`.
2. Baca hanya file yang tercantum di bagian **Konteks wajib** task tersebut.
3. Tulis rencana 3–7 langkah sebelum mengubah kode.
4. Implementasikan perubahan sekecil mungkin.
5. Jalankan verifikasi yang diminta task.
6. Tulis handoff ke `handoffs/<TASK-ID>.md` dengan hasil, bukti, dan risiko.
7. Perbarui status task di file task dan `tasks/README.md`.

Jangan mengerjakan dua task yang tidak berhubungan dalam satu sesi.

## 5. Aturan konteks

- Maksimal 10 file dibaca untuk satu task. Jika lebih, pecah task.
- Jangan membaca `target/`, `build/`, file sample biner, log panjang, atau seluruh dokumen planning.
- Untuk task audio, baca `pino-audio` dan fixture; jangan membaca seluruh UI.
- Untuk task UI, baca `pino-ui` dan kontrak state; jangan membaca implementasi cpal.
- Jika file melebihi 800 baris, pecah sebelum menambah fitur.
- Jangan menempelkan seluruh dokumen ke prompt subagent. Gunakan template di `templates/TASK_ASSIGNMENT.md`.

## 6. Batas perubahan per task

- Satu task = satu tujuan yang dapat diverifikasi.
- Maksimal 3 modul utama berubah.
- Perubahan di atas 600 baris logika harus dipecah.
- Jangan refactor lintas domain tanpa task terpisah.
- Jangan mengubah dokumen `docs/01`–`docs/09` kecuali task secara eksplisit meminta pembaruan dokumen.
- Keputusan baru selalu dicatat di `docs/05-decisions-and-risks.md`.

## 7. Perintah verifikasi

Perintah berikut menjadi baseline setelah workspace Rust tersedia:

~~~powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p pino-app
~~~

Untuk task yang belum memiliki semua crate:

~~~powershell
cargo test -p pino-core
cargo test -p pino-audio
cargo test -p pino-storage
~~~

Aturan:

- Jangan melaporkan task selesai jika test yang relevan gagal.
- Jika test membutuhkan perangkat audio dan perangkat tidak tersedia, gunakan offline render test dan tandai verifikasi manual.
- Jangan menonaktifkan test agar build hijau.
- Jangan menambahkan `#[ignore]` tanpa alasan dan tiket tindak lanjut.

## 8. Aturan audio realtime

Sebelum mengubah jalur callback, jawab pertanyaan ini:

1. Apakah ada alokasi heap?
2. Apakah ada `Mutex`, `RwLock`, atau channel blocking?
3. Apakah ada pembacaan file atau decode?
4. Apakah ada logging sinkron?
5. Apakah ada perubahan sample rate saat stream berjalan?
6. Apakah semua gain memakai ramp?
7. Apakah voice stealing memakai fade?
8. Apakah note-off selalu sampai ke engine?

Jika salah satu jawaban berisiko, jangan merge.

## 9. Aturan dependensi

Dependensi yang disetujui untuk MVP:

| Kebutuhan | Crate |
|---|---|
| GUI | `eframe`, `egui` |
| Audio output | `cpal` |
| MIDI input | `midir` |
| WAV loading | `hound` |
| Serialization | `serde`, `serde_json` |
| Realtime queue | `rtrb` |
| Error domain | `thiserror` |
| Logging | `tracing`, `tracing-subscriber` |

Menambah crate di luar daftar ini memerlukan catatan alasan, ukuran binary, dan alternatif yang dipertimbangkan.

## 10. Definition of done

Sebuah task selesai jika:

- Acceptance criteria task terpenuhi.
- Perubahan dibatasi pada scope task.
- Format, lint, dan test relevan lulus.
- Tidak ada alokasi atau blocking baru di audio path.
- Dokumentasi diperbarui bila perilaku berubah.
- Handoff diisi dengan bukti verifikasi.
- Risiko dan bagian yang belum diuji disebutkan.

## 11. Kapan harus berhenti

Berhenti dan tulis handoff jika:

- Lisensi sample tidak jelas.
- Task membutuhkan keputusan produk yang belum ada.
- Perangkat audio target tidak tersedia untuk verifikasi manual.
- Test yang gagal menunjukkan masalah arsitektur, bukan bug lokal.
- Perubahan akan melebihi batas 600 baris atau 3 modul.
- Ada konflik requirement yang tidak dapat diselesaikan dengan dokumen.

Jangan mengarang keputusan hanya agar task terlihat selesai.

## 12. Gaya kode

- Gunakan Rust stable dan `cargo fmt`.
- Nama tipe dan fungsi dalam bahasa Inggris; komentar dan pesan pengguna dalam bahasa Indonesia bila menghadap pengguna.
- Utamakan tipe baru seperti `NoteId` daripada `u8` mentah di API publik.
- Gunakan `Result` untuk operasi yang dapat gagal.
- Pesan error pengguna harus menyebut tindakan, bukan hanya penyebab.
- Hindari `clone()` di jalur audio.
- Hindari `Arc` per voice; gunakan indeks stabil ke sample bank.

## 13. Commit dan PR

Format commit:

~~~
<tipe>(<scope>): <ringkasan>

Task: <ID task>
Verifikasi: <perintah yang lulus>
~~~

Tipe: `feat`, `fix`, `test`, `docs`, `chore`, `perf`.

Jangan menyertakan atribusi AI/agent pada pesan commit, termasuk `Co-Authored-By: Claude Code`, `Generated with [Claude Code]`, `Made with [Cursor]`, atau `Co-Authored-By: OpenAI Codex`.

Aktifkan hook lokal sekali setelah clone dengan `git config core.hooksPath .githooks`. Hook `commit-msg` akan menghapus atribusi tersebut dari pesan commit.

Jangan memakai `--no-verify` untuk melewati hook. Jika terpaksa, jelaskan alasannya di PR.

PR harus memuat:

- Tujuan dan task ID.
- Perubahan utama.
- Bukti verifikasi.
- Risiko atau batas pengujian.
- Screenshot untuk perubahan UI.

## 14. Skill proyek

Untuk pekerjaan audio, baca `.agents/skills/pino-audio/SKILL.md`. Skill ini berisi checklist realtime, struktur modul, dan jebakan yang sering terjadi.

Lokasi skill mengikuti aturan Codex: skill repositori dibaca dari `.agents/skills/<nama>/SKILL.md`; skill pribadi dari `~/.agents/skills/<nama>/SKILL.md`. Folder `skills/` tanpa titik tidak dipindai otomatis.

Jika skill baru ditambahkan saat sesi berjalan, gunakan path eksplisit sampai sesi/Codex dimulai ulang.

Untuk pembagian kerja subagent, gunakan `prompts/SUBAGENT_PROMPTS.md` dan `templates/TASK_ASSIGNMENT.md`.

## 15. Urutan eksekusi yang disarankan

1. P0: workspace, lisensi sample, spike audio.
2. P1: engine audio offline.
3. P2: keyboard dan UI.
4. P3: MIDI dan device.
5. P4: latency, error handling, packaging.
6. P6: custom note set setelah MVP stabil.

Jangan memulai UI final sebelum spike audio berhasil.

