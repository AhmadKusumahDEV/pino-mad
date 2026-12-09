# Arsitektur Teknis — Pino

## 1. Ringkasan

Pino adalah aplikasi desktop Rust dengan dua dunia yang harus dipisahkan tegas:

- **UI thread** menangani window, input, gambar, dan pengaturan.
- **Audio thread** menangani mixing dan pemutaran sample dengan tenggat ketat.

Keduanya berkomunikasi lewat antrean lock-free atau channel yang tidak melakukan alokasi di audio thread. Semua decoding file, alokasi sample, dan operasi disk terjadi di luar audio thread.

Arsitektur ini dipilih karena piano bukan aplikasi CRUD: satu kesalahan kecil di audio callback dapat terdengar sebagai klik, crackle, atau delay. Rust sangat cocok untuk memisahkan kepemilikan data dan mencegah data race, tetapi Rust tidak otomatis menyelesaikan desain realtime. Disiplin thread dan buffer tetap menjadi tanggung jawab kita.

## 2. Jawaban singkat: apakah Rust cukup?

**Ya, Rust cukup untuk MVP aplikasi piano desktop.** Rust memiliki fondasi yang matang untuk kebutuhan ini:

- cpal untuk output audio lintas platform.
- midir untuk input MIDI.
- eframe/egui untuk UI desktop.
- hound, symphonia, atau decoder lain untuk memuat sample.
- serde untuk pengaturan.
- rtrb/crossbeam untuk komunikasi antar-thread.
- cargo untuk build dan test lintas OS.

Batasannya:

1. **Bukan substitusi DAW.** Jika tujuan adalah plugin VST/AU, host DAW, recording multitrack, atau low-latency profesional di bawah 5 ms, Rust bisa, tetapi biaya engineering jauh lebih besar.
2. **GUI bukan kekuatan utama Rust.** Egui cukup untuk satu layar piano. Untuk animasi kompleks, aksesibilitas tinggi, atau desain dengan banyak micro-interaction, toolkit native lain atau webview bisa lebih cepat secara tim.
3. **Ekstraksi dan lisensi sample adalah risiko terbesar.** Kualitas suara lebih ditentukan sample daripada bahasa pemrograman.
4. **Signing dan distribusi tetap pekerjaan OS-specific.** Rust membantu build, bukan menghilangkan kebutuhan code signing, notarization, dan installer.

Untuk produk ini, keputusan Rust masuk akal karena aplikasi kecil, offline, dan audio-centric. Website tetap ditunda ke fase berikutnya.

## 3. Prinsip arsitektur

1. **Realtime-safe audio path.** Tidak ada malloc/free, mutex, file I/O, logging sinkron, atau decode di audio callback.
2. **Satu sumber kebenaran pitch.** Semua nada adalah MIDI note number; nama adalah fungsi turunan.
3. **Data statis di audio thread.** Bank sample dimuat sekali dan dibagikan read-only.
4. **Pesan kecil dan terbatas.** UI ke audio memakai event tetap (note on/off, parameter), bukan mengirim objek besar.
5. **UI tidak menunggu audio.** UI tetap 60 FPS; status audio dikirim sebagai snapshot.
6. **Kegagalan terisolasi.** Audio gagal tidak mematikan UI; sample gagal tidak menghentikan nada lain.
7. **Fase berikutnya tidak membongkar inti.** Custom note set mengubah mapping, bukan engine suara.

## 4. Diagram komponen

~~~
 Aplikasi
 ├─ Input (mouse, keyboard, MIDI)
 │    └─ event → App State (UI thread)
 ├─ UI Render (egui)
 ├─ Audio Controller ── command ──→ Audio Callback (realtime)
 │                                   └─ Voice → Mixer → Reverb → Device
 ├─ Settings Service ←→ JSON Store
 └─ Diagnostics (log, counters, snapshots)
~~~

Komponen logis:

- app: lifecycle, state machine, komposisi layanan.
- ui: render keyboard, panel, onboarding, status.
- input: pointer, keyboard, MIDI normalization.
- engine: voice management, sample playback, mixing, reverb.
- audio_io: pembukaan device, callback, resampling, format conversion.
- model: NoteId, NoteSet, Settings, preset.
- storage: baca/tulis atomik, migrasi, recovery.
- platform: path OS, single instance, signing hooks.
- diag: log, counter, snapshot.

## 5. Thread model

### 5.1 Main/UI thread

Tanggung jawab:

- Membuat window dan event loop.
- Menggambar UI.
- Menerjemahkan input menjadi event musik.
- Menampilkan status.
- Menangani dialog dan penyimpanan.

Tidak boleh:

- Mengunci audio thread.
- Menunggu audio callback selesai untuk setiap frame.
- Melakukan decode sample besar secara sinkron saat startup.

### 5.2 Audio thread

Tanggung jawab:

- Mengisi buffer output.
- Mengelola voice.
- Membaca sample.
- Menghitung envelope, gain, reverb.
- Mengirim meter/counter secara periodik.

Batas waktu: satu buffer. Pada 48 kHz dan 256 frame, tenggat adalah 5,33 ms. Semua operasi dalam callback harus selesai jauh di bawah tenggat, dengan margin untuk OS jitter.

### 5.3 Loader thread

Tanggung jawab:

- Menemukan dan membaca file sample.
- Decode ke PCM.
- Normalisasi dan resample bila perlu.
- Mengirim bank sample siap ke audio thread lewat channel.

Audio thread hanya menerima Arc<SampleBank> atau indeks yang sudah siap. Jangan mengirim Vec<f32> per note-on.

### 5.4 MIDI thread

midir dapat memakai callback sendiri. Callback MIDI harus:

- Mengubah pesan menjadi event kecil.
- Mengirim ke antrean.
- Tidak menyentuh UI atau disk.

### 5.5 Storage thread

Debounce autosave dan tulis JSON di luar UI thread. Simpan versi terakhir di memori; writer mengambil snapshot.

## 6. Komunikasi antar-thread

### 6.1 UI ke audio

Gunakan ring buffer single-producer single-consumer (rtrb) dengan tipe event berukuran tetap:

~~~rust
enum AudioCommand {
    NoteOn { note: u8, velocity: u8, source: SourceId },
    NoteOff { note: u8, source: SourceId },
    Sustain { down: bool, source: SourceId },
    AllNotesOff { fast: bool },
    SetMasterGain(f32),
    SetReverbMix(f32),
    SetVelocityCurve(VelocityCurve),
    Stop,
}
~~~

Aturan:

- Maksimum event per frame dibatasi (misalnya 256).
- Jika antrean penuh, prioritaskan note-off dan all-notes-off; catat drop counter.
- Jangan mengirim string, String, Vec, atau closure.

### 6.2 Audio ke UI

Kirim snapshot kecil minimal 20 Hz atau saat status berubah:

~~~rust
struct EngineSnapshot {
    active_voices: u8,
    peak_left: f32,
    peak_right: f32,
    xruns: u32,
    dropped_events: u32,
    sample_rate: u32,
    buffer_frames: u32,
    state: EngineState,
}
~~~

Gunakan Arc<AtomicU32>/AtomicBool untuk counter yang sering dibaca, atau channel dengan kapasitas terbatas. Jangan memblokir audio thread untuk mengirim snapshot.

## 7. Model note dan pemetaan

### 7.1 Representasi

- NoteId(u8) dengan validasi 0–127.
- Nama: C, C#, D, ... berdasarkan note % 12; oktaf note / 12 - 1 dengan C4 = 60.
- is_black: pola pitch class 1,3,6,8,10.
- NoteSet menyimpan daftar NoteId terurut dan unik.
- Binding keyboard disimpan terpisah dari NoteSet agar preset tidak memaksa layout tertentu.

### 7.2 Natural 14

~~~
60 C4, 62 D4, 64 E4, 65 F4, 67 G4, 69 A4, 71 B4,
72 C5, 74 D5, 76 E5, 77 F5, 79 G5, 81 A5, 83 B5
~~~

### 7.3 Custom note set MVP 2

Penambahan nada tidak mengubah sample bank. Engine selalu dapat memainkan note MIDI apa pun yang sample-nya tersedia. NoteSet hanya menentukan:

- Nada yang dirender.
- Nada yang menerima input.
- Urutan visual.

Ini adalah keputusan arsitektur penting: **note set adalah lapisan presentasi dan routing, bukan lapisan synthesis**.

## 8. Engine audio

### 8.1 Alur satu note

1. UI/MIDI mengirim NoteOn { note, velocity, source }.
2. Audio thread memilih sample berdasarkan note dan velocity layer.
3. Alokasikan voice dari pool.
4. Set posisi awal, gain, pan (default center), dan envelope.
5. Setiap callback, baca sample, kalikan gain, tambahkan ke bus.
6. Saat note-off, masuk fase release.
7. Saat amplitude mendekati nol atau batas waktu, voice dikembalikan ke pool.

### 8.2 Sample selection

Struktur:

~~~rust
struct SampleBank {
    layers: [LayerBank; 2], // soft, hard
    release: Option<Box<[f32]>>,
}

struct LayerBank {
    // index by MIDI note; sample terdekat boleh dipakai untuk note yang tidak direkam
    samples: [Option<Arc<Sample>>; 128],
    root_notes: [u8; 128],
}
~~~

MVP dapat merekam seluruh 24 nada chromatic C4–B5 sehingga tidak perlu pitch shifting. Jika sample hanya tersedia per C, engine memakai teknik transpose:

- Pilih sample dengan root note terdekat.
- Ubah laju playback: ratio = 2^((note - root)/12).
- Resampling linear cukup untuk MVP, tetapi dapat menimbulkan aliasing pada transpose naik. Prioritaskan sample per nada agar tidak ada transposisi.

### 8.3 Velocity layer

Rekomendasi MVP: 2 layer (soft 1–79, hard 80–127) ditambah crossfade pendek 8–15 ms atau pemilihan tanpa crossfade. Tiga layer menambah kualitas tetapi juga memori dan waktu rekam. Keputusan final di Phase 0.

Mapping velocity:

~~~
normalized = velocity / 127
curved = curve(normalized)
gain = min_gain + (max_gain - min_gain) * curved
~~~

Jangan memakai normalized langsung untuk memilih layer dan gain tanpa kalibrasi; layer bertujuan menangkap timbre, gain bertujuan kenyaringan.

### 8.4 Envelope

Gunakan ADSR sederhana:

- Attack: 0–10 ms (sample sudah memiliki attack; hindari double attack).
- Decay: 0–200 ms.
- Sustain: 0,7–1,0.
- Release: 180–450 ms, dapat dikonfigurasi.

Untuk sample piano, envelope yang baik biasanya:

- Tidak memotong attack sample.
- Release dimulai saat note-off.
- Fade-out voice stealing 5–10 ms.
- Semua perubahan gain memakai smoothing satu-pole atau linear ramp per blok.

Rumus smoothing:

~~~
current += (target - current) * alpha
alpha = 1 - exp(-1 / (time_constant * sample_rate))
~~~

### 8.5 Loop

Jika sample memiliki loop sustain:

- Simpan loop_start dan loop_end dalam frame.
- Loop hanya setelah mencapai loop_start.
- Crossfade loop 5–20 ms untuk menghindari discontinuity.
- Jika tidak ada loop, sample diputar sekali dan voice berakhir di tail.

Untuk MVP yang sederhana, sample one-shot 3–4 detik sudah cukup; release memotong tail. Loop menambah realism untuk note panjang dan sustain pedal.

### 8.6 Mixing

- Bus per voice -> bus dry + bus reverb -> master.
- Gain staging: sample dinormalisasi ke peak -3 dBFS; voice gain dari velocity; bus headroom -6 dB.
- Soft limiter setelah master untuk mencegah clipping.
- Tidak ada dynamic allocation saat mixing.

### 8.7 Reverb

MVP: Freeverb sederhana.

Parameter:

- room_size 0,3–0,9.
- damping 0,2–0,8.
- wet dari UI 0–1.
- dry = 1 - 0,35 * wet agar tidak terlalu basah.

Semua delay line dialokasikan saat startup berdasarkan sample rate. Jika sample rate berubah, alokasikan ulang di luar callback, bukan saat stream berjalan.

Alternatif: convolution dengan IR pendek. Lebih realistis, tetapi membutuhkan FFT dan CPU; tunda sampai MVP 1.5.

### 8.8 Voice stealing

Skor kandidat:

~~~
score = state_penalty + age_penalty + loudness_penalty
~~~

Praktis:

1. Voice release dengan gain terendah.
2. Voice tertua yang sudah release.
3. Voice tertua yang bukan note terbaru.
4. Fade 5 ms lalu mulai voice baru.

Jangan menghentikan voice secara instan; selalu ramp gain ke nol.

## 9. Latency: dari tombol sampai suara

Total latency kira-kira:

~~~
input_poll + ui_to_audio_queue + buffer_frames / sample_rate + output_device + driver
~~~

Contoh 48 kHz, 256 frame:

~~~
256 / 48000 = 5,33 ms
~~~

Jika driver menambah 5–10 ms, total realistis 10–20 ms. Angka ini menjelaskan mengapa buffer 512 frame terasa lebih lambat (10,67 ms hanya buffer).

Strategi:

- Default 256 frame.
- Ukur xrun; jika terjadi, naik ke 512.
- Jangan mengejar buffer 64 frame pada MVP karena risiko drop-out tinggi di laptop.
- Proses input secepat mungkin; jangan menunggu frame UI berikutnya untuk note-on.
- Gunakan timestamp event untuk pengukuran, bukan stopwatch UI.

## 10. Format audio dan resampling

cpal dapat memberi format f32, i16, atau u16 tergantung device. Engine internal memakai f32.

Alur:

1. Minta format f32 jika didukung.
2. Jika tidak, konversi output di callback dengan fungsi sederhana.
3. Sample disimpan sebagai f32 di memori.
4. Jika sample rate device berbeda dari sample rate asset, resample sekali saat load.

Konversi i16 ke f32:

~~~
f32 = i16 as f32 / 32768.0
~~~

Clip output ke [-1, 1] hanya sebagai jaring pengaman; jangan mengandalkannya sebagai limiter utama.

## 11. Format asset sample

Rekomendasi:

- WAV PCM 24-bit mono atau stereo, 48 kHz.
- Satu file per note per layer.
- Nama: piano_soft_C4.wav, piano_hard_C4.wav.
- Metadata di manifest.json: root note, layer, loop points, gain trim, lisensi.
- Sample dinormalisasi saat build, bukan saat runtime.

Jika ukuran menjadi masalah:

- i16 WAV 48 kHz mono 3 detik sekitar 288 KB per sample.
- 24 nada x 2 layer sekitar 13,8 MB sebelum kompresi installer.
- Itu masih wajar. Stereo dan 3 layer menaikkan ukuran 3–4 kali.

Jangan memakai MP3/OGG untuk sample yang perlu loop presisi; decoding menambah kerumitan dan artifact.

## 12. UI dan render keyboard

### 12.1 Mengapa egui

- Cepat untuk membuat desktop UI Rust.
- Immediate mode cocok untuk keyboard yang berubah setiap frame.
- Cross-platform windowing dan input.
- Mudah di-prototype dan diuji.

Keterbatasan:

- Aksesibilitas belum sekuat toolkit native.
- Desain visual detail membutuhkan kustomisasi.
- Animasi kompleks dapat memakan CPU.

Alternatif:

- slint: UI deklaratif, native, aksesibilitas lebih baik, tetapi ekosistem dan styling perlu dipelajari.
- iced: arsitektur Elm-like, cocok jika UI diperbesar.
- tauri: webview, cepat untuk tim web, tetapi menambah dependensi web dan bertentangan dengan preferensi desktop native murni.

Rekomendasi MVP: egui. Evaluasi ulang jika kebutuhan aksesibilitas menjadi wajib.

### 12.2 Layout 14 tuts

Natural 14 dirender sebagai 14 tuts putih dengan lebar sama. Karena tidak ada tuts hitam, tidak perlu offset. Pada lebar W:

~~~
tuts_width = W - 2 * margin
key_width = tuts_width / 14
~~~

Jika lebar per tuts < 48 px, turunkan margin atau izinkan scroll horizontal sebagai fallback. Jangan mengecilkan label hingga tidak terbaca.

### 12.3 Layout chromatic MVP 2

Untuk setiap oktaf:

- 7 tuts putih dengan lebar w.
- 5 tuts hitam dengan lebar 0,62w, tinggi 0,62h.
- Posisi hitam: setelah C, D, F, G, A.

Jika note set tidak memuat natural tertentu, layout tetap memakai grid chromatic agar posisi musik benar; nada yang tidak ada dirender sebagai slot kosong atau tersembunyi dengan penanda. Jangan merapatkan tuts secara menyesatkan.

## 13. Input pipeline

### 13.1 Pointer

egui memberi posisi dan tombol. Untuk multi-touch, gunakan event pointer per id. Simpan map pointer_id -> note. Saat pointer up/cancel, kirim note-off berdasarkan map, bukan posisi saat ini.

### 13.2 Keyboard komputer

Simpan map scan_code -> note. Saat keydown:

- Jika tidak ada di map, abaikan.
- Jika sudah ada di set pressed, abaikan auto-repeat.
- Kirim note-on dan tambahkan ke set.

Saat keyup, kirim note-off dan hapus dari set. Saat focus lost, iterasi set dan kirim note-off.

### 13.3 MIDI

midir mengirim MidiMessage. Parser:

~~~
status = byte[0] & 0xF0
channel = byte[0] & 0x0F
match status {
  0x90 => if velocity == 0 { note_off } else { note_on },
  0x80 => note_off,
  0xB0 => match controller { 64 => sustain, 123 => all_notes_off, _ => ignore },
  _ => count_unknown(),
}
~~~

Jangan memakai Vec per pesan. Gunakan array fixed-size atau iterator.

## 14. Penyimpanan

### 14.1 Struktur settings

~~~json
{
  "schema_version": 1,
  "audio": {
    "output_device": "Speakers (Realtek)",
    "buffer_frames": 256,
    "sample_rate": 48000
  },
  "mix": {
    "master_db": -6.0,
    "reverb": 0.18
  },
  "input": {
    "velocity_curve": "linear",
    "computer_velocity": 0.72,
    "midi_device": null
  },
  "ui": {
    "theme": "system",
    "show_note_labels": true,
    "show_key_labels": true,
    "onboarding_completed": false,
    "active_note_set": "natural-14"
  }
}
~~~

### 14.2 Struktur note set MVP 2

~~~json
{
  "schema_version": 1,
  "note_sets": [
    {
      "id": "uuid",
      "name": "Latihan C Mayor",
      "notes": [60, 62, 64, 65, 67, 69, 71, 72],
      "created_at": "2026-12-09T10:00:00Z",
      "updated_at": "2026-12-09T10:00:00Z"
    }
  ]
}
~~~

### 14.3 Penulisan atomik

1. Tulis ke settings.json.tmp.
2. fsync bila tersedia.
3. Rename ke settings.json.
4. Jika rename gagal, pertahankan file lama dan laporkan.

### 14.4 Migrasi

schema_version naik satu per perubahan yang tidak kompatibel. Migrasi berurutan 1 -> 2 -> 3, bukan lompat langsung. Selalu simpan backup sebelum migrasi.

## 15. Struktur workspace Rust

Rekomendasi workspace:

~~~
pino/
  Cargo.toml
  crates/
    pino-core/        # NoteId, NoteSet, settings, validasi
    pino-audio/       # engine, voice, sample, reverb, resampler
    pino-audio-io/    # cpal, device, stream lifecycle
    pino-input/       # keyboard, pointer normalization, midi
    pino-storage/     # json, atomic write, migration
    pino-ui/          # egui screens, widgets, theme
    pino-app/         # binary, orchestration
  assets/
    samples/
    licenses/
  tests/
    fixtures/
~~~

Untuk tim satu orang, workspace bisa disederhanakan menjadi satu crate dengan modul, tetapi batas modul tetap dijaga. Jangan membuat crate baru sebelum ada kebutuhan nyata.

## 16. Kontrak modul

### pino-core

~~~rust
pub struct NoteId(u8);
pub struct NoteSet { id: NoteSetId, name: String, notes: BTreeSet<NoteId>, built_in: bool }
pub struct Settings { ... }
pub fn note_name(id: NoteId) -> &'static str;
pub fn is_black(id: NoteId) -> bool;
~~~

Tidak bergantung pada UI, audio, atau OS.

### pino-audio

~~~rust
pub trait SampleSource: Send + Sync {
    fn sample(&self, note: u8, layer: VelocityLayer) -> Option<&Sample>;
}

pub struct Engine { voices: VoicePool, reverb: Reverb, ... }
impl Engine {
    pub fn process(&mut self, output: &mut [f32], channels: usize);
    pub fn handle(&mut self, cmd: AudioCommand);
}
~~~

Tidak mengetahui egui atau cpal.

### pino-audio-io

~~~rust
pub struct AudioHost { ... }
impl AudioHost {
    pub fn start(&mut self, config: AudioConfig, engine: Engine) -> Result<(), AudioError>;
    pub fn stop(&mut self);
    pub fn devices(&self) -> Vec<DeviceInfo>;
}
~~~

Menangani cpal dan konversi format.

### pino-storage

~~~rust
pub fn load_settings(path: &Path) -> LoadResult<Settings>;
pub fn save_settings(path: &Path, settings: &Settings) -> Result<(), StorageError>;
~~~

Tidak mengetahui UI.

## 17. Penanganan error

Gunakan thiserror untuk error domain, anyhow hanya di boundary aplikasi. Jangan memakai unwrap() di jalur runtime yang dapat gagal karena input pengguna atau device.

Kategori error:

- AudioError: device tidak tersedia, format tidak didukung, stream gagal.
- StorageError: permission, disk penuh, JSON rusak.
- MidiError: inisialisasi, perangkat hilang.
- SampleError: file hilang, format salah, checksum gagal.

Setiap error harus punya:

1. Pesan pengguna yang singkat.
2. Tindakan yang mungkin.
3. Detail teknis di log.

## 18. Pengujian

### Unit

- Nama note dan oktaf untuk seluruh 128 MIDI.
- Natural 14 tepat 14 nada dan urut.
- Validasi note set (duplikat, kosong, batas).
- Kurva velocity monotonik.
- Migrasi JSON.
- Parser MIDI untuk note-on/off, velocity 0, CC64, CC123.

### Integration

- Render engine offline ke buffer dan cek tidak ada NaN/Inf.
- Polyphony 32 tanpa clipping berlebih.
- Voice stealing menghasilkan fade, bukan diskontinuitas.
- Load/save settings dengan file rusak.

### Audio quality

- Uji klik dengan sinyal impulse dan analisis discontinuity.
- Ukur peak dan RMS pada kombinasi akor.
- Uji sample rate 44,1 kHz dan 48 kHz.
- Uji buffer 128/256/512 dan hitung xrun.

### Manual

- Main 30 menit dengan mouse, keyboard, dan MIDI.
- Cabut perangkat MIDI saat note ditahan.
- Cabut headphone/output saat bermain.
- Ubah device saat sustain aktif.
- Buka/tutup panel berulang.

## 19. Build dan distribusi

- cargo build --release untuk Windows, macOS, Linux.
- Windows: installer MSIX atau Inno Setup; code signing diperlukan untuk distribusi luas.
- macOS: .app + notarization; audio device permission tidak diperlukan untuk output, tetapi MIDI mungkin memerlukan izin.
- Linux: AppImage atau paket distro; audio backend PipeWire/PulseAudio.
- Asset sample disertakan di resource bundle, bukan diunduh saat pertama kali.
- Simpan checksum manifest untuk mendeteksi asset rusak.

## 20. Keputusan teknis yang disarankan

| Area | Pilihan MVP | Alasan | Alternatif jika gagal |
|---|---|---|---|
| Bahasa | Rust stable | Keamanan memori, performa, satu binary | C++ dengan framework audio matang |
| GUI | eframe/egui | Cepat, cross-platform, cukup untuk satu layar | Slint, iced |
| Audio | cpal | API rendah, kontrol buffer | miniaudio via FFI |
| MIDI | midir | Ringan, cross-platform | raw OS MIDI |
| Sample decode | hound untuk WAV | Sederhana, tanpa dependensi berat | symphonia untuk format lain |
| Komunikasi | rtrb | Lock-free, realtime-safe | crossbeam bounded |
| Serialization | serde + serde_json | Standar, mudah diaudit | bincode |
| Logging | tracing + rolling file | Terstruktur, fleksibel | log + simplelog |
| Reverb | Freeverb | Kecil, realtime-safe | convolution |
| Installer | Inno Setup / cargo-bundle | Matang | MSIX |

## 21. Hal yang tidak boleh dilakukan

- Jangan memanggil println! di audio callback.
- Jangan mengalokasikan Vec saat note-on.
- Jangan mengunci Mutex di audio thread.
- Jangan membaca file sample di callback.
- Jangan memakai HashMap dengan hasher nondeterministik di jalur panas jika bisa memakai array.
- Jangan menyimpan sample sebagai Arc<Vec<f32>> lalu meng-clone per voice; simpan indeks/pointer stabil.
- Jangan menganggap semua device mendukung 48 kHz f32.
- Jangan merender 88 tuts pada MVP hanya karena "lebih lengkap".
- Jangan menambahkan fitur rekaman sebelum fondasi audio stabil.
