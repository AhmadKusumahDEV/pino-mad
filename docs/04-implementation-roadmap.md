# Roadmap Implementasi — Pino

## 1. Cara memakai roadmap ini

Roadmap disusun sebagai urutan gerbang, bukan kalender. Sebuah fase selesai jika definition of done (DoD) terpenuhi dan artefaknya dapat diperiksa. Jangan memulai fase berikutnya hanya karena fase saat ini "hampir selesai".

Setiap fase dipecah menjadi paket kerja kecil. Satu paket kerja harus dapat diselesaikan oleh satu agent/developer dalam satu sesi, dengan konteks yang dibaca terbatas. Target praktis:

- 1 paket = 1 sampai 3 file sumber berubah.
- 1 paket = 1 hasil yang dapat diverifikasi.
- 1 sesi agent = maksimal 6 paket atau 35.000 token konteks.
- Tidak ada paket yang memaksa membaca seluruh repo.

Angka token adalah pagar praktis, bukan target. Jika sebuah task membutuhkan lebih dari 80.000 token konteks untuk dipahami, pecah lagi.

## 2. Ringkasan fase

| Fase | Nama | Hasil utama | Estimasi usaha | Risiko |
|---|---|---|---|---|
| P0 | Fondasi dan keputusan | Repo, CI, sample legal, spike audio | 2–4 hari | Sedang |
| P1 | Engine audio inti | Sample berbunyi, polyphony, reverb, offline test | 5–8 hari | Tinggi |
| P2 | Keyboard dan UI MVP | 14 tuts, mouse/keyboard, onboarding, settings dasar | 5–7 hari | Sedang |
| P3 | MIDI dan kontrol suara | MIDI, sustain, device picker, velocity, persistence | 4–6 hari | Sedang |
| P4 | Hardening dan rilis | Latency, packaging, error handling, signing | 5–8 hari | Tinggi |
| P5 | MVP 1.5 | Aksesibilitas, preset sound, update check | 5–10 hari | Rendah |
| P6 | MVP 2 custom note set | Editor note set, layout chromatic, impor/ekspor | 8–12 hari | Sedang |

Total MVP realistis: 3–5 minggu untuk satu developer yang berpengalaman, atau 5–8 minggu jika audio dan packaging dipelajari sambil jalan. Website tidak termasuk.

## 3. Aturan eksekusi untuk agent

Setiap agent wajib mengikuti kontrak berikut.

### Sebelum menulis kode

1. Baca hanya dokumen fase yang relevan dan file yang akan diubah.
2. Tulis rencana 3–7 langkah di deskripsi PR/commit.
3. Sebutkan acceptance criteria yang akan diverifikasi.
4. Jika menemukan keputusan produk yang belum ada, jangan mengarang; catat di 05-decisions-and-risks.md dan pilih default yang paling konservatif.

### Saat menulis kode

1. Satu PR = satu tujuan.
2. Jangan refactor lintas domain tanpa task terpisah.
3. Jangan menambah dependensi tanpa alasan dan tanpa mencatatnya.
4. Jangan mengubah kontrak audio untuk mempermudah UI.
5. Tambahkan test hanya untuk logika yang berisiko, bukan untuk setiap getter.

### Sebelum menutup task

1. Jalankan format, lint, dan test yang relevan.
2. Tulis hasil verifikasi di PR.
3. Perbarui dokumen jika perilaku berubah.
4. Serahkan daftar risiko atau hal yang belum diuji.

### Batas konteks

Gunakan aturan berikut agar agent tidak kelebihan konteks:

- Baca docs/04-implementation-roadmap.md bagian fase aktif saja, bukan seluruh dokumen.
- Baca docs/02-functional-requirements.md hanya ID FR yang disebut.
- Jangan memuat seluruh arsip log, build artifact, atau file sample.
- Untuk task UI, cukup baca pino-ui dan kontrak state; jangan baca implementasi cpal.
- Untuk task audio, cukup baca pino-audio dan test fixture; jangan baca seluruh UI.
- Jika file > 800 baris, pecah sebelum menambah fitur.

## 4. P0 — Fondasi dan keputusan

**Tujuan:** menghilangkan ketidakpastian terbesar sebelum menulis engine.

### P0.1 Validasi sample dan lisensi

Deliverable:

- Satu sample pack percobaan untuk C4, E4, G4, C5.
- Dokumen lisensi dan atribusi.
- File assets/manifest.json dengan root note, layer, durasi, dan checksum.

Verifikasi:

- Sample dapat diputar di pemutar audio biasa.
- Peak tidak clipping.
- Lisensi mengizinkan distribusi dalam aplikasi komersial.

Jika lisensi tidak jelas, hentikan dan cari alternatif. Ini gate keras.

### P0.2 Spike audio

Buat binary kecil di spikes/audio_spike yang:

- Membuka device output default dengan cpal.
- Memutar sine 440 Hz selama 1 detik.
- Mencetak sample rate, format, dan buffer.
- Mencoba 44,1 kHz dan 48 kHz.

Verifikasi:

- Berbunyi di Windows target.
- Tidak panik saat device tidak ada.
- Log menunjukkan format yang dipilih.

Spike ini dibuang setelah hasilnya dicatat. Jangan menjadikannya fondasi produksi.

### P0.3 Skeleton workspace

Deliverable:

- Cargo.toml workspace dengan crate inti.
- Binary pino-app yang membuka window kosong.
- CI yang menjalankan cargo fmt --check, cargo clippy, cargo test.
- Build matrix Windows dan Linux; macOS menyusul.

Verifikasi:

- Build release menghasilkan binary tanpa console window.
- CI hijau.
- README menjelaskan cara menjalankan.

### P0.4 Keputusan arsitektur

Catat di 05-decisions-and-risks.md:

- Target OS rilis pertama.
- Jumlah velocity layer.
- Format sample.
- Apakah touchscreen masuk MVP.
- Apakah reverb algoritmik.

### P0 DoD

- Sample legal tersedia minimal 4 nada.
- Spike audio berhasil.
- Workspace dan CI berjalan.
- Keputusan terbuka memiliki jawaban.

## 5. P1 — Engine audio inti

**Tujuan:** membuktikan bahwa suara piano dapat diputar dengan bersih sebelum UI menjadi rumit.

### P1.1 Model sample

Task:

- Definisikan Sample, SampleBank, VelocityLayer.
- Loader WAV memakai hound.
- Normalisasi dan validasi durasi.
- Unit test metadata dan sample rate.

Acceptance:

- 4 sample percobaan termuat.
- File rusak menghasilkan error domain, bukan panic.

### P1.2 Voice pool

Task:

- Implementasi 32 voice tetap.
- Note-on memilih voice kosong.
- Note-off masuk release.
- Voice stealing dengan fade 5–10 ms.

Acceptance:

- Stress test 64 note-on tanpa panic.
- Tidak ada voice aktif lebih dari kapasitas.
- Semua voice kembali ke pool setelah release.

### P1.3 Envelope dan gain

Task:

- ADSR sederhana.
- Smoothing gain.
- Velocity curve linear sebagai default.

Acceptance:

- Offline render tidak mengandung NaN/Inf.
- Tidak ada diskontinuitas di atas threshold pada impulse test.

### P1.4 Mixer dan master

Task:

- Bus stereo.
- Master gain dengan smoothing.
- Soft limiter.

Acceptance:

- 32 voice tidak menghasilkan nilai di luar [-1, 1] setelah limiter.
- Gain -60 dB benar-benar mute.

### P1.5 Reverb

Task:

- Freeverb sederhana.
- Parameter wet dan room size.
- Alokasi delay line saat startup.

Acceptance:

- Wet 0 menghasilkan bypass yang identik.
- Perubahan wet tidak menghasilkan zipper pada test ramp.

### P1.6 Audio I/O

Task:

- Buka device dengan cpal.
- Tangani format f32 dan i16.
- Start/stop stream.
- Hitung xrun.

Acceptance:

- Spike diganti dengan binary produksi yang memutar sample.
- Device hilang tidak membuat proses crash.

### P1 DoD

- Sample berbunyi dari engine produksi.
- 32 voice stabil.
- Reverb bypass benar.
- Offline test berjalan di CI tanpa device audio.
- Tidak ada alokasi di jalur callback (diverifikasi dengan review kode dan, bila memungkinkan, profiler alokasi).

## 6. P2 — Keyboard dan UI MVP

**Tujuan:** membuat produk dapat dimainkan.

### P2.1 State aplikasi dan keyboard

Task:

- Model NoteId dan Natural 14.
- State per note dengan sumber input.
- Event note-on/off terpadu.
- All-notes-off.

Acceptance:

- Natural 14 tepat 14 nada.
- Dua sumber input pada nada yang sama tidak menghasilkan stuck note.

### P2.2 Render keyboard natural

Task:

- Widget keyboard 14 tuts.
- Label nada dan label tombol.
- State hover, pressed, focus.
- Layout responsif 1024–1920 px.

Acceptance:

- Semua tuts terlihat pada 1024×640.
- Tidak ada area klik bertumpuk.
- Screenshot direview pada dua ukuran.

### P2.3 Input pointer dan keyboard komputer

Task:

- Pointer capture.
- Multi-touch bila tersedia.
- Scan code mapping.
- Abaikan auto-repeat.

Acceptance:

- Tahan klik 5 detik hanya satu note-on.
- Lepas di luar tuts tetap note-off.
- Alt-Tab memicu all-notes-off.

### P2.4 Onboarding dan layout utama

Task:

- Top bar, stage, footer.
- Kartu onboarding satu kali.
- Status audio sederhana.

Acceptance:

- Pengguna baru bisa menghasilkan bunyi tanpa membuka pengaturan.
- Onboarding tidak menghalangi keyboard.

### P2.5 Pengaturan dasar

Task:

- Master volume, reverb, label toggles.
- Panel settings.
- Auto-save debounce.

Acceptance:

- Perubahan langsung terdengar.
- Nilai bertahan setelah restart.

### P2 DoD

- Piano 14 nada dapat dimainkan penuh dengan mouse dan keyboard komputer.
- UI 60 FPS pada 1280×720.
- Pengaturan tersimpan.
- Tidak ada stuck note dalam uji 10 menit.

## 7. P3 — MIDI, sustain, dan device

**Tujuan:** melengkapi jalur input dan kontrol suara.

### P3.1 MIDI enumeration dan pemilihan

Task:

- Daftar perangkat dengan midir.
- Pilih satu perangkat.
- Simpan pilihan.
- Tampilkan status.

Acceptance:

- Perangkat MIDI umum terdeteksi.
- Tidak ada perangkat bukan error.

### P3.2 Parser MIDI

Task:

- Note on/off.
- Velocity 0 sebagai off.
- CC64 sustain.
- CC123 all notes off.
- Counter pesan tak dikenal.

Acceptance:

- Unit test untuk semua kasus.
- Tidak ada alokasi per pesan.

### P3.3 Sustain engine

Task:

- Gabungkan sustain dari Space dan MIDI.
- Tahan note-off.
- Lepas semua saat pedal naik.
- Batas keras 8 detik; sustain efektif mengikuti panjang sample.

Acceptance:

- Pedal ditekan, 10 note, lepas tuts: suara tertahan.
- Lepas pedal: semua masuk release.
- Cabut MIDI: sustain dilepas.

### P3.4 Device picker dan buffer

Task:

- Daftar output device.
- Ganti device dengan fade.
- Buffer 128/256/512.
- Fallback 512 saat xrun.

Acceptance:

- Ganti device saat idle berhasil.
- Ganti device saat note berbunyi tidak crash.
- Error device menampilkan pesan dan kembali ke sebelumnya.

### P3.5 Velocity curve dan settings lanjutan

Task:

- Soft/Linear/Hard.
- Default velocity keyboard komputer.
- Tema dan label.

Acceptance:

- Kurva monotonik.
- Velocity 1 masih terdengar.

### P3 DoD

- MIDI, sustain, device picker bekerja.
- Semua pengaturan bertahan.
- Tidak ada stuck note saat hot-plug.

## 8. P4 — Hardening dan rilis

**Tujuan:** membuat build yang layak dibagikan.

### P4.1 Pengukuran latency

Task:

- Instrumentasi timestamp note-on dan output block.
- Log p50/p95.
- Uji buffer 128/256/512.

Acceptance:

- p95 maksimal 20 ms pada perangkat baseline dengan 256 frame.
- Hasil dicatat di dokumen rilis.

### P4.2 Uji stabilitas

Task:

- Skenario 30 menit.
- Cabut device.
- Buka/tutup panel 100 kali.
- Ganti note set (nanti P6).

Acceptance:

- Tidak ada crash.
- Tidak ada stuck note.
- Memori stabil.

### P4.3 Error handling dan recovery

Task:

- Sample hilang.
- Konfigurasi rusak.
- Device hilang.
- Disk penuh saat save.

Acceptance:

- Semua kasus menghasilkan pesan yang dapat ditindaklanjuti.
- Aplikasi tetap bisa ditutup.

### P4.4 Packaging

Task:

- Installer Windows.
- Bundle asset.
- Ikon dan metadata versi.
- Code signing bila tersedia.

Acceptance:

- Instalasi bersih di mesin tanpa Rust.
- Aplikasi berjalan offline.
- Uninstall tidak meninggalkan file tak terduga selain data pengguna.

### P4.5 Rilis beta

Task:

- Changelog.
- Known issues.
- Panduan troubleshooting audio.
- Kanal umpan balik.

### P4 DoD

- Kriteria rilis MVP di PRD terpenuhi.
- Build dapat diinstal dan dimainkan di mesin bersih.

## 9. P5 — MVP 1.5

Fokus pada kenyamanan, bukan fitur besar.

### P5.1 Aksesibilitas

- Navigasi Tab penuh.
- Focus ring.
- Ukuran target sentuh.
- Kontras warna.
- Pengujian dengan keyboard saja.

### P5.2 Preset sound

- Bright, Warm, Soft dari sample yang sama.
- Perbedaan melalui filter/gain/reverb, bukan sample baru.
- A/B test manual.

### P5.3 Update check

- Pemeriksaan versi opt-in.
- Tidak ada telemetry.
- Tampilkan tautan unduhan, bukan auto-install pada tahap ini.

### P5.4 Peningkatan MIDI

- Reconnect lebih halus.
- Dukungan beberapa perangkat (satu aktif).
- Mod wheel sebagai reverb send bila diinginkan.

### P5 DoD

- Tidak ada regresi pada MVP.
- Update check dapat dimatikan.
- Aksesibilitas dasar lulus audit manual.

## 10. P6 — MVP 2 custom note set

**Tujuan:** pengguna dapat menentukan nada sendiri tanpa membongkar engine.

### P6.1 Model dan validasi note set

Task:

- NoteSet dengan BTreeSet NoteId.
- Validasi 1–24 nada dalam rentang MIDI 60–83.
- ID stabil dan timestamp.
- Unit test.

Acceptance:

- Duplikat ditolak.
- Nada di luar 60–83 ditolak.
- Natural 14 tetap built-in.

### P6.2 Storage note set

Task:

- notesets.json.
- Migrasi skema.
- Backup saat migrasi.
- CRUD.

Acceptance:

- 20 note set tersimpan dan dimuat.
- File rusak tidak menghapus data pengguna lain.

### P6.3 Editor UI

Task:

- Daftar note set.
- Editor grid chromatic.
- Pratinjau keyboard.
- Simpan, duplikasi, hapus.

Acceptance:

- Pengguna dapat membuat set 8 nada dan memainkannya.
- Perubahan belum tersimpan dapat dibatalkan.

### P6.4 Layout chromatic keyboard

Task:

- Render tuts hitam.
- Hit test yang benar.
- Slot kosong untuk nada yang tidak dipilih.
- Label.

Acceptance:

- Tidak ada tuts yang saling menutupi area klik.
- Posisi C# relatif C benar.

### P6.5 Pemetaan input dinamis

Task:

- Mapping tombol komputer ke note set aktif.
- Konflik binding ditangani.
- Reset ke default.

Acceptance:

- Mengganti note set tidak meninggalkan note aktif.
- Note di luar set diabaikan dengan aman.

### P6.6 Impor dan ekspor

Task:

- JSON maksimal 256 KB.
- Validasi skema.
- Konfirmasi sebelum menimpa.

Acceptance:

- File berbahaya atau rusak ditolak tanpa crash.
- Ekspor dapat diimpor kembali.

### P6 DoD

- Custom note set lengkap dan stabil.
- Tidak ada perubahan pada engine audio selain routing.
- Semua acceptance P6 lulus.

## 11. Urutan PR yang disarankan

| PR | Isi | Ukuran ideal |
|---|---|---|
| #1 | Workspace, CI, README | < 400 baris |
| #2 | Note model dan test | < 300 baris |
| #3 | Sample loader | < 400 baris |
| #4 | Voice pool dan test | < 500 baris |
| #5 | Envelope dan mixer | < 400 baris |
| #6 | Reverb | < 400 baris |
| #7 | cpal integration | < 400 baris |
| #8 | Keyboard widget | < 500 baris |
| #9 | Input pointer dan keyboard | < 400 baris |
| #10 | Settings persistence | < 350 baris |
| #11 | MIDI parser | < 350 baris |
| #12 | Sustain | < 250 baris |
| #13 | Device picker | < 350 baris |
| #14 | Diagnostics dan error UI | < 350 baris |
| #15 | Packaging | < 300 baris |

Jika sebuah PR melebihi 600 baris perubahan logika, pecah.

## 12. Definition of done global

Sebuah fitur dianggap selesai jika:

1. Perilaku sesuai FR terkait.
2. Ada test untuk logika berisiko.
3. Tidak ada warning clippy baru.
4. Tidak ada alokasi atau blocking baru di audio path.
5. Dokumentasi pengguna diperbarui bila perlu.
6. Diverifikasi di minimal satu OS target.
7. Risiko dan batasan dicatat.

## 13. Strategi pengujian per fase

| Fase | Test wajib |
|---|---|
| P0 | Build CI, spike audio manual |
| P1 | Offline render, unit model, stress voice |
| P2 | Widget snapshot, input state test, manual 10 menit |
| P3 | MIDI parser unit, hot-plug manual, device switch |
| P4 | 30 menit soak, latency p95, clean install |
| P5 | Audit keyboard-only, regresi MVP |
| P6 | Validasi note set, layout hit-test, impor rusak |

## 14. Pagar konteks untuk agent

Gunakan template tugas berikut saat meminta agent bekerja:

~~~
Tugas: [satu hasil]
Fase: [P0/P1/...]
Baca: docs/02-functional-requirements.md bagian [FR-ID]
Baca: file [path] dan [path]
Jangan baca: seluruh repo, build/, target/, assets sample binary
Acceptance: [2-4 kriteria]
Verifikasi: [perintah test]
Batas perubahan: [file/modul]
~~~

Aturan tambahan:

- Jangan menempelkan seluruh dokumen ke prompt.
- Jangan meminta agent "memahami seluruh proyek" sebelum task pertama.
- Untuk task audio, berikan kontrak AudioCommand dan test fixture, bukan seluruh UI.
- Untuk task UI, berikan model state dan mock snapshot, bukan engine.
- Jika agent perlu membaca lebih dari 10 file, task terlalu besar.

## 15. Risiko jadwal

| Risiko | Gejala | Tindakan |
|---|---|---|
| Sample belum legal | P0 macet | Gunakan sample domain publik sementara, jangan rilis |
| Latency tidak tercapai | Xrun pada 256 | Fallback 512, dokumentasikan, optimalkan callback |
| UI egui terasa kaku | Desain tidak sesuai | Batasi animasi, evaluasi Slint setelah MVP |
| MIDI hot-plug tidak stabil | Stuck note | All-notes-off agresif dan reconnect manual |
| Scope creep | Fitur rekaman/sequencer muncul | Tolak perubahan di luar PRD tanpa keputusan tertulis |
| Agent context overload | Agent mengulang pekerjaan | Pecah task, beri kontrak file yang sempit |

## 16. Rekomendasi eksekusi pertama

Mulai dari P0, bukan dari UI. Urutan yang paling mengurangi risiko:

1. Pastikan sample legal dan enak didengar.
2. Buktikan cpal dapat membuka device dan memutar sample.
3. Bangun engine offline yang dapat diuji tanpa speaker.
4. Baru sambungkan UI.

Jika langkah 1 atau 2 gagal, seluruh rencana produk berubah. Lebih murah menemukannya di hari pertama daripada setelah UI selesai.
