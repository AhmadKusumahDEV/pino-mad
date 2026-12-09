# Strategi Platform: Desktop, APK, dan Website

## 1. Klarifikasi istilah

Permintaan menyebut "APK" dan "app desktop". Keduanya platform berbeda:

- **Desktop** menjalankan binary Rust langsung dengan window dan audio device OS.
- **APK Android** adalah paket aplikasi yang diinstal di Android, memakai Activity, NDK, dan audio API Android.

Rust dapat dipakai untuk keduanya, tetapi APK tidak dihasilkan otomatis dari build desktop. Perlu target Android, Gradle project, dan backend audio Android.

## 2. Rekomendasi urutan

1. **MVP desktop Windows**.
2. Validasi suara dan latency.
3. **MVP 2 desktop** dengan custom note set.
4. **Android** setelah desktop stabil.
5. **Website** terakhir, hanya jika ada permintaan pasar.

Alasan:

- Desktop paling cepat membuktikan engine audio.
- Android menambah lifecycle, permission, touch, dan audio backend berbeda.
- Website menambah batasan browser dan tidak menyelesaikan masalah utama.

## 3. Apakah Rust cukup untuk APK?

**Ya untuk logika dan audio inti**, dengan syarat:

- UI memakai toolkit yang mendukung Android.
- Audio memakai backend Android seperti oboe/AAudio.
- Build memakai Android NDK dan Gradle.
- Layout touch dirancang terpisah.

Egui memiliki fitur Android eksperimental. Untuk aplikasi piano sederhana, ini bisa dicoba. Jika aksesibilitas dan input Android menjadi rumit, UI Android dapat memakai Kotlin/Jetpack Compose dengan inti Rust lewat JNI. Itu tetap "Rust untuk engine", tetapi bukan UI Rust murni.

## 4. Pilihan arsitektur Android

### Opsi A — Rust UI (egui) untuk Android

Kelebihan:

- Satu codebase UI.
- Prototipe cepat.

Kekurangan:

- Dukungan Android masih eksperimental.
- Input touch, back button, lifecycle, dan keyboard virtual perlu pengujian.
- Ukuran binary dan startup perlu diukur.

Cocok jika prioritas adalah eksperimen cepat.

### Opsi B — UI Kotlin + inti Rust

Kelebihan:

- UI Android native dan aksesibilitas lebih baik.
- Audio Rust tetap dipakai lewat JNI.
- Perilaku lifecycle lebih matang.

Kekurangan:

- Dua bahasa dan dua build system.
- Perlu bridge JNI yang hati-hati.

Cocok jika Android adalah target serius.

### Opsi C — WebView/Tauri

Kelebihan:

- Cepat untuk tim web.
- UI fleksibel.

Kekurangan:

- Audio latency tidak konsisten.
- Bertentangan dengan preferensi desktop native.

Tidak disarankan untuk MVP.

## 5. Backend audio Android

cpal mendukung Android melalui backend yang tersedia, tetapi untuk latency rendah dan kontrol yang lebih baik, **oboe** (AAudio/OpenSL ES) adalah pilihan khusus Android.

Rekomendasi:

- Desktop: cpal.
- Android: oboe di balik trait AudioBackend.
- Engine audio tidak berubah.

Ini menjaga pino-audio bebas platform.

## 6. Yang harus diubah untuk Android

- Layout keyboard: tinggi tombol lebih besar, safe area, orientasi.
- Input: multi-touch wajib, tidak ada keyboard fisik default.
- Audio focus: pause saat aplikasi ke background.
- Permission: tidak ada permission audio untuk output; MIDI USB memerlukan penanganan khusus.
- Storage: scoped storage, bukan path desktop.
- Lifecycle: simpan pengaturan saat pause.
- Packaging: AAB untuk Play Store, APK untuk distribusi langsung.
- Ukuran: asset sample perlu dikompresi atau diunduh terpisah.

## 7. Risiko Android

| Risiko | Dampak | Mitigasi |
|---|---|---|
| Latency audio tidak stabil | Piano terasa lambat | Uji oboe/AAudio, buffer dinamis |
| UI egui belum matang | Input dan lifecycle bermasalah | Evaluasi Kotlin UI |
| Ukuran APK besar | Adopsi turun | Sample mono, kompresi, unduh terpisah |
| Fragmentasi perangkat | Bug sulit direproduksi | Target perangkat minimum dan uji nyata |
| MIDI USB | Kompleksitas izin | Tunda MIDI Android ke fase berikutnya |

## 8. Keputusan yang disarankan

- Jangan menjanjikan APK pada MVP pertama.
- Bangun pino-audio agar tidak bergantung pada cpal.
- Siapkan trait AudioBackend sejak awal.
- Tunda Android sampai engine desktop stabil.
- Jika Android diminta lebih awal, gunakan Kotlin UI + Rust engine, bukan egui Android.

## 9. Estimasi tambahan

| Pekerjaan | Estimasi |
|---|---|
| Target Android dan build | 3–5 hari |
| Backend audio oboe | 4–7 hari |
| Layout touch dan lifecycle | 4–6 hari |
| Packaging dan uji perangkat | 3–5 hari |

Total Android: 2–4 minggu setelah desktop stabil, tergantung pengalaman tim.

## 10. Website

Website bukan jalur utama. Jika nanti dibuat:

- Gunakan Web Audio API.
- Sample lebih kecil.
- Latency bergantung browser.
- Tidak ada akses MIDI native tanpa izin.
- Codebase audio Rust dapat dikompilasi ke WASM, tetapi tidak wajib.

Website sebaiknya menjadi landing page dan demo terbatas, bukan produk utama.
