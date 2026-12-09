# PRD — Pino

## 1. Kontrol dokumen

| Item | Nilai |
|---|---|
| Nama produk | Pino |
| Jenis produk | Aplikasi piano desktop native |
| Versi dokumen | 1.0 |
| Status | Baseline untuk implementasi MVP |
| Pemilik | Founder/Pino |
| Target rilis MVP | Ditentukan setelah Phase 0 selesai |
| Platform MVP | Windows 10/11 untuk rilis pertama; source tetap disiapkan untuk macOS 12+ dan Linux x86_64 |
| Bahasa UI MVP | Indonesia, dengan istilah musik standar |

Dokumen ini adalah sumber kebenaran untuk **apa** yang dibangun dan **mengapa**. Detail perilaku ada di FRD. Detail teknis ada di dokumen arsitektur. Urutan eksekusi ada di roadmap.

## 2. Ringkasan eksekutif

Pino adalah aplikasi desktop ringan untuk memainkan piano dengan nada yang paling sering dibutuhkan pemula. Alih-alih menampilkan 88 tuts dan membuat pengguna tenggelam dalam pilihan, Pino menampilkan 14 nada natural dari C4 sampai B5. Pengguna bisa langsung memainkan melodi populer, latihan tangga nada C mayor, atau sekadar bereksperimen dengan suara piano yang layak.

MVP berfokus pada tiga hal: **langsung bisa dimainkan**, **respons audio terasa instan**, dan **suara piano yang menyenangkan**. Fitur akun, cloud, pembelajaran otomatis, rekaman, dan website sengaja ditunda. Setelah fondasi stabil, MVP 2 menambahkan editor **custom note set** agar pengguna dapat memilih nada lain, termasuk nada kres/mol, tanpa harus menunggu rilis besar.

## 3. Masalah dan peluang

### 3.1 Masalah pengguna

1. Piano digital dan aplikasi piano umumnya menampilkan keyboard lengkap yang membuat pemula ragu memilih nada.
2. Aplikasi piano berbasis web sering bergantung pada browser, sehingga latensi dan perilaku audio tidak konsisten.
3. Banyak aplikasi belajar piano terlalu berat: akun, langganan, kurikulum, dan banyak layar sebelum pengguna bisa menekan satu tuts.
4. Pengguna yang hanya ingin memainkan melodi sederhana tidak membutuhkan seluruh rentang 88 tuts.
5. Pengguna dengan keyboard MIDI ingin aplikasi desktop yang mengenali perangkat mereka tanpa konfigurasi rumit.

### 3.2 Peluang

Piano adalah instrumen yang akrab, tetapi antarmuka digitalnya sering terlalu ramai. Pino dapat menjadi "piano kecil yang fokus": cepat dibuka, jelas, dan menyenangkan. Pendekatan note set juga membuka jalan ke produk yang dapat disesuaikan tanpa menjadi aplikasi musik yang kompleks.

### 3.3 Diferensiasi

- Keyboard yang sengaja dibatasi, bukan karena keterbatasan teknis.
- Aplikasi desktop native dengan audio latency rendah dan perilaku offline.
- Onboarding hampir nol: buka aplikasi, tekan tuts, keluar suara.
- Custom note set sebagai fitur lanjutan yang tumbuh dari kebutuhan nyata.
- Arsitektur audio yang disiapkan untuk sample berkualitas, bukan sekadar beep sintetis.

## 4. Visi, misi, dan prinsip produk

**Visi:** membuat piano digital yang terasa seperti alat musik, bukan seperti dashboard.

**Misi MVP:** menghadirkan 14 nada piano yang enak dimainkan dengan latensi rendah di desktop, tanpa login dan tanpa setup.

Prinsip produk:

1. **Satu layar, satu tujuan.** Layar utama adalah keyboard. Pengaturan tidak boleh menghalangi permainan.
2. **Cepat lebih penting daripada lengkap.** Waktu dari membuka aplikasi sampai bunyi pertama harus di bawah dua detik pada perangkat target.
3. **Batasan yang membantu.** 14 nada dipilih karena cukup untuk banyak melodi dan tidak membingungkan.
4. **Suara adalah fitur utama.** Kualitas sample, envelope, dan gain staging tidak boleh diperlakukan sebagai detail akhir.
5. **Offline sejak awal.** Tidak ada ketergantungan server untuk fungsi inti.
6. **Bertumbuh tanpa membongkar fondasi.** Custom note set dan website adalah fase berikutnya, bukan alasan menunda MVP.

## 5. Target pengguna

### Persona utama — Pemula yang ingin langsung bermain

- Usia 15–40, memiliki laptop Windows atau Mac.
- Pernah melihat piano atau aplikasi piano, tetapi tidak membaca not balok.
- Ingin memainkan melodi sederhana, mencoba nada, atau menemani lagu.
- Tidak ingin membuat akun atau mengikuti kursus.
- Sensitif terhadap lag saat menekan tombol.

Kebutuhan: keyboard yang jelas, label nada, suara yang langsung keluar, dan rasa aman untuk mencoba.

### Persona sekunder — Pemilik keyboard MIDI

- Memiliki keyboard MIDI 25–61 tuts.
- Ingin memakai aplikasi desktop ringan sebagai sound module sederhana.
- Peduli pada velocity, sustain pedal, dan latency.

Kebutuhan: deteksi perangkat, pemetaan note-on/note-off yang benar, dukungan pedal, dan pengaturan audio device.

### Persona tersier — Kreator note set

- Ingin memilih nada tertentu untuk latihan, komposisi, atau eksperimen.
- Muncul di MVP 2.

Kebutuhan: mengaktifkan/menonaktifkan nada, memberi nama preset, menyimpan, dan memuat kembali.

## 6. Jobs to be done

| Situasi | Motivasi | Hasil yang diharapkan |
|---|---|---|
| Punya waktu luang singkat | Ingin mencoba piano tanpa belajar dulu | Aplikasi terbuka dan bunyi dalam hitungan detik |
| Sedang menulis melodi sederhana | Butuh nada C mayor sepanjang C4–B5 | Bisa memainkan dan mendengar nada dengan lancar |
| Memiliki keyboard MIDI | Ingin memakai sound piano di laptop | Perangkat terdeteksi dan velocity terasa natural |
| Ingin latihan dengan nada terbatas | Tidak ingin melihat tuts yang tidak dipakai | Note set bisa disesuaikan dan disimpan |
| Ingin suasana piano yang lebih halus | Ingin mengatur suara | Volume, reverb, dan sensitivitas bisa diubah |

## 7. Ruang lingkup rilis

### 7.1 MVP — "Piano 14 nada yang siap dimainkan"

Termasuk:

- Aplikasi desktop native. Rilis pertama ditargetkan untuk Windows; macOS dan Linux dibangun dari codebase yang sama setelah stabilitas audio terbukti.
- Keyboard 14 nada natural C4–B5, tampil sebagai satu baris tuts.
- Input klik/touch, keyboard komputer, dan MIDI opsional.
- Audio piano berbasis sample dengan polyphony minimal 32 suara.
- Velocity dari MIDI; input klik dan keyboard komputer memakai velocity tetap yang dapat dikonfigurasi.
- Sustain pedal dasar melalui tombol Space dan MIDI CC64.
- Pengaturan master volume, reverb, dan sensitivitas velocity.
- Indikator status audio dan pemilihan output device.
- Penyimpanan pengaturan lokal.
- Onboarding singkat satu kali.
- Diagnosis audio dan log lokal untuk troubleshooting.

Tidak termasuk di MVP:

- Website atau versi browser.
- Akun, cloud sync, dan berbagi preset.
- Rekaman audio/MIDI dan ekspor.
- Not balok, kurikulum, lagu bawaan, dan gameplay.
- Multi-instrument dan plugin VST/AU.
- Custom note set.
- Editor sample atau perekaman sample pengguna.
- Auto-update.

### 7.2 MVP 1.5 — "Stabil dan nyaman"

- Auto-update atau pemeriksaan versi.
- Peningkatan aksesibilitas dan navigasi keyboard penuh.
- MIDI hot-plug yang lebih halus.
- Preset sound (misalnya Bright, Warm, Soft) bila kualitas sample memungkinkan.
- Diagnostik latency yang lebih lengkap.

### 7.3 MVP 2 — "Custom note set"

- Editor note set: aktif/nonaktifkan nada, pilih rentang, pilih root/scale.
- Rentang MVP 2 dibatasi pada C4–B5 (MIDI 60–83), yaitu 24 nada chromatic yang sudah memiliki sample.
- Menyimpan, mengganti nama, menduplikasi, dan menghapus preset.
- Layout keyboard menyesuaikan note set, termasuk nada kres/mol.
- Pemetaan ulang tombol komputer.
- Validasi konflik dan batas rentang.
- Ekspor/impor preset (format JSON) sebagai fitur awal.

### 7.4 Di luar cakupan jangka pendek

- Sinkronisasi cloud dan kolaborasi real-time.
- Marketplace sample atau preset.
- Deteksi akor dan analisis musik.
- Pembelajaran berbasis not balok.
- Versi mobile native.

## 8. Definisi note set MVP

MVP memakai **Natural 14**:

- C4, D4, E4, F4, G4, A4, B4, C5, D5, E5, F5, G5, A5, B5.
- Semua nada natural, membentang dari C4 sampai B5 (hampir dua oktaf).
- Tidak ada nada kres/mol yang ditampilkan.

Alasan:

- C mayor adalah titik masuk paling umum bagi pemula.
- 14 nada cukup untuk melodi populer, latihan tangga nada, dan eksplorasi akor dasar.
- Satu baris 14 tuts masih nyaman di layar laptop.
- Menghindari keputusan visual tentang tuts hitam pada MVP.

Catatan penting: **sample chromatic tetap dipaketkan** untuk C4–B5 agar custom note set MVP 2 tidak memerlukan engine baru. Yang dibatasi adalah tampilan dan pemetaan input, bukan bank sample.

## 9. Pengalaman pengguna utama

### 9.1 First launch

1. Aplikasi terbuka dengan keyboard dan satu kartu onboarding singkat.
2. Pengguna melihat label nada dan petunjuk tombol komputer.
3. Pengguna menekan tuts atau tombol; audio langsung berbunyi.
4. Onboarding tidak muncul lagi setelah ditutup.

Target: pengguna dapat menghasilkan bunyi pertama tanpa membuka menu.

### 9.2 Bermain dengan mouse atau touch

1. Pengguna menekan tuts.
2. Tuts berubah state saat ditekan.
3. Nada berbunyi, lalu memudar saat dilepas.
4. Menekan beberapa tuts menghasilkan akor.

### 9.3 Bermain dengan keyboard komputer

- Baris bawah: Z X C V B N M untuk C4–B4.
- Baris atas: Q W E R T Y U untuk C5–B5.
- Space: sustain saat ditahan.
- Label tombol dapat disembunyikan.
- Repeat key dari sistem operasi harus diabaikan; satu keydown adalah satu note-on.

### 9.4 Bermain dengan MIDI

1. Aplikasi mendeteksi perangkat MIDI yang tersedia.
2. Pengguna memilih perangkat atau memakai perangkat pertama.
3. Note-on, note-off, velocity, dan CC64 dipetakan ke engine.
4. Jika perangkat dicabut, aplikasi menampilkan status dan tetap bisa dipakai lewat input lain.

### 9.5 Mengatur suara

Panel pengaturan samping/overlay berisi:

- Master volume.
- Reverb amount.
- Velocity curve: Soft, Linear, Hard.
- Output device dan buffer size.
- Tampilkan/sembunyikan label nada dan label tombol.
- Reset ke default.

Perubahan berlaku segera tanpa restart. Pengaturan disimpan saat aplikasi ditutup dan saat nilai berubah dengan debounce.

## 10. Kebutuhan produk yang diprioritaskan

Prioritas memakai MoSCoW.

| ID | Kebutuhan | Prioritas | Alasan |
|---|---|---|---|
| P-01 | Aplikasi desktop Windows bisa dibuka dan build macOS/Linux tetap sehat | Must | Inti produk |
| P-02 | Keyboard 14 nada C4–B5 | Must | Differensiasi utama |
| P-03 | Bunyi piano dari sample | Must | Kualitas suara adalah fitur utama |
| P-04 | Polyphony minimal 32 | Must | Akor dan pedal membutuhkan banyak suara |
| P-05 | Input mouse/touch dan keyboard komputer | Must | Jalur masuk tanpa perangkat tambahan |
| P-06 | Release yang halus dan tanpa klik | Must | Menentukan rasa instrumen |
| P-07 | Master volume dan reverb | Must | Kebutuhan dasar mengatur suara |
| P-08 | MIDI note-on/off dan velocity | Should | Penting untuk persona MIDI |
| P-09 | Sustain pedal | Should | Meningkatkan ekspresi piano |
| P-10 | Pemilihan output device | Should | Mengatasi masalah audio umum |
| P-11 | Penyimpanan pengaturan | Must | Menghindari setup berulang |
| P-12 | Onboarding singkat | Should | Mengurangi kebingungan awal |
| P-13 | Diagnostik dan log | Should | Mempercepat troubleshooting |
| P-14 | Custom note set | Could untuk MVP, Must untuk MVP 2 | Pertumbuhan produk |
| P-15 | Website | Won't untuk MVP | Ditunda ke fase berikutnya |

## 11. Metrik keberhasilan

### 11.1 Metrik pengalaman inti

| Metrik | Target MVP | Cara ukur |
|---|---|---|
| Cold start sampai UI interaktif | ≤ 2,0 detik p95 | Instrumentasi internal |
| Waktu note-on sampai bunyi | ≤ 20 ms p95 | Timestamp event dan audio callback |
| Audio drop-out | < 1 per 10 menit sesi normal | Counter xrun |
| Polyphony tanpa distorsi | 32 suara aktif | Stress test |
| Crash-free sessions | ≥ 99,5% | Telemetry opt-in atau laporan lokal |
| Bunyi pertama tanpa membuka menu | 100% sesi baru | Uji usability |

### 11.2 Metrik produk

- 70% pengguna baru memainkan minimal 10 nada pada sesi pertama.
- 50% pengguna yang memakai MIDI berhasil menghasilkan bunyi dalam 60 detik.
- Rata-rata sesi minimal 5 menit untuk pengguna yang kembali.
- Tidak ada keluhan blocking tentang klik/pop pada rilis awal.

Metrik ini adalah target awal, bukan janji pasar. Baseline akan diukur pada Phase 0.

## 12. Batasan dan asumsi

- Tim awal kecil; arsitektur harus bisa dikerjakan satu hingga tiga developer.
- Kualitas suara bergantung pada lisensi sample. Sample harus boleh didistribusikan dalam aplikasi.
- Target perangkat minimum: CPU dual-core 2018+, RAM 8 GB, audio output terintegrasi.
- Layar minimum 1024×640; desain utama 1280×720.
- Tidak ada koneksi internet yang dibutuhkan untuk bermain.
- Pengguna mungkin memiliki audio device dengan sample rate 44,1 kHz atau 48 kHz.
- Windows adalah target rilis pertama; macOS dan Linux mengikuti setelah stabilitas audio terbukti.
- Nama "Pino" dan aset merek belum diverifikasi untuk penggunaan komersial.

## 13. Risiko produk

| Risiko | Dampak | Mitigasi |
|---|---|---|
| Sample piano berlisensi tidak cocok untuk distribusi | Blokir rilis | Validasi lisensi di Phase 0; siapkan fallback sample domain publik |
| Latensi audio tidak konsisten di Windows | Pengalaman rusak | Default 48 kHz, buffer 128–256 frame, pemilihan device, diagnostik |
| UI terasa sempit dengan 14 tuts | Adopsi rendah | Uji layout di 1024 px; desain responsif dan mode fullscreen |
| Custom note set membengkak menjadi sequencer | Scope creep | Batasi MVP 2 pada note set, bukan playback/sequencer |
| Egui kurang ramah aksesibilitas | Sebagian pengguna tertinggal | Rencanakan audit aksesibilitas di MVP 1.5; sediakan navigasi keyboard |
| Ukuran installer besar | Adopsi turun | Kompresi asset, hanya 24 nada chromatic, 2–3 velocity layer |
| Fragmentasi Linux audio | Dukungan tidak merata | Linux sebagai target sekunder; uji PipeWire/PulseAudio |

## 14. Kriteria rilis MVP

MVP boleh dirilis jika:

1. Semua kebutuhan Must lulus acceptance criteria di FRD.
2. Build Windows teruji di minimal tiga konfigurasi audio.
3. Tidak ada crash pada 30 menit pemakaian berulang.
4. Tidak ada klik/pop yang terdengar pada note-on, note-off, atau voice stealing dalam uji manual.
5. Latensi p95 memenuhi target pada perangkat uji baseline.
6. Semua sample memiliki dokumentasi lisensi dan atribusi.
7. Pengaturan bertahan setelah restart.
8. Aplikasi bisa dimainkan offline setelah instalasi.
9. Log tidak memuat data pribadi pengguna.
10. Ada mekanisme rollback ke build sebelumnya.

## 15. Keputusan yang masih terbuka

| ID | Pertanyaan | Dampak | Pemilik | Target keputusan |
|---|---|---|---|---|
| O-01 | Apakah rilis pertama hanya Windows? | Mengurangi risiko audio dan signing | Founder | Sebelum Phase 1 |
| O-02 | Sample pack final mana yang dipakai? | Kualitas, ukuran, lisensi | Founder + audio engineer | Phase 0 |
| O-03 | Apakah reverb memakai IR atau algoritmik? | Ukuran asset dan CPU | Engineering | Phase 1 |
| O-04 | Apakah touchscreen menjadi target resmi? | Prioritas pengujian | Product | Phase 2 |
| O-05 | Apakah nama Pino tersedia secara komersial? | Merek | Founder | Sebelum beta |
| O-06 | Apakah telemetry opt-in diperlukan? | Privasi dan metrik | Founder | Sebelum beta |
| O-07 | Apakah Android/APK masuk roadmap awal? | Menentukan backend audio dan UI; default desktop dulu | Founder | Sebelum P1 |

## 16. Glosarium

- **Note set:** kumpulan nada yang ditampilkan dan dapat dimainkan pada satu waktu.
- **Voice:** satu instance pemutaran sample yang sedang aktif.
- **Polyphony:** jumlah voice yang dapat berbunyi bersamaan.
- **Velocity:** kekuatan tekan yang memengaruhi volume/timbre.
- **Sample:** rekaman audio satu nada piano.
- **Velocity layer:** kelompok sample untuk rentang kekuatan tekan tertentu.
- **Release:** bagian suara setelah tuts dilepas.
- **Sustain:** menahan suara setelah tuts dilepas, biasanya lewat pedal.
- **Xrun:** kegagalan audio callback memenuhi tenggat, menyebabkan drop-out.
- **Realtime-safe:** tidak melakukan alokasi memori, lock, atau operasi blocking di audio thread.
