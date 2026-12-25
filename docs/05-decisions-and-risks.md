# Keputusan, Asumsi, dan Risiko — Pino

## 1. Cara memakai dokumen ini

Dokumen ini mencatat keputusan yang memengaruhi arsitektur atau ruang lingkup. Setiap keputusan punya status:

- **Diterima:** menjadi baseline.
- **Sementara:** dipakai sampai ada data baru.
- **Terbuka:** belum diputuskan dan dapat memblokir fase.
- **Ditolak:** dipertimbangkan dan tidak dipakai.

Jika implementasi menyimpang dari keputusan di sini, ubah dokumen terlebih dahulu. Jangan membuat keputusan arsitektur hanya di percakapan atau komentar kode.

## 2. ADR ringkas

### ADR-001 — Aplikasi desktop native, bukan website

**Status:** Diterima

**Konteks:** Pengguna meminta aplikasi yang bisa dijalankan sebagai desktop dan menghindari website pada MVP.

**Keputusan:** MVP adalah binary desktop Rust. Website ditunda ke fase berikutnya.

**Konsekuensi:** Kita bertanggung jawab atas windowing, installer, dan audio device lintas OS. Tidak ada keuntungan distribusi web pada MVP.

### ADR-002 — Rust sebagai bahasa utama

**Status:** Diterima

**Konteks:** Butuh performa audio, keamanan memori, dan distribusi binary.

**Keputusan:** Gunakan Rust stable dengan cpal, egui, dan midir.

**Konsekuensi:** Ekosistem GUI dan audio lebih kecil daripada C++/JavaScript. Tim perlu nyaman dengan ownership dan realtime constraints.

### ADR-003 — Natural 14 sebagai note set MVP

**Status:** Diterima

**Konteks:** Pengguna ingin nada yang dominan dipakai, bukan semua nada.

**Keputusan:** Tampilkan C4–B5 natural, 14 nada. Sample chromatic tetap tersedia untuk MVP 2.

**Konsekuensi:** Keyboard MVP tidak memiliki tuts hitam. Layout chromatic harus dirancang di MVP 2, bukan ditambahkan asal-asalan.

### ADR-004 — Sample piano, bukan sintesis

**Status:** Diterima

**Konteks:** Suara piano adalah fitur utama.

**Keputusan:** Gunakan sample piano berlisensi yang dipaketkan. Sintesis hanya untuk test tone.

**Konsekuensi:** Ukuran installer, lisensi, dan kualitas rekaman menjadi risiko utama.

### ADR-005 — Dua velocity layer untuk MVP

**Status:** Sementara

**Konteks:** Tiga layer lebih ekspresif, tetapi menambah ukuran dan waktu produksi.

**Keputusan:** Mulai dengan 2 layer, evaluasi setelah sample pack tersedia.

**Konsekuensi:** Transisi timbre pada velocity 79/80 mungkin terasa. Crossfade pendek atau pemilihan layer yang lebih halus perlu diuji.

### ADR-006 — Egui untuk UI MVP

**Status:** Sementara

**Konteks:** Butuh UI desktop cepat dengan satu layar.

**Keputusan:** Gunakan eframe/egui. Evaluasi Slint jika aksesibilitas atau desain menjadi penghalang.

**Konsekuensi:** Aksesibilitas dan animasi kompleks terbatas. Jangan menjanjikan pengalaman setara aplikasi native besar.

### ADR-007 — Reverb algoritmik

**Status:** Sementara

**Konteks:** IR convolution lebih realistis, tetapi lebih mahal.

**Keputusan:** Freeverb sederhana untuk MVP. IR dievaluasi di MVP 1.5.

**Konsekuensi:** Suara reverb mungkin kurang meyakinkan. Pastikan reverb tidak menutupi kualitas sample.

### ADR-008 — MIDI adalah fitur Should, bukan Must

**Status:** Diterima

**Konteks:** Persona utama belum tentu punya keyboard MIDI.

**Keputusan:** Mouse dan keyboard komputer adalah jalur utama. MIDI masuk P3.

**Konsekuensi:** MVP tetap berguna tanpa MIDI. Namun, klaim "mendukung keyboard MIDI" tidak boleh dipakai sebelum P3 selesai.

### ADR-009 — Custom note set adalah MVP 2

**Status:** Diterima

**Konteks:** Pengguna meminta custom note pada MVP berikutnya.

**Keputusan:** MVP 2 menambahkan editor note set. Engine audio tidak berubah selain routing.

**Konsekuensi:** Sample chromatic harus tersedia sejak MVP. Jika tidak, MVP 2 memerlukan asset baru dan menunda rilis.

### ADR-010 — UI berbahasa Indonesia

**Status:** Sementara

**Konteks:** Pengguna dan target awal berbahasa Indonesia.

**Keputusan:** String MVP berbahasa Indonesia, disimpan di katalog terpusat.

**Konsekuensi:** Lokalisasi Inggris membutuhkan terjemahan dan pengujian layout.

### ADR-011 — Satu pipeline CI GitHub Actions untuk desktop dan APK

**Status:** Diterima (2026-12-09)

**Konteks:** Repo `github.com/AhmadKusumahDEV/pino-mad`. Founder meminta setiap push menjalankan test, build, dan menghasilkan paket untuk desktop dan APK. ADR-001 dan docs/09 menunda Android sampai desktop stabil.

**Keputusan:** `.github/workflows/ci.yml` berisi job yang aktif sendiri ketika bagian proyeknya ada:

- `check` (Windows): `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace`. Aktif bila `Cargo.toml` ada.
- `desktop` (Windows): `cargo build --release -p pino-app`, zip portable `pino-<versi>-windows-x64.zip` (exe + `assets/`). Installer Inno Setup dibuat bila `installer/pino.iss` ada, dengan `/DAppVersion=<versi>`.
- `android` (Ubuntu): JDK 17, Android SDK, NDK 27, target Rust Android, `cargo-ndk`, lalu `./gradlew assembleDebug` di `android/`. Aktif bila `android/gradlew` ada. Kontrak: proyek Gradle bertanggung jawab memanggil `cargo ndk` untuk library JNI (Opsi B docs/09).
- `release`: pada tag `v*`, semua artefak diunggah ke GitHub Release. Tag dengan `-` (mis. `v0.1.0-beta.1`) menjadi prerelease.

Artefak setiap push disimpan 14 hari.

**Konsekuensi:** Pipeline APK sudah siap tetapi tidak membuat Android menjadi bagian MVP. O-09 tetap terbuka. APK yang dihasilkan adalah debug build; rilis Play Store butuh keystore lewat GitHub Secrets dan task terpisah. Belum ada code signing Windows.

### ADR-012 — Sample pack VCSL Grand Piano, Steinway B (menutup O-02)

**Status:** Diterima (2026-12-09, keputusan Founder)

**Konteks:** ADR-004 mensyaratkan sample piano berlisensi yang dipaketkan. Lima kandidat dibandingkan di `docs/verification/sample-license.md` (P0-003). Kriteria: lisensi tertulis yang mengizinkan redistribusi komersial di dalam aplikasi, cakupan C4–B5, minimal 2 velocity layer, dan dapat diunduh per file.

**Keputusan:** Pakai **VCSL — Grand Piano, Steinway B** ("Joachim's Piano") dari Versilian Studios, repo `github.com/sgossner/VCSL`, lisensi **CC0-1.0**. File sumber: folder `Sus` (pedal sustain, mic close), round robin `rr1`. Untuk MVP dipakai 2 dari 3 layer yang tersedia: `vl3` (layer lembut) dan `vl4` (layer keras), sesuai default ADR-005/O-03. Sample yang dipaketkan adalah salinan one-shot yang dipotong dengan fade-out (docs/06 §11); file asli tidak diubah dan checksum keduanya dicatat di `assets/manifest.json`.

**Konsekuensi:**

- Pack disampel whole-tone (C, D, E, F#, G#, A#). G4, F4, A4, B4, G5, F5, A5, B5 dan nada chromatic lain diturunkan dengan pitch ±1 semitone dari sample terdekat (R-03). Untuk spike, G4 tersedia dari F#4 (+1) dan G#4 (−1); pemilihan sumber diuji dengar.
- Ketiga layer VCSL sudah dinormalisasi oleh pembuatnya (`NORMALIZED.txt`), jadi perbedaan keras-lembut harus dibentuk lewat kurva velocity, bukan dari level rekaman. Sesuai catatan pembuat, gain file per layer tidak digeser sendiri-sendiri; pemotongan one-shot memakai gain yang sama untuk semua file.
- CC0 tidak mewajibkan atribusi, tetapi kredit "Versilian Studios — VCSL (CC0)" tetap dicantumkan di `assets/licenses/` dan layar Tentang.
- Kualitas dengar (R-08) belum dinilai; bila blind test gagal, Salamander (CC-BY-3.0, atribusi wajib) adalah cadangan.

### ADR-013 — Resampling windowed-sinc dan normalisasi peak saat load

**Status:** Diterima (2026-12-12, P1-002)

**Konteks:** Sample VCSL (ADR-012) berformat 44,1 kHz/24-bit/stereo, sedangkan engine memakai 48 kHz (docs/06 §6). docs/06 hanya mewajibkan resample sekali saat load, tanpa menentukan metode. AGENTS.md §9 tidak memuat crate resampler. Task P1-002 meminta normalisasi peak -3 dBFS saat load, sedangkan docs/03 §11 menyarankan normalisasi saat build.

**Keputusan:**

- Resampling di `pino-audio` sendiri, tanpa crate baru: windowed-sinc polyphase rasional (Blackman, 32 tap, cutoff 0,95 × Nyquist terendah, tiap fase dinormalisasi ke gain DC 1). Tabel fase dihitung dari rasio `to/gcd : from/gcd` (44,1→48 kHz = 160 fase). Hanya dipanggil di thread loader. Rate sumber dan tujuan yang didukung: 44,1/48/88,2/96 kHz. Akurasi diuji: sine 1 kHz 44,1→48 kHz, error < -60 dBFS.
- Normalisasi peak per sample ke -3 dBFS dilakukan saat load, setelah resample (overshoot filter ikut terhitung). Ini konsisten dengan ADR-012: layer VCSL sudah dinormalisasi pembuatnya, jadi kenyaringan per layer dibentuk oleh kurva velocity, bukan level file.
- Data PCM disimpan sebagai f32 stereo interleaved (mono di-upmix) di `SampleBank`, dirujuk lewat `SampleId` (indeks stabil), bukan `Arc` per sample.
- Pemetaan nada: root terdekat per layer; bila jarak seri, root lebih tinggi dipilih (pitch turun) karena transpose naik lebih rawan aliasing (docs/03 §8.2). Contoh: G4 → G#4 −1 semitone. Ini default sementara sampai uji dengar R-03/ADR-012.

**Konsekuensi:** Tidak ada dependensi audio baru. Memuat 10 sample bawaan (termasuk decode dan resample) sekitar 0,3 detik pada build release dan sekitar 4 detik pada build debug, sehingga loader wajib berjalan di thread loader, bukan di UI atau audio thread. Bila device kelak hanya 44,1 kHz, bank dimuat ulang dengan `target_rate` 44100 (P1-006/P3-003). Pemilihan sumber G4 dapat diubah tanpa mengubah format bank.

### ADR-014 — Envelope ADSR, smoothed master gain, dan soft limiter

**Status:** Diterima (2026-12-15, P1-004)

**Konteks:** docs/06 §10 menyarankan ADSR dan smoothing satu-pole; FR-AUD-006 meminta master -60..0 dB, default -6 dB, -60 = mute, perubahan dihaluskan 10–30 ms, dan limiter sederhana setelah mixer. P1-003 masih memakai release linear sementara 180 ms dan belum ada limiter.

**Keputusan:**

- Envelope ADSR (`EnvelopeConfig`): default attack 0 ms, decay 0 ms, sustain 1,0, release 260 ms — sesuai sample one-shot docs/06 §10 (gain awal 1, tidak menutupi attack sample). Segmen linear dihitung dari penghitung sampel (bukan akumulasi per sampel), sehingga akhir attack/decay/release eksak; release berakhir tepat di 0 lalu voice kembali ke pool (`EnvelopeStage::Idle`). Stealing tetap fade linear 5 ms.
- Master gain satu-pole (`SmoothedGain`) dengan konstanta waktu τ = 20 ms (rentang FR 10–30 ms), rentang dB -60..0, default -6 dB. Konversi linear `10^(dB/20)`; -60 dB atau lebih rendah menjadi target linear 0 (mute). Nilai satu-pole di-snap ke target saat selisih ≤ 1e-6, dan ke 0 saat target 0 dan nilai ≤ 1e-5, sehingga mute menghasilkan output tepat 0.
- Gain staging: voice gain maksimum dikali headroom -6 dB (`VOICE_HEADROOM`); velocity masih linear (`velocity/127`; kurva velocity tetap milik P2-001), master default -6 dB. Urutan `Engine::process`: voice ke bus dry di buffer output → master gain → limiter.
- Soft limiter: `tanh(x * drive) / tanh(drive)` dengan drive 0,5, lalu dijepit ke [-1, 1] sebagai jaminan batas; input tidak finite menjadi 0. Drive 0,5 membuat lengkung lebih landai daripada drive 1 (small-signal gain ≈ 1,08) namun tetap mengikat 32 voice.

**Konsekuensi:** Tidak ada dependensi baru; semua proses in-place tanpa alokasi/lock/I/O di jalur render. Mixer menyimpan state master dan limiter; `Engine::reset` mereset ke default -6 dB. Buffer output stereo interleaved; sisa 1 sample ganjil diabaikan.

### ADR-015 — Reverb Freeverb realtime-safe

**Status:** Diterima (2026-12-15, P1-005)

**Konteks:** docs/03 §8.7 dan docs/06 §12 meminta reverb algoritmik Freeverb dengan room_size 0,3–0,9, damping 0,2–0,8, wet 0–1 default 0,18, dan dry = 1 - 0,35 * wet. FR-AUD-005 meminta smoothing parameter minimal 20 ms, latency tidak lebih dari satu buffer, dan realtime-safe. P1-004 merangkai voice -> mixer (master + limiter) in-place.

**Keputusan:**

- Freeverb di `reverb.rs`: 8 comb filter dan 4 allpass per kanal. Tuning delay Freeverb (44,1 kHz) diskalakan ke sample rate; stereo spread 23 sample (diskalakan); feedback comb 0,7 + 0,28 * room_size; damp1 = 0,4 * damping; allpass feedback 0,5; input gain 0,015; lebar stereo tetap 1,0.
- Default: wet 0,18, room_size 0,55, damping 0,35 (docs/06 §12). Rentang dijepit: wet 0..1, room_size 0,3..0,9, damping 0,2..0,8.
- Semua parameter (wet, room, damping) dihaluskan satu-pole τ = 30 ms (FR meminta 20–50 ms), snap ke target saat selisih ≤ 1e-6. Tidak ada parameter tambahan di luar FR.
- Titik sisip di `Mixer::process`: bus dry (buffer output) -> `Reverb::process` (dry = 1 - 0,35 * wet, wet dibagi ke dua kanal) -> master gain satu-pole -> soft limiter P1-004. Hanya satu panggilan reverb yang ditambahkan sebelum master/limiter; logika master dan limiter tidak berubah.
- Semua delay line (`Vec<f32>`) dialokasikan di `Reverb::new`/`with_config`; `Reverb::process` tanpa alokasi, tanpa lock, tanpa I/O. Latency tambahan 0 sample (jalur dry langsung). `Reverb::reset` mengosongkan delay dan mengembalikan parameter ke default.
- `Mixer` kini memiliki `set_reverb_mix`, `reverb_mix`, `reverb` (tidak lagi `Copy`/`PartialEq` karena Reverb memiliki Vec). `Engine` menyediakan `set_reverb_mix(f32)` dan `reverb_mix()`; default reverb ikut default Reverb (wet 0,18).
- Test `envelope_gain_release_returns_voice_to_pool_with_zero` diubah agar memanggil `Engine::set_reverb_mix(0.0)` sebelum `note_on` dan merender cukup frame sampai smoothing wet selesai; tujuannya menguji release voice tetap berakhir nol tanpa tail reverb (scope exception tanpa mengubah acceptance P1-004).

**Konsekuensi:** Engine baru kini mengaktifkan reverb dengan wet 0,18, sehingga render mengandung tail reverb setelah voice berhenti. Tidak ada dependensi baru. Delay line dialokasikan saat `Engine::new`; kalau sample rate berubah, engine/reverb dibuat ulang di luar callback (P1-006/P3-003).

### ADR-016 — Host cpal: antrean perintah, fallback format, dan lifecycle

**Status:** Diterima (2026-12-15, P1-006)

**Konteks:** P1-006 menghubungkan `pino-audio::Engine` ke output device lewat cpal dengan trait `AudioBackend`, antrean perintah rtrb SPSC, snapshot atomik, dan aturan FR-AUD-001/FR-AUD-005/FR-AUD-006. Dokumen meminta note-off diprioritaskan saat antrean penuh dan format tak didukung menghasilkan error yang jelas.

**Keputusan:**

- Antrean perintah `rtrb::RingBuffer<AudioCommand>` kapasitas 256, dengan 32 slot dipesan untuk perintah kritis (`NoteOff`, `AllNotesOff`). Perintah biasa (`NoteOn`, `SetMasterGainDb`, `SetReverbMix`) dibuang lebih dulu bila sisa slot ≤ 32; perintah kritis hanya dibuang bila antrean benar-benar penuh. Setiap pembuangan menambah counter atomik `dropped_events`. Callback menguras maksimal 256 perintah per potongan 512 frame.
- Pemilihan format murni (`select_format`): 48 kHz stereo f32 bila ada; jika tidak, pakai sample rate device default dan pilih f32 diutamakan, kanal stereo diutamakan, dari format yang didukung (f32/i16); `SampleBank` dimuat di thread pemanggil dengan `target_rate` = sample rate terpilih (ADR-013). Format selain f32/i16 atau tanpa kandidat menghasilkan `AudioIoError::UnsupportedFormat` dengan pesan tindakan.
- Buffer 256 frame dicoba pertama; bila `build_output_stream` gagal, host mencoba 512 frame (stream dibangun ulang, bank dimuat ulang di thread pemanggil). Xrun hanya dihitung di snapshot; fallback dinamis saat xrun tetap milik P3-003.
- Kanal output: mono = rata-rata L/R; stereo = L/R; >2 kanal = L/R di kanal 0/1, sisanya nol. Konversi i16 = `clamp(-1,1) × 32767`, dibulatkan; input non-finite menjadi 0. Buffer kerja stereo (512 frame × 2 f32) dialokasikan di konstruktor stream; callback memproses potongan bila meminta lebih banyak frame.
- Snapshot lock-free (`HostSnapshot`, atomik) memuat state Stopped/Running/Error, sample rate, buffer frame, format, active voices, voice drops, dropped events, xrun, dan error callback. Error callback cpal jenis Xrun menambah counter xrun; error lain menandai state Error dan `failed` sehingga callback berikutnya mengisi output nol tanpa panic (banner/fallback device tetap P4-002).
- `CpalHost` mengimplementasikan `AudioBackend` (`start(&Path)`, `stop()`, `send_command`, `snapshot`); start memuat `SampleBank` dan membuka stream di thread pemanggil, `stop` menjatuhkan stream dan mengembalikan state Stopped. Host menyimpan nama device untuk laporan; audio thread tidak pernah ditunggu UI.
- `AllNotesOff` dijalankan di callback dengan memanggil `Engine::note_off` untuk seluruh NoteId 0–127; engine audio tidak diubah.

**Konsekuensi:** Tidak ada perubahan internal `pino-audio`. Satu crate baru `pino-audio-io` dengan cpal 0.18 dan rtrb 0.3. Demo `pino-app` memutar tangga nada natural 14 dan akor C–E–G, lalu stop. Keterbatasan: jalur i16/44,1 kHz dan error callback device hilang belum terpicu di perangkat nyata; fallback buffer dinamis menunggu P3-003.

### ADR-017 — State keyboard berbasis himpunan sumber dan kurva velocity

**Status:** Diterima (2026-12-22, P2-001)

**Konteks:** docs/02 §4.2 dan FR-KEY-002..004 meminta state pressed ditentukan oleh himpunan sumber input, bukan counter. FR-AUD-007 meminta tiga kurva velocity dengan velocity default mouse/touch dan keyboard komputer 0,72 (sekitar 92/127), dapat diatur 0,1–1,0. `tasks/FR_TRACEABILITY.md` menugaskan FR-AUD-007 ke P2-001 meskipun file task tidak menyebutkannya. Crate `pino-input` belum ada.

**Keputusan:**

- `SourceId` di `pino-input` adalah enum `Pointer(u32)`, `Keyboard(u32)`, dan `Midi { device: u16, channel: u8 }`; channel MIDI divalidasi 0–15 saat konstruksi. Semua kunci `Copy`, tanpa `String` atau `HashMap` di jalur event.
- `KeyboardState` menyimpan `[NoteSources; 128]`. Tiap nada menampung maksimal 16 sumber aktif dalam array tetap, tanpa alokasi heap per event. Press dari sumber yang sama diabaikan (auto-repeat), release dari sumber yang tidak menekan diabaikan, dan press baru saat kapasitas penuh diabaikan sehingga nada tetap pressed oleh sumber lama (tidak stuck).
- `NoteEvent::NoteOn { note, velocity }` (velocity 1–127) keluar hanya saat sumber pertama menekan; `NoteOff { note }` hanya saat sumber terakhir melepas. `all_notes_off` mengosongkan seluruh state dan menghasilkan NoteOff urut menaik menurut `NoteId` (deterministik).
- Kurva velocity murni pada input ternormalisasi 0–1: Soft = `sqrt(x)`, Linear = `x`, Hard = `x²`. Konversi ke MIDI memakai `1 + round(curved × 126)`, sehingga 0 → 1 dan 1 → 127; default 0,72 menjadi 92/127. Ini mencegah note-on senyap (FR-MIDI-004).
- `VelocityConfig` menyimpan kurva (default Linear) dan velocity tetap untuk pointer/keyboard komputer, default 0,72, dijepit ke 0,1–1,0; nilai non-finite kembali ke default.

**Konsekuensi:** `pino-input` hanya bergantung pada `pino-core`; widget keyboard (P2-002), pemetaan tombol/pointer ke nada (P2-003), parser MIDI (P3-001), dan pemanggilan engine tetap di luar crate ini. Kalibrasi kurva dengan telinga dan pemetaan scan code nyata belum diuji. Bila 16 sumber per nada kelak tidak cukup, konstanta dapat dinaikkan tanpa mengubah API publik.

### ADR-018 — Shell egui dan widget keyboard Natural 14

**Status:** Diterima (2026-12-22, P2-002)

**Konteks:** P2-002 meminta window egui pertama dengan keyboard 14 tuts, layout murni yang dapat diuji tanpa GPU, state pressed dari luar, tema gelap hangat terpusat, dan seluruh teks Indonesia terpusat. Crate `pino-ui` belum ada dan `pino-app` masih berupa demo audio tanpa UI.

**Keputusan:**

- Crate baru `pino-ui` hanya bergantung pada `pino-core` dan `eframe` 0.38.1 dengan `default-features = false` serta fitur `default_fonts`, `glow`, `x11`, `wayland`. Backend OpenGL dipilih agar lebih ringan; fitur `accesskit`, `clipboard`, `links`, `system_fonts`, `web_screen_reader`, dan `wgpu` tidak diperlukan untuk layar MVP ini. `pino-app` membuka window `Pino` 1280×720 dengan minimum 1024×640; demo audio lama dipindah ke `crates/pino-app/examples/audio_demo.rs`.
- Layout keyboard adalah fungsi murni `KeyboardLayout::from_area(Rect)` yang menghasilkan 14 `KeyLayout { note: NoteId, rect }` urut `natural_14()`, lebar sama, margin kiri-kanan 28 px, dan celah 2 px yang ikut mengurangi lebar tuts sehingga area klik tidak pernah bertumpuk. Tinggi area keyboard `max(0,35 × tinggi_window, 220 px)`. `hit_test(Pos2) -> Option<NoteId>` mengembalikan `None` di margin, celah, atau luar area.
- `KeyboardWidget::show` menerima `pressed: &BTreeSet<NoteId>` dari luar dan `KeyboardConfig { show_note_labels, show_key_labels }`, lalu mengembalikan `KeyboardOutput { events: Vec<KeyboardEvent>, hovered, focused }` tanpa memanggil audio. Untuk P2-002, klik kiri hanya memancarkan `Press`/`Release` untuk state visual; capture pointer, multi-touch, dan keyboard komputer tetap P2-003. Focus memakai widget `Sense::click()` egui yang focusable dan menggambar ring visual.
- Seluruh warna berada di `theme.rs` (`Theme::dark()`): latar hangat gelap, tuts gading dengan sudut bawah membulat, aksen amber sebagai satu warna pressed, tuts turun 3 px saat pressed, dua lapis bayangan halus, serta label nada di bawah dan label tombol komputer lebih kecil di atasnya (dapat disembunyikan lewat konfigurasi). Top bar 52 px dan footer 28 px; status audio awal `AudioStatus::NotConnected` berteks "Audio belum tersambung" dan tidak ada tombol yang belum berfungsi. Repaint hanya diminta saat event mengubah himpunan pressed.

**Konsekuensi:** Layout keyboard dapat diuji headless lewat `crates/pino-ui/tests/layout.rs`. `Cargo.lock` bertambah karena eframe/egui. `pino-app/Cargo.toml` memasang `[lints.cargo] unused_dependencies = "allow"` karena lint bawaan Cargo 1.100 menganggap `pino-audio-io` (dipakai hanya oleh example) tidak terpakai saat `cargo test --workspace` tidak ikut membangun example; clippy `--all-targets` tetap memeriksa example dan binary. Widget belum terhubung ke `pino-input` maupun host audio; verifikasi visual, resize, dan screenshot tetap manual oleh orkestrator/user.

### ADR-019 — Input pointer/keyboard, jembatan audio, dan pencarian assets

**Status:** Diterima (2026-12-22, P2-003)

**Konteks:** P2-003 menghubungkan mouse, touch, dan keyboard komputer ke state `pino-input` dan host `pino-audio-io` yang sudah ada. UI tidak boleh membeku saat sample/stream dimuat, `pino-ui` tidak boleh bergantung pada cpal, exe hasil packaging harus menemukan folder `assets/` di sebelahnya, dan review P2-002 meminta keyboard lebih tinggi (0,48), penghapusan `unused_dependencies = "allow"`, serta repaint berkala.

**Keputusan:**

- `pino-input::keymap` memakai `PhysicalKey` 14 tombol dengan diskriminan kode usage USB HID (bukan karakter layout); `PhysicalKey::note`/`note_for` memetakan Z X C V B N M ke C4–B4 dan Q W E R T Y U ke C5–B5, `PhysicalKey::scan_code`/`source` menjadi `SourceId::Keyboard`. `pino-ui` menerjemahkan `egui::Event::Key.physical_key` (bukan `key` logis), mengabaikan `repeat`, dan menolak kombinasi Ctrl/Alt/command/mac_cmd. Win/Super tidak diteruskan `egui::Modifiers` di Windows sehingga kombinasi Win umumnya sudah diambil OS; selisih ini dicatat.
- `pino-ui::input::InputController` murni menerima event sederhana (pointer down/move/up/cancel dengan id, key down/up, Escape + waktu, focus lost) dan memakai `KeyboardState` P2-001. Pointer capture menyimpan `pointer id -> note saat down` (maks 10 pointer); hanya tombol primary, move tidak retrigger, up/cancel memakai nada saat down walau di luar tuts/window, dan id touch dipetakan ke pointer id 1+n (mouse = 0). Translasi egui membuang event pointer mouse pada frame yang memuat `Event::Touch` agar pointer emulasi tidak menggandakan; touch cancel tetap memicu pointer cancel.
- All-notes-off dikirim untuk focus lost, window ditutup, dan Escape dua kali dalam ≤1 detik: state P2-001 `all_notes_off()` menghasilkan `NoteOff` urut menaik lalu diikuti `AllNotesOff`. FR-KEY-004 meminta release cepat 20–40 ms, sedangkan `Engine` tidak diubah dan memakai release default 260 ms; selisih ini tidak diklaim selesai dan dicatat di handoff. Focus lost di aplikasi dideteksi dari transisi `InputState::focused` agar tidak mengirim perintah berulang tiap frame.
- Fokus keyboard: `KeyboardWidget` memanggil `request_focus` pada tuts yang diklik kiri/touch; `keyboard_keys_allowed` mengizinkan KeyDown hanya bila `memory.focused()` kosong atau id fokus adalah salah satu id tuts piano. Widget lain (slider/input teks) memblokir note keyboard tanpa memblokir pointer atau key-up, sehingga nada tidak tersangkut.
- Audio: `pino-ui` mendefinisikan trait kecil `AudioControl { status, send(AudioMessage), stop }` dan hanya menambah dependensi `pino-input` (tetap tanpa cpal). `pino-app::audio::AppAudio` menjalankan worker thread `pino-audio` yang memuat `SampleBank` dan membuka `CpalHost` di thread tersebut; window tampil lebih dulu dengan status "Memuat". Setelah siap, worker memakai `recv_timeout(50 ms)` pada channel std: pesan NoteOn/NoteOff membangunkan worker seketika (tanpa polling input) lalu diteruskan ke `CpalHost::send_command` (antrean rtrb); timeout 50 ms hanya untuk menyegarkan snapshot error saat idle. UI membaca status tiap frame dan meminta repaint periodik 250 ms.
- Tekanan saat audio belum siap mengikuti docs/02 §4.3: pesan audio disimpan berurutan maksimal 500 ms, lalu saat berubah `Ready` hanya yang belum kedaluwarsa dikirim berurutan dan sisanya dibuang; status `Failed` membuang buffer dan tidak mengirim audio. State P2-001 tetap menggerakkan visual tuts, jadi tidak ada nada tersangkut dan kegagalan audio tidak mematikan UI. Status top bar: Loading = "Memuat", Ready = "Audio siap", Failed = "Masalah audio"; pesan tindakan (`AudioIoError` Display, error runtime, atau assets) digambar sebagai banner di atas stage agar teks panjang tetap terbaca.
- Pencarian assets lewat fungsi murni `select_manifest(exe_dir, source_root, exists)`: cek `<exe_dir>/assets/manifest.json` lebih dulu (hasil zip CI), lalu `<source_root>/assets/manifest.json` (root source development dari `CARGO_MANIFEST_DIR/../..`). Bila tidak ada, worker melaporkan `strings::ASSETS_MISSING` yang menyebut tindakan.
- Penutupan window: `close_requested` menghentikan input, mengirim all-notes-off bila audio `Ready`, mengirim `CancelClose`, menunggu fade 150 ms (≤200 ms), lalu `audio.stop()` (worker menghentikan stream dan di-join bila siap; bila masih memuat sample worker dilepas agar UI tidak tertahan), mengirim `ViewportCommand::Close`, dan keluar dengan kode 0. `Drop` tetap memanggil stop idempoten. Selisih terhadap FR-APP-002 (fade 15 ms) dan FR-KEY-004 (release 20–40 ms) dicatat.
- Review P2-002: `KEYBOARD_HEIGHT_FRACTION` diubah menjadi 0,48 dan test layout disesuaikan; `[lints.cargo] unused_dependencies = "allow"` dihapus karena `pino-audio-io` kini dipakai binary; frame pertama diperkuat dengan `clear_color` tema gelap, `request_repaint` saat start, repaint segera setelah frame pertama, dan repaint periodik 250 ms.

**Konsekuensi:** `pino-ui` bergantung pada `pino-input` (`Cargo.lock` berubah); `pino-app` menambah modul `assets`/`audio` dan menjadikan `pino-audio-io` dependensi biasa; `pino-audio` dan logika callback `pino-audio-io` tidak diubah. Verifikasi visual/audio nyata, touchscreen multi-touch, layout non-QWERTY, alt-tab, dan penutupan window dengan stream aktif tetap manual oleh orkestrator/user. Kombinasi Win di Windows tidak dapat dideteksi dari `egui::Modifiers`.

### ADR-020 — Pengaturan v1, store atomik read-only, dan autosave murni

**Status:** Diterima (2026-12-23, P2-004)

**Konteks:** P2-004 meminta penyimpanan pengaturan yang tahan file rusak (FR-SET-001..005, FR-APP-001 saat konfigurasi rusak, rentang FR-AUD-005..008). Crate `pino-storage` belum ada. docs/03 §14.1 menetapkan struktur settings v1, §14.3 menetapkan penulisan atomik, dan §16 mencontohkan fungsi `load_settings`/`save_settings` tanpa perlindungan mode read-only.

**Keputusan:**

- `pino-core::settings` mendefinisikan `Settings` v1 persis docs/03 §14.1 beserta `AudioSettings`, `MixSettings`, `InputSettings`, `UiSettings`, serta enum serde sendiri `VelocityCurve` (`soft`/`linear`/`hard`) dan `Theme` (`system`/`light`/`dark`). `pino-core` tidak bergantung pada `pino-input`; `VelocityCurve` di `pino-input` tidak dipindahkan.
- Field hilang memakai default per field; `schema_version` yang hilang dianggap 1 (selaras aturan default per field), field asing diabaikan, dan tipe salah/JSON invalid/UTF-8 invalid/kosong dianggap rusak. `schema_version` > 1 tidak diparse lebih jauh, tidak dianggap rusak, dan tidak disentuh.
- Normalisasi di `pino-core` (saat deserialize dan sebelum save): `master_db` dijepit -60..0 dB (default -6), `reverb` 0..1 (default 0,18), `computer_velocity` 0,1..1,0 (default 0,72), nilai non-finite kembali ke default, `buffer_frames` hanya 128/256/512 selain itu 256 (default 256), `sample_rate` default 48000 tanpa klip (read-only di panel). Default `output_device` dan `midi_device` null. Default diserialisasi berurutan sesuai docs/03 §14.1 dan ditulis JSON pretty + newline.
- Reset FR-SET-004 (`Settings::reset_preferences`) mengembalikan `output_device`, `midi_device`, `master_db`, `reverb`, `velocity_curve`, `computer_velocity`, dan `theme`; mempertahankan `onboarding_completed`, `active_note_set`, `show_note_labels`, `show_key_labels`, serta `buffer_frames`/`sample_rate` karena tidak disebut FR-SET-004 dan mempertahankan buffer aman untuk audio. `notesets.json` tidak disentuh.
- Crate `pino-storage` hanya bergantung pada `pino-core`, `serde_json`, `thiserror`, tanpa logging. `paths.rs` menyediakan resolver murni `resolve_data_dir(Platform, PathEnv)` yang menerima nilai env: Windows `%APPDATA%\Pino`, macOS `~/Library/Application Support/Pino`, Linux `XDG_DATA_HOME/pino` atau `~/.local/share/pino`; env wajib yang hilang/kosong menjadi `PathError` berpesan tindakan, bukan panic/folder kerja. `settings.json`, `notesets.json`, `logs/`, dan `cache/` dipisahkan.
- Penulisan mengikuti docs/03 §14.3: buat folder, tulis `settings.json.tmp` di folder yang sama, `sync_all`, rename menimpa file lama (Windows `MoveFileEx` replace), sinkronisasi direktori best-effort. Kegagalan menulis/rename membersihkan tmp dan membiarkan file lama utuh.
- `SettingsStore::open` mengklasifikasikan file: valid; hilang (default tanpa peringatan); rusak (pindah ke `settings.corrupt-<unix-millis>[-N].json` tanpa menimpa backup lama, byte asli sama, default dipakai); schema lebih baru (file tidak disentuh, default di memori, mode read-only); atau error I/O non-NotFound (`StorageError::Read`, tanpa store, tidak dianggap rusak). Jika pemindahan file rusak gagal, store masuk mode read-only sehingga save berikutnya ditolak. Store mengingat mode read-only dan `save` mengembalikan `StorageError::ReadOnly` pada schema lebih baru atau file rusak yang gagal dipindahkan; kontrak bebas `save_settings` di docs/03 §16 tidak diekspos agar perlindungan ini tidak bisa dilewati.
- `AutoSave` murni berbasis `Instant` dari pemanggil: debounce 500 ms yang diulang pada perubahan baru, tidak menyimpan saat tidak dirty, `mark_save_failed` mempertahankan status dirty dengan jeda retry 500 ms (tidak mencoba tiap frame), dan `wants_flush` untuk penyimpanan saat aplikasi ditutup. Tidak ada thread atau sleep.
- Error dan `LoadOutcome::warning_message()` berbahasa Indonesia dan menyebut tindakan.

**Konsekuensi:** Root `Cargo.toml` menambah member `crates/pino-storage`, `Cargo.lock` bertambah, dan `pino-core` menambah dependensi `serde` (pengecualian scope yang dicatat di handoff). Tidak ada crate baru di luar daftar AGENTS.md §9. `pino-app` dan `pino-ui` belum tersambung ke store (P2-005/P3-003); panel pengaturan, note set, dan migrasi antarversi tetap di luar scope. File dari schema lebih baru memakai default di memori selama sesi dan tidak dibaca sebagian. Mode read-only hanya diingat per `SettingsStore` dalam satu sesi; restart mengevaluasi ulang file. Migrasi 1→2 dan penulisan `notesets.json` belum ada.

### ADR-021 — Onboarding, status audio dengan retry, dan integrasi pengaturan

**Status:** Diterima (2026-12-23, P2-005)

**Konteks:** P2-005 meminta kartu onboarding (FR-ONB-001, docs/02 §3.3), status audio yang tidak berkedip (FR-DIA-001), tema terang/gelap (FR-APP-004), serta penyambungan `SettingsStore`/`AutoSave` ke aplikasi (FR-APP-001/002). Panel pengaturan belum ada, sehingga tidak boleh menampilkan tombol "Buka pengaturan". `pino-ui` tidak boleh bergantung pada `pino-storage` atau `pino-audio-io`.

**Keputusan:**

- `pino-ui::status` memiliki `AudioStatus` (`Loading`, `Ready`, `Limited`, `Failed(String)`), `AudioSnapshot` (state/sample_rate/buffer_frames), dan fungsi murni `status_from_snapshot`. `pino-app` memetakan `HostSnapshot`; status `Limited` hanya jika buffer 512 atau sample rate berbeda dari 48 kHz (data yang ada di snapshot, tanpa karangan); state `Stopped` menjadi `Loading`, `Error`/`error_callbacks > 0` menjadi `Failed`. `Ready` maupun `Limited` sama-sama siap menerima audio.
- Ikon status berbentuk berbeda (ring/dot/segitiga/silang), warna titik berbeda per status, dan label teks berbeda; status tidak hanya dibedakan lewat warna. `StatusStabilizer` menampilkan error dan Memuat→Siap langsung, sedangkan perubahan Siap↔Terbatas baru tampil setelah stabil 300 ms (deadline memicu repaint).
- Area atas stage hanya memuat satu elemen dengan prioritas `select_top_element`: banner error audio, lalu notifikasi pengaturan, lalu kartu onboarding. Error menampilkan pesan tindakan dan tombol "Coba lagi"; tombol "Buka pengaturan" tidak ditampilkan karena panel belum ada.
- `AudioControl::retry` memakai worker thread audio yang tetap hidup saat gagal dan menunggu perintah. Retry mengubah status `Failed→Loading` sekali (klik berulang diabaikan), menghentikan host lama sebelum membuat `CpalHost` baru di thread yang sama sehingga tidak ada dua stream hidup, dan memulai ulang worker bila channel sudah mati. UI melepas semua nada lewat `InputEvent::FocusLost`, mengirim `NoteOff/AllNotesOff`, dan membuang buffer pending.
- Kartu onboarding memakai layout murni `onboarding_layout` (maks 560×180 px, margin 16 px, terpusat di area kosong antara top bar dan keyboard). Tiga poin persis docs/02 §3.3, tombol aksen "Mulai bermain". `OnboardingState` memisahkan visibilitas dari flag tersimpan: selesai lewat tombol, Escape saat kartu tampil, atau `NoteOn` yang benar-benar dikirim ke audio (`Ready`/`Limited`); audio gagal/memuat tidak menandai selesai. Tombol "Bantuan" di top bar memanggil `show_again` tanpa mengubah flag. Tombol UI memakai `Sense::CLICK` non-fokus sehingga tuts dan Z–U tetap berbunyi; kartu berada di atas keyboard dan tidak menutupi tuts.
- `pino-ui` mendefinisikan trait kecil `SettingsControl` (`preferences`, `set_onboarding_completed`, `notice`, `dismiss_notice`, `poll`, `flush`) dan `UiPreferences`. `pino-app::settings::AppSettings` membuka `SettingsStore` saat startup; hasil rusak/schema lebih baru/gagal baca/APPDATA kosong menjadi satu notifikasi non-blocking yang bisa ditutup dan aplikasi memakai default. Mode read-only tidak membuat writer dan tidak mencoba save. Perubahan memakai `AutoSave` 500 ms; `SettingsStore::save` (termasuk fsync) dijalankan di thread `pino-settings`. Saat menutup window, flush ditunggu maksimal 1000 ms setelah fade 150 ms ditambah stop audio maksimal 150 ms (total terbatas < 2 detik). File `settings.json` tidak dibuat bila tidak ada perubahan.
- `Theme::light()` hangat dengan struktur field sama seperti `Theme::dark()`; `Theme::for_preference` memetakan sistem/terang/gelap, `egui::ThemePreference` diatur dari settings, dan mode `system` membaca `ctx.theme()` tiap frame sehingga mengikuti perubahan OS tanpa restart. Kontras teks utama/label tuts diuji ≥4,5:1 di kedua tema; tuts pressed jelas berbeda dari idle.
- Perbaikan storage: `classify` membuang UTF-8 BOM sebelum parse; nama backup dibatasi 64 percobaan dan kegagalan metadata/nama jatuh ke `CorruptNotBackedUp` read-only. Teks `AudioIoError::SampleLoad` memangkas titik akhir dari detail sebelum menggabungkan kalimat sehingga tidak muncul `..`.

**Konsekuensi:** Panel pengaturan, pemilihan device, MIDI, dan panel bantuan lengkap FR-ONB-002 belum ada; "Bantuan" baru menampilkan ulang kartu onboarding. Nilai volume/reverb/velocity/device dari settings belum diterapkan ke audio. Theme/label hanya dibaca dari file sampai panel tersedia. `pino-storage` dan teks error `pino-audio-io` disentuh sebagai pengecualian scope; `pino-audio` dan callback `pino-audio-io` tidak berubah. Verifikasi visual/audio dan screenshot tetap manual oleh orkestrator/user.

### ADR-022 — Panel pengaturan, penerapan audio saat siap, dan isolasi pointer/fokus

**Status:** Diterima (2026-12-24, P2-006)

**Konteks:** P2-006 meminta panel pengaturan dari layar untuk volume, reverb, kurva velocity, kekuatan tekan, label, dan tema (FR-APP-004, FR-KEY-003/004, FR-AUD-005/006/007, FR-SET-003/004, docs/02 §3.2). Sebelumnya settings baru dipakai untuk tema, label, dan onboarding. `pino-ui` tidak boleh bergantung pada `pino-storage`/`pino-audio-io`, engine dan callback audio tidak boleh berubah, dan `app.rs` harus tetap di bawah 800 baris.

**Keputusan:**

- `crates/pino-ui/src/settings_panel.rs` memuat layout murni `settings_panel_layout(window, top_bar)` (sheet kanan 360 px di bawah top bar; window <460 px memakai overlay penuh), `top_bar_buttons`, format nilai (`format_volume_db` dengan "Bisu" pada -60, `format_percent`), pemetaan `pino-core::VelocityCurve` ke `pino-input::VelocityCurve`, dan seluruh kontrol panel. Tombol "Pengaturan" di top bar memakai gaya yang sama dengan "Bantuan" (tinggi 30, radius 15, font 12.5) dengan border aksen 2 px saat panel aktif.
- Panel memakai layer `Order::Foreground` dengan `AreaState` yang didaftarkan manual; backdrop widget menutupi stage/footer sehingga klik tidak menembus ke keyboard, sedangkan top bar tetap dapat diklik untuk toggle. Kontrol memakai Id global stabil (`pino-settings-*`) agar dapat diuji headless. Semua gambar dan teks berasal dari `Theme` dan `strings.rs`; palet panel baru (`panel_bg`, `panel_section_bg`, `control_bg`, `control_hover_bg`, `control_active_bg`, `control_border`, `panel_border`, `panel_divider`, `scrim`) memiliki kontras teks ≥4.5:1 dan batas kontrol ≥3:1 di kedua tema. Status terpilih dibedakan oleh bentuk (titik radio/centang) dan ketebalan border, bukan hanya warna. Isi memakai `ScrollArea` dengan padding atas 14 px dan tanpa animasi/repaint saat idle.
- Reset dua langkah: klik pertama menyalakan `reset_confirm`; frame berikutnya menampilkan teks konfirmasi dan tombol "Ya, reset"/"Batal". `SettingsPanelState.scroll_to_confirm` memanggil `scroll_to_rect_animation(..., None, ScrollAnimation::none())` satu kali ke baris tombol (dengan margin 8 px) sehingga kedua tombol langsung terlihat penuh di 1280×720 dan 1024×640; setelah itu pengguna bebas menggulir. Reset memanggil `SettingsControl::reset_preferences()` (memakai `Settings::reset_preferences()`), mempertahankan label dan `onboarding_completed`, lalu app menerapkan ulang audio/tema/velocity dan AutoSave menyimpan.
- Kontrak pengaturan dipecah ke modul `contracts.rs` (`UiPreferences`, `SoundPreferences`, `SettingsControl`) dan di-re-export di `lib.rs`, sehingga API publik tidak berubah dan `app.rs` turun ke 744 baris. `SettingsControl` kini menyediakan `sound()`, `is_read_only()`, setter per field, dan `reset_preferences()`. `pino-app::AppSettings` mengimplementasikannya lewat helper `update_settings` yang menormalkan nilai, membandingkan sebelum/sesudah, dan hanya memanggil `AutoSave::notify_change` bila berubah serta tidak read-only; mode read-only tetap mengubah nilai di memori untuk sesi dan tidak menulis.
- `AudioMessage` ditambah `SetMasterGainDb(f32)` dan `SetReverbMix(f32)` (derive `PartialEq` saja, tanpa `Eq`) dan `pino-app::audio::forward_message` memetakannya ke `AudioCommand::SetMasterGainDb`/`SetReverbMix` yang sudah ada. `PinoApp` melacak `last_sent_master_db`/`last_sent_reverb`; perubahan slider hanya mengirim perintah saat nilai benar-benar berubah. Saat audio menjadi siap (startup, transisi ke `Ready`/`Limited`, atau setelah "Coba lagi"), volume dan reverb dikirim paksa sebelum buffer nada tertunda dikirim. Saat tidak siap, pelacakan direset sehingga siap berikutnya menerapkan ulang. Kurva dan kekuatan tekan diambil dari settings sejak `PinoApp::new` dan disinkronkan tiap frame ke `InputController` (`set_velocity_curve`, `set_computer_velocity`).
- Isolasi pointer: saat panel terbuka (atau pada frame penutupan), semua `PointerDown` hasil translasi dibuang sebelum `InputController`, sedangkan `PointerUp`/`PointerCancel` selalu diteruskan. Klik di luar panel menutup pada press (bukan release) dan mengecualikan rect tombol "Pengaturan", sehingga drag slider yang dilepas di luar panel tidak menutup panel. Membuka panel memanggil `InputEvent::FocusLost` (NoteOff + AllNotesOff), membersihkan pending audio, dan menghapus fokus. Setelah panel tertutup, layer ditandai tidak interaktif sehingga klik tuts berikutnya langsung bekerja.
- FR-KEY-003 tanpa tombol "Mainkan": egui 0.38 tidak memfokuskan widget saat klik mouse; setiap kontrol panel tetap memanggil `surrender_focus()` saat interaksi pointer, sehingga Z–U langsung berbunyi setelah mouse. Kontrol panel dibuat sebelum widget keyboard sehingga Tab memfokuskan kontrol panel lebih dulu; `keyboard_keys_allowed` lalu memblokir Z–U. Selama panel terbuka, fokus pada tuts piano dilepas setelah `KeyboardWidget::show` (termasuk fokus yang diminta oleh klik panel di atas tuts), sehingga Tab tetap berputar di kontrol panel dan tidak ada widget panel yang menahan fokus setelah panel ditutup (fokus dibersihkan saat buka/tutup).
- Escape: Escape polos saat panel terbuka menutup panel, menghapus fokus, dan ditandai `panel_consumed_escape` agar tidak sekaligus menutup onboarding; Escape tetap diteruskan ke `InputController` sehingga Escape kedua dalam 1 detik tetap memicu all-notes-off. Klik di luar panel/klik tombol Bantuan saat panel terbuka hanya menutup panel (aksi background ditahan). Toggle tombol "Pengaturan" menutup panel tanpa memicu close-outside karena rect tombol dikecualikan.

**Konsekuensi:** Tidak ada perubahan pada `pino-audio`, callback `pino-audio-io`, `pino-storage`, skema settings, atau CI; tidak ada crate baru. `contracts.rs` adalah modul baru di luar daftar file awal untuk memenuhi target ukuran `app.rs`. Perubahan baris logika (tanpa test, string, dan palet) melebihi pedoman 600 baris AGENTS.md §6; orkestrator menerimanya sebagai pengecualian karena panel tidak dapat dipecah menjadi task mandiri yang berguna. Kekurangan aksesibilitas yang tersisa: slider yang difokuskan lewat Tab belum bereaksi pada tombol panah (memakai mouse/drag dan klik bekerja); dicatat untuk P5-001. Pemilihan perangkat, sample rate, buffer, MIDI, tombol "Buka pengaturan" di banner error, panel bantuan lengkap, dan preset suara tetap di luar scope. Verifikasi visual, audio dengar, dan screenshot diverifikasi orkestrator/user.

### ADR-023 — Parser MIDI streaming, counter atomik, dan pelepasan massal

**Status:** Diterima (2026-12-25, P3-001)

**Konteks:** P3-001 mengubah byte MIDI mentah menjadi event internal tanpa membuka perangkat (midir tetap P3-002). FR-MIDI-003/004/006 mewajibkan note on/off semua channel, velocity 0 sebagai note off, CC64 dengan ambang 64, CC123, serta pesan tak dikenal/SysEx yang tidak membuat crash atau membanjiri log. docs/03 §13.3 menetapkan status/channel dan larangan Vec per pesan. Parser juga harus tahan buffer terpotong/rusak dan pesan berurutan dalam satu buffer.

**Keputusan:**

- `pino-input::midi::MidiParser<'a>` adalah iterator streaming atas `&[u8]` dengan `&MidiDiagnostics`; `MidiEvent` (`Copy`) membawa channel 0–15: `NoteOn { channel, note, velocity }` dengan velocity mentah 1–127, `NoteOff`, `Sustain { active }`, dan `AllNotesOff`. Note On velocity 0 diproduksi sebagai `NoteOff`; Note Off velocity diabaikan; CC64 aktif pada nilai ≥64; CC123 selalu `AllNotesOff` tanpa melihat nilai. Tidak ada alokasi heap per pesan; parser hanya menyimpan indeks, running status, dan referensi counter.
- Pesan tak didukung dilewati dengan panjang benar: poly pressure/program change/channel pressure/pitch bend/CC selain 64 dan 123; system common F1 (1 data), F2 (2 data), F3 (1 data), F4–F7 (tanpa data); realtime F8–FF satu byte yang boleh muncul di antara atau di tengah pesan dan tidak membatalkan running status; SysEx F0 sampai F7 atau akhir buffer. Setiap pesan valid yang dilewati menambah counter `ignored`; SysEx utuh dihitung 1, setiap byte realtime dihitung 1.
- Input rusak tidak panic dan selalu maju: pesan terpotong, byte data tanpa status, byte ≥0x80 di posisi data (status baru) dihitung `corrupt` dan parser sinkron ulang ke status tersebut; SysEx yang terputus oleh status non-realtime atau berakhir tanpa F7 dihitung `corrupt` (status baru tetap diproses). Tidak ada loop tak berujung atau pembacaan di luar batas.
- Running status didukung di dalam satu buffer, direset di awal setiap parser, dan dibatalkan oleh system common/SysEx sesuai MIDI spec. Running status antar-buffer sengaja tidak didukung karena midir memberi pesan utuh per callback; batas ini dicatat di handoff.
- `MidiDiagnostics` menyimpan dua counter `AtomicU64` (`ignored`, `corrupt`) dengan urutan Relaxed, penambahan saturating melalui `try_update` (tidak overflow-panic), dan dapat dibaca dari thread lain tanpa lock. Parser tidak menulis log (FR-MIDI-006). Counter bertambah saat iterator dikonsumsi, jadi pemanggil harus menghabiskan iterator.
- `VelocityCurve::map_midi(raw: u8) -> u8` memetakan velocity mentah 1–127 melalui kurva: nilai di luar rentang dijepit, Linear identitas untuk semua 1–127, Soft/Hard menerapkan kurva pada `(raw - 1) / 126` lalu menskalakan ke 1–127. Semua kurva monoton dan 127 → 127. `to_midi(normalized)` untuk mouse/keyboard tidak berubah.
- `KeyboardState::release_all_from_source(source)` (CC123 per `SourceId::Midi { device, channel }`) dan `release_all_from_device(device)` (perangkat dicabut, semua channel) memakai array tetap dan mengembalikan iterator `AllNotesOff` yang sama (NoteOff urut menaik). State langsung bersih meski iterator tidak dihabiskan; NoteOff hanya keluar untuk nada yang menjadi kosong sehingga nada yang masih ditahan sumber/device lain tetap berbunyi.

**Konsekuensi:** Tidak ada crate atau dependensi baru; `pino-input` tetap hanya bergantung pada `pino-core` dan tidak mengenal midir/egui/cpal. P3-002 cukup memanggil parser dari callback, memetakan event ke `SourceId`/`KeyboardState` dan `VelocityCurve::map_midi`, meneruskan sustain ke engine, serta memakai `release_all_from_device` saat hot-plug. Perilaku velocity mouse/keyboard dan `AllNotesOff` lama tidak berubah. Pengujian offline mencakup exhaustive 1–2 byte, 2.097.152 sampel input 3 byte, dan buffer acak LCG; perangkat MIDI nyata, SysEx yang terpecah antar-callback, dan kalibrasi kurva belum diuji.

### ADR-024 — Sustain pedal: state sumber OR, penahanan voice, dan all-notes-off nyata

**Status:** Diterima (2026-12-25, P3-004)

**Konteks:** FR-AUD-004 meminta sustain dari Spasi dan MIDI digabung OR, note-off ditahan sampai pedal dilepas, dan batas keras 8 detik. FR-KEY-003/004 meminta Spasi tidak membunyikan nada, fokus kontrol memblokir tombol keyboard, serta semua jalur all-notes-off melepas nada. Sebelumnya engine belum punya sustain; `AllNotesOff` hanya memanggil `note_off` untuk 0–127 sehingga voice yang ditahan atau pending di Stealing dapat tersisa. P3-004 dipecah dari P3-002 agar perubahan engine, input, dan UI tetap kecil.

**Keputusan:**

- **Engine (`Engine::set_sustain`, `Engine::sustain_active`, `Engine::all_notes_off`):** status sustain disimpan sebagai satu flag. Saat aktif, `note_off` menandai voice `Playing` sebagai ditahan (tanpa memulai release) dan menandai pending `Stealing` sebagai ditahan agar nada baru tetap dimulai setelah fade. Saat sustain dimatikan, hanya voice ditahan yang masuk release envelope normal (260 ms), sedangkan voice yang tombolnya masih ditekan tetap `Playing`; pending ditahan yang belum dimulai dibatalkan. `set_sustain` dengan nilai sama langsung kembali tanpa efek. Sustain tidak pernah menghidupkan kembali voice `Releasing`.
- **Nada berulang dan voice dipakai ulang:** `note_on` mengalokasikan/men-steal voice baru lebih dulu, lalu melepas voice lama bernada sama yang berstatus `Playing` dan ditahan sustain. Voice lama yang tombolnya masih ditekan (tidak ditahan) tidak disentuh. `Voice::start`, `steal`, dan `release` mengosongkan flag ditahan sehingga voice yang dipakai ulang tidak mewarisi status lama.
- **All-notes-off nyata:** `Engine::all_notes_off` mematikan sustain, memasukkan semua voice `Playing` (ditahan maupun tidak) ke release normal, dan membatalkan pending pada semua voice `Stealing`. `AudioCommand::AllNotesOff` memanggil operasi ini, bukan loop `note_off` 128 nada. Release tetap memakai envelope default 260 ms; selisih dengan FR-KEY-004 (20–40 ms) belum diubah dan tetap dicatat sebagai risiko.
- **Antrean perintah (`AudioCommand::Sustain(bool)`):** sustain mati bersifat kritis dan boleh memakai `CRITICAL_RESERVE` bersama `NoteOff`/`AllNotesOff`; sustain nyala non-kritis. Urutan FIFO rtrb menjaga urutan relatif terhadap note-on/note-off. `apply_command` memanggil `Engine::set_sustain`.
- **`pino-input::SustainState`:** himpunan sumber aktif dalam array tetap 32 slot tanpa alokasi. `SustainSource` adalah `Space` dan `Midi { device, channel }` dengan validasi channel 0–15. `press`/`release` mengembalikan `Option<bool>` hanya saat status gabungan OR berubah (`Some(true)` aktif, `Some(false)` nonaktif); `release_all_from_device` melepas semua channel satu device dan `release_all` melepas semuanya. Press saat kapasitas penuh atau duplikat diabaikan tanpa mencatat sumber, sehingga pelepasan sumber lain tetap dapat mengembalikan state ke nonaktif dan sustain tidak bisa tersangkut aktif.
- **UI Spasi dan fokus:** `translate_egui_events` hanya memetakan `physical_key == Space` ke `InputEvent::SustainDown/Up`. Auto-repeat dan kombinasi Ctrl/Alt/Win diabaikan saat press; keyup selalu diteruskan dan diproses walaupun fokus sudah berpindah. Aturan `keyboard_keys_allowed` yang sama dipakai: Spasi menjadi sustain saat tidak ada fokus atau fokus di tuts, dan tidak menjadi sustain saat kontrol panel/tombol difokuskan lewat Tab. Spasi tidak menghasilkan `NoteOn` sehingga tidak menutup kartu onboarding. `release_all` milik `InputController` mengosongkan `SustainState` dan menambahkan `Sustain(false)` sebelum `AllNotesOff` bila sustain aktif; dipakai oleh focus lost, panel dibuka, Escape dua kali, "Coba lagi", dan tombol stop saat window ditutup. Tombol "Coba lagi" membersihkan fokus setelah klik agar keyboard langsung kembali bekerja.
- **Sinkronisasi saat siap dan footer:** saat audio tidak siap, pesan `Sustain` tidak dimasukkan ke `pending_audio` yang kedaluwarsa 500 ms; status gabungan tetap berada di `InputController`. Setiap audio menjadi siap (startup, retry, atau transisi ke Ready/Limited) mengirim volume, reverb, lalu status sustain terkini, baru nada tertunda. Footer menampilkan `FOOTER_HINT` dengan petunjuk menahan Spasi untuk sustain dan `FOOTER_SUSTAIN_ACTIVE` saat aktif, keduanya teks berbeda dan diuji muat pada lebar 1024 px.
- **Batas keras 8 detik FR-AUD-004:** sample one-shot MVP 4 detik sehingga sustain efektif sudah berada di bawah batas 8 detik. Tidak ada timer atau pemutus paksa yang ditambahkan agar callback tetap sederhana. Batas ini wajib ditinjau ulang saat sample loop/body atau sample lebih panjang dari 4 detik diperkenalkan (MVP 1.5/MVP 2) atau saat durasi sample bank berubah.
- **P3-002:** pedal MIDI memakai `SustainState` yang sama: buat `SustainSource::midi(device, channel)`, panggil `press`/`release` pada CC64, dan `release_all_from_device(device)` saat perangkat dicabut; petakan `Some(active)` ke `AudioMessage::Sustain(active)`/`AudioCommand::Sustain(active)`. Mapping `AudioMessage::Sustain` di `pino-app::audio` sudah tersedia.

**Konsekuensi:** Tidak ada crate, dependensi, atau alokasi baru di jalur callback. Test offline mencakup engine (penahanan, pelepasan senyap, nada berulang, pending Stealing, 32 voice, peluruhan tanpa lonjakan), antrean (`Sustain(false)` memakai reserve), `SustainState` (OR Spasi+MIDI, pelepasan device/semua, kapasitas penuh), serta UI headless (Spasi fokus/onboarding/order, pending saat Memuat, retry, focus lost, panel, Escape, tutup window, footer 1024 px). Perangkat MIDI nyata, suara hasil dengar, layout keyboard fisik non-QWERTY, dan perilaku fokus OS nyata tetap manual oleh orkestrator/user. Selisih release all-notes-off 260 ms terhadap FR-KEY-004 masih terbuka.

### ADR-025 — Perangkat MIDI: thread midir, channel try_send, dan penggabungan di worker

**Status:** Diterima (2026-12-25, P3-002)

**Konteks:** FR-MIDI-001/002/004/005 meminta enumerasi dan pemilihan perangkat, velocity terkurva,
penolakan nada di luar Natural 14, hot-plug tanpa stuck note, serta reconnect 2 detik selama 30
detik. Keputusan orkestrator menetapkan MIDI tidak lewat UI thread (UI berhenti saat window
diminimalkan), callback hanya `try_send` pesan `Copy`, dan worker audio menjadi satu-satunya
penggabung sumber UI + MIDI. `pino-input` harus tetap tidak mengenal midir/egui/cpal, sedangkan
midir hanya boleh dipakai di `pino-app`.

**Keputusan:**

- **Dependensi:** `midir = "0.11"` (terkunci 0.11.2) di `Cargo.toml` workspace dan `pino-app`
  saja; `pino-app` juga menambah dependensi internal `pino-input`. Cukup satu crate baru sesuai
  AGENTS.md §9/ADR-002; midir dipilih karena membungkus WinMM/CoreMIDI/ALSA lewat satu callback
  per pesan dan `MidiInputPort::id()` yang stabil. Alternatif yang dipertimbangkan: WinMM langsung
  (Windows-only, kode FFI sendiri), CoreMIDI/ALSA terpisah (dua implementasi platform), dan
  membaca port tanpa callback (tidak cocok dengan kebutuhan realtime). `Cargo.lock` bertambah 13
  entri (mayoritas dependensi platform midir); binary release Windows x86_64 naik dari 6.895.616
  menjadi 6.976.512 byte, yaitu **+80.896 byte (±79 KiB)**.
- **Thread `pino-midi`:** `MidirBackend` membungkus midir; `MidiBackend` adalah antarmuka palsu
  untuk test (`list_ports`, `connect`, `is_connected`, `disconnect`). Saat startup thread memindai
  lalu menyambung; tanpa perangkat status `NoDevice` dan bukan error. Thread tidak pernah
  memblokir UI atau worker audio (UI hanya menyetel flag rescan atomik); kegagalan daftar/connect
  menjadi status `Disconnected`, dan panic ditangkap `catch_unwind` sehingga aplikasi tetap hidup
  dengan status "tidak terhubung". Penutupan memakai batas waktu 150 ms; bila midir lambat menutup
  port, thread dilepas tanpa menahan keluar aplikasi.
- **Pemilihan (`pino-input::midi_device`):** `select_device(ports, preferred)` memilih nama
  tersimpan bila ada; bila belum ada pilihan memakai port pertama; bila nama tersimpan tidak
  ditemukan mengembalikan `PreferredMissing` dan **tidak** memakai perangkat lain. Nama kembar
  memilih port pertama tanpa panic. Pilihan perangkat pertama otomatis tidak pernah ditulis ke
  `settings.json`; `AppSettings::midi_device()` hanya membaca nilai tersimpan untuk startup. Nama
  tersimpan yang hilang dan kegagalan connect ditampilkan sebagai `Disconnected` (keterangan
  terputus) agar pengguna tahu pilihannya tidak tersedia.
- **Hot-plug dan reconnect:** logika jadwal murni `ReconnectSchedule` menerima `Instant` dari
  pemanggil: percobaan setiap 2 detik sampai jendela 30 detik (15 percobaan, termasuk yang jatuh
  tepat di detik ke-30) lalu berhenti; `tick` memeriksa daftar port setiap ±1 detik selama
  terhubung karena Windows tidak memberi callback cabut. Saat hilang, thread mengosongkan device
  aktif, menutup koneksi, mengirim `MidiDisconnected { device }` lewat `try_send`, dan menjadwalkan
  reconnect. Setiap sambungan memakai nomor device baru (1..=u16::MAX, melewati 0); worker
  menyinkronkan nomor aktif ke `InputRouter`, sehingga event terlambat dari sambungan lama
  diabaikan. Fokus window yang kembali meminta rescan hanya bila tidak ada perangkat terhubung;
  thread juga menolak rescan yang akan memutus sambungan aktif.
- **Callback dan channel:** satu `std::sync::mpsc::sync_channel` berkapasitas tetap 1024 membawa
  `WorkerEvent` (`Ui(AudioMessage)`, `Midi { device, event }`, `MidiDisconnected`), semuanya `Copy`
  dan tanpa alokasi. `MidiSink::handle_bytes` memparse dengan `MidiParser` zero-alokasi lalu
  `try_send` per event; bila penuh ia menyetel `midi_overflow` atomik tanpa lock/logging. Pesan UI
  memakai `try_send` yang sama dan menyetel `ui_overflow` bila penuh. Worker menguras antrean lebih
  dulu, lalu saat melihat penanda melepas semua nada dan sustain MIDI (UI tetap) atau semua nada
  dan sustain UI (MIDI tetap). `Retry`/`Stop` memakai channel kontrol `mpsc` terpisah agar perintah
  kendali tidak pernah hilang karena overflow event.
- **Penggabungan (`pino-input::routing::InputRouter`):** seluruh UI adalah satu sumber
  (`UI_SOURCE = SourceId::pointer(0)`, sustain `SustainSource::Space`), setiap channel MIDI adalah
  sumber sendiri (`SourceId::Midi { device, channel }`, `SustainSource::Midi { device, channel }`).
  NoteOn keluar hanya saat sumber pertama menekan, NoteOff hanya saat sumber terakhir melepas,
  sustain digabung OR. CC64 dipetakan per channel; CC123 melepas nada dan sustain channel itu saja;
  AllNotesOff dari UI membersihkan semua sumber termasuk MIDI. NoteOn MIDI di luar Natural 14
  diabaikan dan ditambah ke counter `out_of_range_note_on`; NoteOff tetap diproses. Velocity MIDI
  memakai `VelocityCurve::map_midi` dengan kurva dari `AtomicU8` yang diperbarui UI saat pengaturan
  berubah (termasuk panel). `release_all_midi`/`release_all_ui`/`disconnect_device` mengembalikan
  iterator batch bit 128 nada tanpa alokasi heap.
- **Worker audio (`pino-app::audio`):** `WorkerCore` adalah inti murni yang diuji tanpa host/thread.
  `EngineGate` memisahkan state pressed dari suara: saat audio `Loading`/`Failed` event tetap
  memperbarui state dan snapshot tetapi tidak menghasilkan perintah; transisi siap mengirim status
  sustain sekarang tanpa memutar ulang nada yang ditahan, dan NoteOff untuk nada yang tidak pernah
  dikirim ditekan. Event yang mengantre selama sample/stream dimuat dikuras dengan gate tertutup
  sebelum status `Ready` dipublikasikan. "Coba lagi" mereset router/gate dan membuka host baru;
  counter `midi_note_events` tetap monoton agar onboarding tidak terpicu ulang. `PressedSnapshot`
  memakai seqlock dua `AtomicU64` tanpa lock di jalur nada; worker memanggil wake hanya saat bit
  pressed, sustain gabungan, atau status berubah. `AppAudio::stop` menghentikan worker dan thread
  MIDI dengan batas masing-masing 150 ms sehingga penutupan tetap di bawah 2 detik.
- **UI:** `AudioControl` pindah ke `contracts.rs` dan mendapat method default `pressed_notes`,
  `midi_status`, `midi_note_count`, `sustain_active`, `set_velocity_curve`, dan `request_midi_scan`
  sehingga fake test lama tetap kompatibel. Tuts menyala dari gabungan state UI dan snapshot
  worker. Footer menampilkan indikator kanan: nama perangkat (dipotong dengan elipsis agar muat
  bersama petunjuk/sustain pada 1024 px), `FOOTER_MIDI_DISCONNECTED` setelah putus, atau tanpa teks
  bila `NoDevice`. Nada MIDI pertama yang benar-benar terkirim ke audio siap menutup onboarding;
  fokus kembali memanggil `request_midi_scan` hanya saat status bukan `Connected`.

**Konsekuensi:** `pino-app` memakai `midir 0.11.2`, `pino-input` tetap hanya bergantung pada
`pino-core`, dan engine/callback `pino-audio`/`pino-audio-io` tidak berubah. Daftar perangkat,
pilihan di panel, dan tombol refresh dipisah ke **P3-005** (`tasks/P3-005-midi-panel.md`);
`AudioControl::request_midi_scan` dan `MidiStatus` sudah tersedia untuk dipakai panel. Perubahan
kode non-test/non-komentar lintas tiga crate melebihi pedoman 600 baris AGENTS.md §6 karena task
menggabungkan routing murni, thread midir, channel/gate worker, dan UI; dicatat di handoff. Perangkat
MIDI nyata, hot-plug kabel fisik Windows, audio dengar, dan verifikasi visual footer tetap manual
oleh orkestrator/user.

**Revisi review (2026-12-25, perbaikan P3-002):**

- **Volume/reverb awal dan urutan siap:** `AppAudio::start` menerima `master_db` dan `reverb_mix`
  awal dari pengaturan; worker menyimpannya sebagai atomik di `SharedState` dan `WorkerCore`
  mengingat nilai terakhir. Setiap audio menjadi siap (`startup`, gagal→"Coba lagi") worker
  mengirim `SetMasterGainDb`, `SetReverbMix`, lalu `Sustain` **sebelum** nada apa pun, tanpa
  bergantung pada UI. Perubahan volume/reverb dari UI disimpan atomik saat diterima sehingga tetap
  diingat walau audio `Loading`/`Failed`; UI juga mengirim `SetMasterGainDb`/`SetReverbMix` saat
  belum siap agar worker langsung mengetahuinya.
- **Ramp volume dan penahanan nada MIDI:** engine tidak diubah. `volume_ramp_duration` membandingkan
  target dengan default engine (-6 dB, reverb 0,18): bila sama persis tidak ada tunda; bila berbeda
  dipakai 100 ms (5τ; sisa perubahan tidak terdengar); bila target mute (-60 dB) dipakai 250 ms
  karena ambang snap engine membutuhkan ±217 ms agar keluaran tepat 0. Hanya NoteOn MIDI yang
  ditahan selama ramp dengan aturan sama seperti nada pra-siap (state tetap diperbarui, tidak
  diputar ulang setelah ramp, NoteOff aman); perilaku nada UI tertunda P2-005 tidak diubah
  (direvisi ADR-026 untuk target mute). Uji
  offline dengan `pino-audio::Engine` asli 48 kHz membuktikan keluaran tepat 0 sejak sampel pertama
  setelah 250 ms pada -60 dB (dev-dependency `pino-audio` di `pino-app`, crate workspace yang sama).
- **Teks footer sustain per sumber:** `SustainState::has_midi_source()` diteruskan lewat
  `InputRouter::midi_sustain_active()` dan atomik worker; footer memilih `FOOTER_SUSTAIN_ACTIVE`
  (Spasi saja), `FOOTER_SUSTAIN_MIDI_ACTIVE` (pedal saja, tanpa menyebut Spasi), atau
  `FOOTER_SUSTAIN_BOTH_ACTIVE` (keduanya). Ketiganya diuji muat 1024 px.
- **Pemecahan modul:** `WorkerCore`, `EngineGate`, `PressedSnapshot`, dan `WorkerEvent` pindah ke
  `crates/pino-app/src/worker.rs`; test dipisah ke `worker_tests.rs`, `audio_tests.rs`,
  `midi_tests.rs`. Semua file di `crates/pino-app/src` kini di bawah 800 baris.
- **P3-005 refresh:** kabel goyang yang dicabut-dicolok <1 detik dapat lolos deteksi karena port
  dengan id sama sudah terlihat kembali; sambungan lama mati tetapi status masih `Connected`.
  Karena itu tombol refresh panel P3-005 harus menyambung ulang sambungan aktif (menutup aman
  sambungan lama, melepas nada/sustain device, nomor device baru), sedangkan pemindaian otomatis
  fokus kembali tetap tidak memutus sambungan aktif. Dicatat di `tasks/P3-005-midi-panel.md`.
- **Ukuran binary:** release Windows setelah revisi menjadi 6.985.216 byte (naik 8.704 byte dari
  6.976.512 pada commit P3-002 awal; tetap +89.600 byte dari baseline pra-P3-002 sebesar 6.895.616).

### ADR-026 — Panel MIDI: snapshot port, pilihan tersimpan, dan reconnect paksa

**Status:** Diterima (2026-12-25, P3-005)

**Konteks:** FR-MIDI-001/002/005 dan docs/02 §3.2 meminta daftar perangkat, status koneksi,
pilihan tersimpan, serta tombol refresh di panel pengaturan. P3-002 belum mengekspos daftar port,
dan tombol refresh harus memulihkan kabel goyang yang dicabut-dicolok kurang dari 1 detik.
Pemeriksaan P3-002 juga menemukan nada UI yang tertunda saat Memuat masih terdengar sesaat pada
volume "Bisu" karena hanya nada MIDI yang ditahan selama ramp volume.

**Keputusan:**

- **Kontrak UI:** `pino_ui::contracts::MidiSnapshot` membawa `status`, `ports`, `reconnecting`,
  dan `open_failed`. `AudioControl::midi_snapshot` punya default yang menurunkan snapshot dari
  `midi_status` agar fake test lama tetap kompatibel; ditambah `request_midi_reconnect` dan
  `request_midi_select`. `SettingsControl::midi_device`/`set_midi_device` menyimpan pilihan lewat
  `update_settings` dan `AutoSave` (read-only tetap berlaku untuk sesi). Memilih nilai yang sama
  tidak memanggil setter dan tidak menandai kotor.
- **Thread MIDI:** `MidiShared` menyimpan snapshot di `Mutex`, flag rescan/reconnect atomik, dan
  satu slot pilihan terbaru (`Option<Option<String>>`), sehingga klik beruntun berakhir di
  pilihan terakhir. Coordinator memindai daftar port tiap 1 detik (termasuk saat terputus/idle)
  dan memperbarui snapshot tanpa wake bila tidak berubah. Scan saat `Connected` (panel dibuka,
  fokus kembali) hanya memperbarui daftar tanpa memutus. Reconnect paksa (`Pindai ulang`) menutup
  sambungan lama dengan aman (`MidiDisconnected` ke worker, nada/sustain device dilepas, nomor
  device baru), lalu memindai dan menyambung ulang. Memilih perangkat lain juga melepas sambungan
  lama dengan aman; memilih Otomatis saat perangkat aktif adalah port pertama tidak memutus.
  Nama tersimpan yang hilang tidak fallback ke perangkat lain. Gagal membuka port mengisi
  `open_failed` agar panel menampilkan tindakan menutup aplikasi lain lalu memindai ulang.
- **Panel:** grup MIDI berada antara Tampilan dan Tentang. Status selalu berupa teks (terhubung,
  terputus sedang mencoba ulang, terputus berhenti, tidak bisa dibuka, belum ada perangkat),
  pilihan berisi "Otomatis (perangkat pertama)" dan nama unik (pilihan tersimpan tak terlihat
  tetap terpilih dengan keterangan "Tidak terhubung"), tombol "Pindai ulang", petunjuk mencolokkan
  USB tanpa perangkat, dan catatan 14 nada putih C4–B5. `choice_row` membungkus judul agar nama
  panjang/karakter aneh aman di 1024×640. Kontrol tetap memakai jalur pointer/fokus panel yang
  sama.
- **Rampa mute:** `EngineGate` menahan NoteOn UI selama ramp hanya bila target volume mute
  (`master_db <= -60 dB`); untuk volume lain nada UI tetap langsung berbunyi. Nada yang tertahan
  tidak diputar ulang setelah ramp dan NoteOff-nya aman, sama seperti nada MIDI.

**Konsekuensi:** `pino-ui` tetap tidak mengenal midir atau `pino-storage`; `pino-app` tetap
memegang thread MIDI dan penyimpanan. Perangkat MIDI nyata, kabel goyang fisik, port Windows yang
dipakai aplikasi lain, dan verifikasi visual panel di window nyata tetap manual oleh
orkestrator/user. `pino-core`, `pino-input`, `pino-audio`, dan `pino-audio-io` tidak berubah.

## 3. Asumsi yang dipakai

| ID | Asumsi | Dampak jika salah |
|---|---|---|
| A-01 | Pengguna utama memakai laptop/desktop, bukan tablet | Layout touch perlu diubah |
| A-02 | 14 nada cukup untuk nilai MVP | Note set perlu diperluas lebih awal |
| A-03 | Sample berlisensi dapat diperoleh dengan biaya wajar | Model produk berubah atau rilis tertunda |
| A-04 | Audio device standar mendukung 48 kHz atau 44,1 kHz | Perlu fallback dan resampling tambahan |
| A-05 | Satu developer/agent dapat mengerjakan modul secara berurutan | Paralelisasi perlu dipikirkan ulang |
| A-06 | Pengguna rela mengunduh installer desktop | Adopsi lebih rendah daripada web |
| A-07 | Tidak ada kebutuhan akun pada MVP | Fitur sinkronisasi tidak dapat dijanjikan |

## 4. Keputusan terbuka

| ID | Pertanyaan | Mengapa penting | Default sementara | Pemilik | Batas waktu |
|---|---|---|---|---|---|
| O-01 | OS mana yang dirilis pertama? | Menentukan pengujian dan signing | Windows | Founder | Sebelum P1 |
| ~~O-02~~ | Sample pack mana? | Kualitas dan lisensi | **Diputuskan 2026-12-09:** VCSL Grand Piano, Steinway B (CC0). Lihat ADR-012 | Founder | P0 |
| O-03 | 2 atau 3 velocity layer? | Ukuran dan ekspresi | 2 layer | Audio lead | P0 |
| O-04 | Touchscreen masuk MVP? | Prioritas input | Ya, bila murah | Product | P2 |
| O-05 | Nama Pino tersedia? | Merek | Pakai sebagai nama kerja | Founder | Sebelum beta |
| O-06 | Telemetry opt-in? | Metrik dan privasi | Tidak ada telemetry | Founder | Sebelum beta |
| O-07 | Reverb IR atau algoritmik? | Kualitas vs CPU | Algoritmik | Engineering | P1 |
| O-08 | Perlu single instance? | Pengalaman desktop | Tunda ke P4/P5 | Engineering | P4 |
| O-09 | Kapan APK Android dibuat? | Menentukan arsitektur platform | Setelah desktop stabil | Founder | Sebelum Android |

## 5. Risiko teknis

### R-01 — Klik dan pop pada audio

**Probabilitas:** Tinggi jika tidak disiplin.

**Dampak:** Produk terasa murahan; pengguna mengira aplikasi rusak.

**Mitigasi:**

- Semua perubahan gain memakai ramp.
- Voice stealing memakai fade.
- Note-off tidak memotong sample secara instan.
- Uji discontinuity pada output.
- Jangan mengubah sample rate saat stream berjalan.

### R-02 — Xrun dan latency tidak stabil

**Probabilitas:** Sedang.

**Dampak:** Pengalaman bermain rusak.

**Mitigasi:**

- Default 256 frame, fallback 512.
- Minimalkan pekerjaan di callback.
- Ukur p95, bukan rata-rata.
- Sediakan pemilihan device dan buffer.

### R-03 — Sample mapping dan transposisi

**Probabilitas:** Sedang.

**Dampak:** Nada salah, timbre tidak konsisten.

**Mitigasi:**

- Rekam seluruh 24 nada chromatic.
- Root note eksplisit di manifest.
- Test setiap nada dengan tuner.

### R-04 — Ukuran installer

**Probabilitas:** Sedang.

**Dampak:** Adopsi turun, unduhan lambat.

**Mitigasi:**

- Mono untuk MVP.
- 2 layer.
- Sample 2–3 detik.
- Kompresi installer.
- Evaluasi streaming hanya jika perlu.

### R-05 — Fragmentasi Linux

**Probabilitas:** Tinggi.

**Dampak:** Dukungan tidak konsisten.

**Mitigasi:**

- Linux sebagai target sekunder.
- Uji PipeWire dan PulseAudio.
- Dokumentasikan backend yang didukung.

### R-06 — Aksesibilitas egui

**Probabilitas:** Sedang.

**Dampak:** Pengguna keyboard-only atau screen reader tertinggal.

**Mitigasi:**

- Navigasi Tab dan focus ring.
- Uji tanpa mouse.
- Evaluasi Slint jika kebutuhan meningkat.

### R-07 — Scope creep

**Probabilitas:** Tinggi.

**Dampak:** MVP tidak selesai.

**Mitigasi:**

- Semua fitur baru harus masuk backlog, bukan sprint.
- PRD menjadi pagar.
- Rekaman, sequencer, dan akun ditolak untuk MVP.

## 6. Risiko produk dan bisnis

### R-08 — Kualitas sample tidak cukup baik

Piano yang sample-nya buruk tidak akan dipakai, sebaik apa pun kodenya. Lakukan blind listening test sebelum membangun UI final.

### R-09 — Nama dan merek

Periksa ketersediaan nama Pino di wilayah target. Jangan mencetak kemasan atau domain sebelum pemeriksaan.

### R-10 — Ekspektasi "piano lengkap"

Pengguna mungkin mengira aplikasi rusak karena hanya ada 14 nada. Jelaskan batasan dengan bahasa yang positif, dan sediakan jalur menuju note set lengkap di MVP 2.

### R-11 — Dukungan perangkat MIDI

Tidak semua perangkat MIDI berperilaku sama. Sediakan status dan fallback, jangan menjanjikan kompatibilitas universal.

## 7. Rencana validasi

### Sebelum coding UI

1. Dengar sample di headphone dan speaker.
2. Bandingkan 2 dan 3 layer.
3. Ukur peak dan loudness antar nada.
4. Pastikan tidak ada noise, klik, atau loop artifact.

### Sebelum beta

1. Uji 10 pengguna baru; catat waktu sampai bunyi pertama.
2. Uji 3 pengguna dengan keyboard MIDI.
3. Uji laptop Windows dengan audio internal dan headphone.
4. Uji 30 menit tanpa restart.
5. Uji instalasi di mesin bersih.

### Setelah beta

1. Kumpulkan masalah audio yang paling sering.
2. Ukur retensi sesi.
3. Putuskan apakah MVP 1.5 atau MVP 2 lebih bernilai.

## 8. Prinsip perubahan

- Perubahan yang menambah risiko audio harus diuji dengan sinyal dan telinga.
- Perubahan yang menambah dependensi harus menjelaskan alternatif.
- Perubahan pada format data harus menaikkan schema_version.
- Perubahan pada note set tidak boleh mengubah engine audio.
- Perubahan pada UI tidak boleh memblokir audio thread.

## 9. Catatan keputusan yang sengaja ditolak

| Ide | Alasan ditolak untuk MVP |
|---|---|
| Website sebagai produk utama | Pengguna meminta desktop; menambah kompleksitas audio browser |
| 88 tuts penuh | Bertentangan dengan fokus note dominan |
| Akun dan cloud | Tidak diperlukan untuk bermain |
| Rekaman audio | Menambah UI, storage, dan risiko audio |
| Plugin VST | Ruang lingkup berbeda dan jauh lebih besar |
| Marketplace sample | Butuh backend, lisensi, dan moderasi |
| Auto-update wajib | Menambah risiko keamanan dan infrastruktur |
| Telemetry default | Bertentangan dengan privasi offline |
