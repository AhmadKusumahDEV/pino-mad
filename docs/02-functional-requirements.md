# FRD — Pino

## 1. Tujuan dan cara membaca dokumen

Dokumen ini menerjemahkan PRD menjadi perilaku yang dapat diimplementasikan dan diuji. Setiap kebutuhan punya ID stabil, prioritas, fase, dan acceptance criteria. Gunakan ID ini di issue, commit, test, dan changelog.

Konvensi:

- **Must** wajib untuk MVP.
- **Should** penting, boleh ditunda hanya dengan keputusan tertulis.
- **Could** opsional bila waktu memungkinkan.
- **Fase** mengacu pada roadmap: P0 fondasi, P1 audio, P2 UI/input, P3 MIDI/pengaturan, P4 hardening/rilis, P5 MVP 1.5, P6 MVP 2.
- "Harus" berarti acceptance criteria yang dapat diverifikasi.
- Semua waktu respons diukur pada perangkat baseline yang ditetapkan di Phase 0.

## 2. Ruang lingkup fungsional

Ada enam domain:

1. **Shell aplikasi:** startup, window, lifecycle, navigasi.
2. **Keyboard:** tampilan 14 nada, state visual, klik/touch.
3. **Input:** keyboard komputer, MIDI, sustain.
4. **Audio:** sample playback, mixing, reverb, device management.
5. **Pengaturan dan penyimpanan:** preferensi, preset, migrasi.
6. **Diagnostik dan pemulihan:** status, log, error, laporan.

MVP 2 menambahkan domain **note set editor**. Domain ini tidak boleh mengubah kontrak audio inti; ia hanya mengubah daftar note yang dipetakan ke engine.

## 3. Peta layar dan navigasi

### 3.1 Layar utama

Tata letak dari atas ke bawah:

1. **Top bar** setinggi 48–56 px:
   - Logo/nama Pino.
   - Indikator audio: "Audio siap", "Memuat", atau "Masalah audio".
   - Tombol Pengaturan.
   - Tombol bantuan singkat.
2. **Stage** yang mengisi sisa tinggi:
   - Keyboard di bagian bawah-tengah.
   - Area suasana/background yang tenang.
   - Kartu onboarding pada kunjungan pertama.
3. **Footer tipis**, opsional:
   - Petunjuk "Tekan tuts atau gunakan keyboard komputer".
   - Indikator MIDI bila terhubung.

Keyboard mengambil minimal 35% tinggi layar pada window normal, dan minimal 220 px. Tidak ada scroll horizontal pada 1024 px untuk 14 tuts.

### 3.2 Panel pengaturan

Panel muncul sebagai sheet dari kanan pada desktop lebar, atau overlay penuh pada window sempit. Panel menutup dengan tombol X, Escape, atau klik di luar. Fokus keyboard kembali ke stage setelah panel ditutup.

Isi panel dikelompokkan:

- **Suara:** master volume, reverb, velocity curve.
- **Audio:** output device, sample rate (read-only), buffer size, status latency.
- **Tampilan:** label nada, label tombol, tema terang/gelap.
- **MIDI:** perangkat, status, tombol refresh.
- **Tentang:** versi, lisensi sample, reset pengaturan.

### 3.3 Onboarding

Kartu onboarding berisi tiga poin:

1. "Mainkan 14 nada favorit dengan klik atau keyboard."
2. "Z–M untuk oktaf bawah, Q–U untuk oktaf atas."
3. "Hubungkan keyboard MIDI kapan saja."

Tombol: "Mulai bermain". Kartu tidak boleh menghalangi seluruh keyboard. Onboarding ditandai selesai saat tombol ditekan, Escape ditekan, atau nada pertama dimainkan.

## 4. Model data dan state

### 4.1 Entitas inti

| Entitas | Field minimum | Catatan |
|---|---|---|
| NoteId | MIDI number 0–127 | Sumber kebenaran pitch |
| NoteDescriptor | id, name, octave, is_black, keyboard_binding | Diturunkan dari NoteId |
| NoteSet | id, name, notes[], built_in | Natural 14 adalah built-in |
| NoteRuntime | note_id, visual_state, pressed_by[] | Ephemeral, tidak disimpan |
| Voice | note_id, sample_id, velocity, age, gain | Dikelola audio thread |
| Settings | volume, reverb, velocity_curve, device, buffer, labels, theme | Persisted |
| MidiDevice | id, name, connected | Ephemeral |
| AudioStatus | state, sample_rate, buffer_frames, xruns | Ephemeral |

### 4.2 State keyboard

Setiap nada berada di salah satu state:

- **Idle:** tidak ditekan.
- **Pressed:** minimal satu sumber input aktif.
- **Sustained:** tuts dilepas, tetapi sustain masih menahan suara.
- **Disabled:** tidak ada dalam note set aktif (MVP 2).

Aturan:

- State visual Pressed ditentukan oleh himpunan sumber input, bukan counter tunggal.
- Jika mouse dan MIDI menekan nada yang sama, nada tetap pressed sampai keduanya melepas.
- Sumber input memakai key unik: mouse:pointer_id, key:scan_code, midi:device_id:channel.
- Sustained hanya memengaruhi audio, bukan tampilan tuts; tuts kembali ke Idle saat dilepas, kecuali desain memutuskan indikator pedal terpisah.
- Note-on ganda untuk sumber yang sama diabaikan kecuali didahului note-off.

### 4.3 State aplikasi

Starting -> InitializingAudio -> Ready. Dari InitializingAudio dapat menuju AudioUnavailable. Dari Ready dapat menuju SettingsOpen. Keduanya dapat kembali ke Ready.

Aturan:

- UI boleh tampil sebelum audio siap.
- Tombol keyboard dapat ditekan saat audio belum siap; event terakhir disimpan maksimal 500 ms, lalu dibuang.
- Jika audio gagal, aplikasi tetap bisa membuka pengaturan dan menampilkan tindakan pemulihan.

## 5. Kebutuhan shell aplikasi

### FR-APP-001 — Startup

**Prioritas:** Must · **Fase:** P0

Aplikasi harus membuka satu window utama tanpa splash screen blocking. Window muncul maksimal 1 detik setelah proses berjalan; konten interaktif maksimal 2 detik pada perangkat baseline.

Acceptance:

- Window bisa dipindah, di-resize, diminimize, dan ditutup dengan kontrol OS.
- Tidak ada console window tambahan pada build release Windows.
- Jika konfigurasi rusak, aplikasi memakai default dan menampilkan satu notifikasi non-blocking.

### FR-APP-002 — Lifecycle

**Prioritas:** Must · **Fase:** P0

Saat window ditutup:

1. Hentikan penerimaan input baru.
2. Fade out audio maksimal 15 ms untuk menghindari klik.
3. Hentikan audio stream.
4. Simpan pengaturan secara atomik.
5. Keluar dengan kode 0.

Jika penyimpanan gagal, tetap keluar dan tulis error ke log. Jangan menahan aplikasi lebih dari 2 detik.

### FR-APP-003 — Single instance

**Prioritas:** Could · **Fase:** P4

Membuka aplikasi dua kali harus memfokuskan window yang sudah ada, bukan membuat dua audio engine. Bila implementasi lintas platform terlalu mahal, tunda ke MVP 1.5 dengan catatan.

### FR-APP-004 — Tema

**Prioritas:** Should · **Fase:** P2

Tersedia tema terang dan gelap. Default mengikuti sistem; pengguna dapat memilih. Perubahan berlaku tanpa restart.

### FR-APP-005 — Bahasa

**Prioritas:** Must · **Fase:** P2

UI MVP berbahasa Indonesia. String harus berada di katalog terpusat agar lokalisasi tidak memerlukan refactor. Istilah musik seperti velocity dan reverb boleh dipertahankan dengan penjelasan.

## 6. Kebutuhan keyboard dan interaksi pointer

### FR-KEY-001 — Render 14 nada

**Prioritas:** Must · **Fase:** P2

Keyboard harus menampilkan 14 nada Natural 14 dalam urutan pitch menaik. Setiap tuts memiliki:

- Area klik minimal 40×120 px pada window 1280×720.
- Label nada (C4, D4, dst.) yang dapat disembunyikan.
- Label tombol komputer yang dapat disembunyikan.
- State visual jelas untuk idle, hover, pressed, dan focus.

Acceptance:

- Semua 14 nada terlihat tanpa scroll pada lebar 1024 px.
- Tidak ada tuts yang saling menutupi area klik.
- Lebar tuts konsisten; tidak ada celah visual yang menyesatkan.

### FR-KEY-002 — Klik dan touch

**Prioritas:** Must · **Fase:** P2

Pointer down memicu note-on; pointer up memicu note-off. Pointer yang keluar dari tuts saat masih ditekan tetap memiliki capture sampai pointer up. Multi-touch harus menghasilkan hingga 10 nada bersamaan bila perangkat mendukung.

Acceptance:

- Menekan dan menahan tidak memicu note-on berulang.
- Menggeser pointer sambil menahan tidak memicu retrigger.
- Pointer cancel selalu mengirim note-off.
- Klik kanan dan klik tengah diabaikan.

### FR-KEY-003 — Keyboard komputer

**Prioritas:** Must · **Fase:** P2

Pemetaan default:

| Nada | Tombol |
|---|---|
| C4 | Z |
| D4 | X |
| E4 | C |
| F4 | V |
| G4 | B |
| A4 | N |
| B4 | M |
| C5 | Q |
| D5 | W |
| E5 | E |
| F5 | R |
| G5 | T |
| A5 | Y |
| B5 | U |

Aturan:

- Gunakan physical key/scan code, bukan karakter hasil layout, agar tetap bekerja pada layout non-QWERTY.
- Auto-repeat OS diabaikan.
- Jika fokus berada di slider atau input teks, tombol tidak boleh memicu nada, kecuali pengguna menekan tombol "Mainkan" untuk kembali ke mode keyboard.
- Keydown dan keyup harus seimbang; kehilangan fokus memicu all-notes-off.

### FR-KEY-004 — Fokus dan all-notes-off

**Prioritas:** Must · **Fase:** P2

Kondisi berikut harus memicu panic/all-notes-off:

- Window kehilangan fokus.
- Panel pengaturan dibuka.
- Perangkat audio berubah atau terputus.
- Pengguna menekan Escape dua kali berturut-turut dalam 1 detik.
- Aplikasi akan ditutup.

All-notes-off menghentikan semua voice dengan release cepat 20–40 ms, bukan hard stop, kecuali audio device hilang.

### FR-KEY-005 — Aksesibilitas keyboard

**Prioritas:** Should · **Fase:** P5

Semua kontrol dapat dicapai dengan Tab, diaktifkan dengan Enter/Space, dan memiliki focus ring. Saat fokus pada tuts, panah kiri/kanan memindahkan fokus tanpa memicu nada; Enter/Space memainkan nada selama ditahan.

## 7. Kebutuhan note set

### FR-NOTE-001 — Natural 14 bawaan

**Prioritas:** Must · **Fase:** P2

Natural 14 berisi MIDI 60, 62, 64, 65, 67, 69, 71, 72, 74, 76, 77, 79, 81, dan 83. Itu adalah C4, D4, E4, F4, G4, A4, B4, C5, D5, E5, F5, G5, A5, B5.

Acceptance:

- Urutan tampil menaik.
- Label oktaf benar.
- Tidak ada nada kres/mol yang dirender.
- Note set dapat di-reset ke bawaan.

### FR-NOTE-002 — Pemetaan pitch

**Prioritas:** Must · **Fase:** P2

Semua input dipetakan ke MIDI note number. Nama nada diturunkan dari note number dan tidak disimpan sebagai string yang dapat diverge. Middle C adalah C4 = MIDI 60.

### FR-NOTE-003 — Custom note set

**Prioritas:** Must untuk MVP 2 · **Fase:** P6

Pengguna dapat membuat note set dengan:

- Nama 1–40 karakter.
- Memilih nada dalam rentang MIDI 60–83 (C4–B5).
- Mengaktifkan/menonaktifkan setiap nada chromatic dalam rentang.
- Melihat pratinjau keyboard sebelum menyimpan.
- Menyimpan minimal 20 note set.
- Mengganti nama, menduplikasi, dan menghapus note set non-built-in.

Validasi:

- Minimal 1 nada dan maksimal 24 nada per set.
- Nada harus unik.
- Nama tidak boleh kosong setelah trim.
- Nama duplikat diperbolehkan, tetapi UI menampilkan peringatan.
- Menghapus note set yang sedang aktif harus meminta konfirmasi dan beralih ke Natural 14.

### FR-NOTE-004 — Layout dengan nada kres/mol

**Prioritas:** Must untuk MVP 2 · **Fase:** P6

Jika note set memuat nada kres/mol, keyboard harus merender tuts hitam dengan posisi yang benar relatif terhadap natural. Layout harus tetap dapat diklik tanpa tumpang tindih area sentuh. Bila nada natural di bawah tuts hitam tidak ada dalam set, tuts hitam tetap boleh tampil dengan jarak yang jelas.

### FR-NOTE-005 — Batas engine

**Prioritas:** Must · **Fase:** P6

Mengubah note set tidak boleh mengubah sample rate, merestart audio device, atau menghentikan note yang tidak terkait. Note yang dihapus dari set harus di-release dengan benar.

## 8. Kebutuhan MIDI

### FR-MIDI-001 — Enumerasi perangkat

**Prioritas:** Should · **Fase:** P3

Saat startup dan saat panel MIDI dibuka, aplikasi memindai perangkat input MIDI. Daftar menampilkan nama perangkat dan status koneksi. Jika tidak ada perangkat, tampilkan instruksi singkat, bukan error.

### FR-MIDI-002 — Pemilihan perangkat

**Prioritas:** Should · **Fase:** P3

Pengguna dapat memilih satu perangkat aktif. Default: perangkat pertama yang terdeteksi. Pilihan disimpan berdasarkan nama dan vendor/product ID bila tersedia. Jika perangkat tidak ditemukan saat startup, aplikasi tetap siap dan menampilkan status "MIDI tidak terhubung".

### FR-MIDI-003 — Pesan yang didukung

**Prioritas:** Should · **Fase:** P3

Wajib:

- Note On (0x90) dengan velocity 1–127.
- Note Off (0x80).
- Note On velocity 0 diperlakukan sebagai Note Off.
- Control Change 64 (sustain): ≥64 aktif, <64 nonaktif.
- Control Change 123 (all notes off).

Opsional:

- Control Change 1 (mod wheel) untuk menambah reverb send pada MVP 1.5.
- Pitch bend: diabaikan pada MVP dengan log debug.

### FR-MIDI-004 — Channel dan velocity

**Prioritas:** Should · **Fase:** P3

Semua channel 1–16 diterima. Velocity dipetakan melalui kurva yang dipilih. Velocity 1 tidak boleh menjadi senyap total; gunakan gain minimum yang terdengar. Note-on untuk nada di luar note set diabaikan dan dihitung di diagnostik.

### FR-MIDI-005 — Hot-plug

**Prioritas:** Should · **Fase:** P3

Jika perangkat terputus:

- Semua note dari perangkat itu di-release.
- Sustain dari perangkat itu dilepas.
- UI menampilkan status terputus.
- Aplikasi mencoba reconnect maksimal setiap 2 detik selama 30 detik, lalu berhenti dan menyediakan tombol refresh.

### FR-MIDI-006 — MIDI clock dan SysEx

**Prioritas:** Could · **Fase:** P5

Diabaikan pada MVP. Jangan crash atau membanjiri log saat menerima pesan tak dikenal; ratakan ke counter.

## 9. Kebutuhan audio

### FR-AUD-001 — Inisialisasi output

**Prioritas:** Must · **Fase:** P1

Aplikasi memilih output device default OS pada startup dengan urutan preferensi:

1. Perangkat yang tersimpan, jika masih tersedia.
2. Default output OS.
3. Perangkat output pertama yang mendukung format target.

Format target: 48 kHz, 2 channel, f32 internal. Jika tidak didukung, gunakan sample rate perangkat dan resample sample di load time. Buffer default 256 frame; fallback 512 frame bila xrun terdeteksi.

### FR-AUD-002 — Pemutaran sample

**Prioritas:** Must · **Fase:** P1

Note-on memilih sample berdasarkan note dan velocity layer, lalu memulai playback dari awal sample (kecuali round-robin offset yang disetujui). Sample harus memiliki:

- Attack alami dari rekaman.
- Loop untuk sustain bila sample mendukung.
- Release yang diterapkan engine.

Acceptance:

- Tidak ada gap atau klik pada awal sample.
- Dua note yang sama berturut-turut tidak memotong tail secara kasar.
- Polyphony 32 voice berjalan tanpa distorsi pada gain default.

### FR-AUD-003 — Polyphony dan voice stealing

**Prioritas:** Must · **Fase:** P1

Kapasitas minimal 32 voice. Saat kapasitas tercapai:

1. Pilih voice yang sedang release dan paling pelan.
2. Jika tidak ada, pilih voice tertua yang bukan voice paling baru.
3. Terapkan fade-out 5–10 ms sebelum mengambil alih.

Voice yang di-steal tidak boleh menghasilkan klik. Note-off pada voice yang sudah di-steal diabaikan dengan aman.

### FR-AUD-004 — Sustain

**Prioritas:** Should · **Fase:** P3

Sustain aktif menahan note-off sampai pedal dilepas. Saat pedal dilepas, semua suara yang ditahan masuk release. Dengan sample one-shot MVP, sustain efektif mengikuti panjang sample (3–4 detik); batas keras 8 detik menjaga CPU jika sample lebih panjang dipakai kelak.

Sustain dari Space dan MIDI digabung dengan logika OR; pedal dianggap aktif selama salah satu sumber aktif.

### FR-AUD-005 — Reverb

**Prioritas:** Must · **Fase:** P1

Reverb default 15–20% dengan waktu decay 1,2–1,8 detik. Rentang 0–100%. Perubahan parameter harus dihaluskan minimal 20 ms agar tidak zipper. Reverb tidak boleh menambah latency lebih dari satu buffer.

Implementasi MVP: algoritmik Freeverb/Schroeder sederhana yang realtime-safe. IR convolution ditunda sampai terbukti dibutuhkan.

### FR-AUD-006 — Master volume

**Prioritas:** Must · **Fase:** P1

Rentang -60 dB sampai 0 dB, default -6 dB. Nilai -60 diperlakukan sebagai mute. Perubahan gain dihaluskan 10–30 ms. Tidak ada clipping pada 32 voice dengan sample peak normalisasi -3 dBFS. Limiter sederhana boleh ditambahkan setelah mixer.

### FR-AUD-007 — Velocity curve

**Prioritas:** Must · **Fase:** P3

Tiga kurva:

- Soft: memampatkan velocity rendah ke atas.
- Linear: pemetaan langsung.
- Hard: menekan velocity rendah.

Input mouse/touch dan keyboard komputer memakai velocity default 0.72 (sekitar 92/127), dapat diubah 0.1–1.0.

### FR-AUD-008 — Ganti device dan buffer

**Prioritas:** Should · **Fase:** P3

Mengubah device atau buffer harus:

1. Fade out 15 ms.
2. Menghentikan stream lama.
3. Membuka stream baru.
4. Menampilkan status siap atau error.
5. Memulihkan volume dan reverb.

Jika pembukaan gagal, kembalikan ke device sebelumnya dan tampilkan error yang dapat ditindaklanjuti.

### FR-AUD-009 — Device hilang

**Prioritas:** Must · **Fase:** P4

Jika output device hilang saat bermain:

- Hentikan engine tanpa panic.
- Tampilkan banner "Perangkat audio terputus".
- Coba fallback ke default device.
- Jangan spam dialog; satu notifikasi per kejadian.

### FR-AUD-010 — Sample loading

**Prioritas:** Must · **Fase:** P1

Muat sample secara asinkron saat startup. UI tetap tampil. Nada yang belum siap diabaikan dan ditandai di diagnostik. Target seluruh bank sample termuat ≤ 500 ms pada SSD; jika lebih, tampilkan indikator loading kecil.

Sample disimpan di memori sebagai PCM f32 atau i16 yang sudah dinormalisasi. Jangan decode file terkompresi di audio callback.

## 10. Kebutuhan pengaturan dan penyimpanan

### FR-SET-001 — Lokasi data

**Prioritas:** Must · **Fase:** P0

Gunakan direktori data aplikasi standar:

- Windows: %APPDATA%\Pino.
- macOS: ~/Library/Application Support/Pino.
- Linux: XDG_DATA_HOME/pino atau ~/.local/share/pino.

Pisahkan:

- settings.json untuk preferensi.
- notesets.json untuk preset pengguna.
- logs/ untuk log rotasi.
- cache/ untuk data turunan yang boleh dihapus.

### FR-SET-002 — Skema dan versi

**Prioritas:** Must · **Fase:** P0

Semua file JSON memiliki schema_version. Penulisan memakai file sementara + rename atomik. File rusak dipindahkan ke settings.corrupt-TIMESTAMP.json, lalu default dipakai.

### FR-SET-003 — Auto-save

**Prioritas:** Must · **Fase:** P2

Perubahan pengaturan disimpan setelah 500 ms tanpa perubahan, dan saat aplikasi ditutup. Jangan menulis ke disk pada setiap frame slider.

### FR-SET-004 — Reset

**Prioritas:** Should · **Fase:** P3

"Reset pengaturan" mengembalikan volume, reverb, velocity, tema, dan device ke default. Note set pengguna tidak terhapus kecuali pengguna memilih reset semua data dan mengonfirmasi.

### FR-SET-005 — Migrasi

**Prioritas:** Must · **Fase:** P4

Jika schema_version lebih baru daripada yang didukung, aplikasi tidak menimpa file. Tampilkan peringatan dan jalankan mode read-only untuk pengaturan tersebut.

## 11. Kebutuhan onboarding dan bantuan

### FR-ONB-001 — Onboarding satu kali

**Prioritas:** Should · **Fase:** P2

Tampilkan hingga pengguna menutup atau memainkan note pertama. Simpan flag onboarding_completed. Tombol "Tampilkan lagi" tersedia di bantuan.

### FR-ONB-002 — Bantuan input

**Prioritas:** Should · **Fase:** P3

Panel bantuan berisi:

- Peta tombol.
- Cara menghubungkan MIDI.
- Arti status audio.
- Cara mengganti output device.
- Informasi versi dan lisensi sample.

## 12. Kebutuhan diagnostik dan error

### FR-DIA-001 — Status audio

**Prioritas:** Must · **Fase:** P1

Status yang terlihat:

- **Siap:** stream berjalan.
- **Memuat:** sample/stream belum siap.
- **Terbatas:** buffer fallback atau sample rate berbeda.
- **Error:** stream gagal; sertakan tombol "Coba lagi" dan "Buka pengaturan".

Status tidak boleh berkedip saat transisi normal.

### FR-DIA-002 — Log

**Prioritas:** Should · **Fase:** P3

Log rotasi harian, maksimal 5 file × 2 MB. Level default Info; Debug dapat diaktifkan lewat flag atau menu tersembunyi. Jangan catat path pengguna lengkap atau data perangkat yang tidak perlu.

### FR-DIA-003 — Laporan diagnostik

**Prioritas:** Could · **Fase:** P4

Tombol "Salin info diagnostik" menghasilkan teks:

- Versi aplikasi dan OS.
- Backend audio, device, sample rate, buffer.
- Jumlah xrun dan voice drop.
- Status MIDI tanpa nomor seri.

Pengguna dapat menyalinnya secara manual. Tidak ada pengiriman otomatis pada MVP.

### FR-DIA-004 — Graceful degradation

**Prioritas:** Must · **Fase:** P4

Kegagalan berikut tidak boleh menutup aplikasi:

- Sample gagal dimuat: nada terkait dibisukan, status ditampilkan.
- Reverb gagal: bypass reverb.
- MIDI gagal: nonaktifkan MIDI.
- Penyimpanan gagal: tampilkan peringatan, lanjutkan sesi.
- Audio device gagal: UI tetap hidup dengan panduan.

## 13. Kebutuhan performa dan kualitas

### FR-PERF-001 — Respons input

**Prioritas:** Must · **Fase:** P4

Pada perangkat baseline, p95 dari timestamp input ke sample pertama yang keluar ≤ 20 ms dengan buffer 256 frame pada 48 kHz. Ukur dengan loopback atau timestamp engine, bukan persepsi.

### FR-PERF-002 — Frame rate

**Prioritas:** Should · **Fase:** P4

UI mempertahankan 60 FPS pada 1280×720 dengan 32 voice aktif. Tidak ada alokasi heap per frame di jalur render yang panas.

### FR-PERF-003 — Memori

**Prioritas:** Should · **Fase:** P4

Penggunaan RAM idle ≤ 150 MB di luar cache OS. Bank sample 24 nada × 2 layer × 3 detik stereo f32 sekitar 55 MB; dengan 3 layer sekitar 83 MB. Simpan sample sebagai i16 di disk dan decode ke f32 sekali saat load. Target realistis: ≤ 150 MB untuk aplikasi plus bank sample 2 layer.

### FR-PERF-004 — Ukuran instalasi

**Prioritas:** Should · **Fase:** P4

Installer Windows ≤ 120 MB. Jika melebihi, evaluasi kompresi/asset dan dokumentasikan.

## 14. Keamanan dan privasi

- Tidak ada network call pada MVP kecuali pemeriksaan update yang dinonaktifkan secara default sampai MVP 1.5.
- Tidak ada telemetry otomatis.
- File pengguna disimpan lokal.
- Log tidak memuat konten yang dimainkan.
- Impor note set MVP 2 harus memvalidasi ukuran file (≤ 256 KB), skema, dan batas nilai.
- Jangan mengeksekusi path atau perintah dari file preset.

## 15. Matriks acceptance per fase

| Fase | Acceptance utama |
|---|---|
| P0 | Aplikasi kosong bisa dibuka di Windows, konfigurasi tersimpan, CI build Windows dan Linux |
| P1 | Sine/sample test berbunyi, polyphony 32, tanpa klik saat stress |
| P2 | 14 tuts tampil dan bisa dimainkan dengan mouse dan keyboard |
| P3 | MIDI, sustain, device picker, pengaturan tersimpan |
| P4 | Latency target, error handling, packaging, uji 30 menit |
| P5 | Aksesibilitas, preset sound, update check opsional |
| P6 | Custom note set lengkap dengan validasi dan migrasi |

## 16. Traceability ringkas

| PRD | FR |
|---|---|
| P-01 | FR-APP-001, FR-APP-002 |
| P-02 | FR-KEY-001, FR-NOTE-001 |
| P-03 | FR-AUD-001, FR-AUD-002, FR-AUD-010 |
| P-04 | FR-AUD-003 |
| P-05 | FR-KEY-002, FR-KEY-003 |
| P-06 | FR-AUD-002, FR-AUD-003, FR-KEY-004 |
| P-07 | FR-AUD-005, FR-AUD-006 |
| P-08 | FR-MIDI-001..004 |
| P-09 | FR-AUD-004 |
| P-10 | FR-AUD-008 |
| P-11 | FR-SET-001..003 |
| P-12 | FR-ONB-001 |
| P-13 | FR-DIA-001..003 |
| P-14 | FR-NOTE-003..005 |
| P-15 | Ditunda, tidak ada FR MVP |

## 17. Pertanyaan implementasi yang harus diputuskan di Phase 0

1. Sample pack final dan lisensinya.
2. Jumlah velocity layer (2 atau 3) dan durasi maksimum sample.
3. Apakah rilis pertama hanya Windows.
4. Apakah touchscreen diuji pada MVP.
5. Apakah note-off memakai sample release terpisah atau envelope.
6. Format installer dan mekanisme signing.
