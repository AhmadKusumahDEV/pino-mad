# Audio dan Sound Design — Pino

## 1. Mengapa bagian ini perlu dipahami dalam

Piano digital bukan sekadar memutar file saat tombol ditekan. Yang membuatnya terasa seperti piano adalah hubungan antara empat hal:

1. **Sample** yang direkam dengan baik.
2. **Pemetaan nada** yang tepat, tanpa transpose yang merusak timbre.
3. **Envelope dan gain** yang membuat serangan dan pelepasan terasa natural.
4. **Waktu** yang cukup cepat sehingga jari terasa terhubung dengan suara.

Kesalahan pada salah satu bagian akan terdengar jelas, bahkan jika UI terlihat bagus. Dokumen ini menjelaskan rantai sinyal, rumus, default yang disarankan, dan cara mengujinya.

## 2. Anatomi suara piano

Satu nada piano memiliki beberapa fase:

- **Attack:** palu menyentuh senar. Sangat singkat, kaya harmonik, dan menentukan karakter.
- **Body:** senar bergetar dan resonansi soundboard terbentuk. Bagian ini paling terasa dalam 200–800 ms pertama.
- **Decay:** energi berkurang perlahan. Nada rendah biasanya bertahan lebih lama daripada nada tinggi.
- **Release:** setelah tuts dilepas, damper menekan senar. Tidak instan; ada ekor suara 100–400 ms.
- **Sympathetic resonance:** senar lain ikut bergetar. Ini yang membuat piano terdengar "hidup", tetapi mahal untuk disimulasikan.

Sample piano yang baik sudah mengandung attack dan body. Engine kita menambahkan envelope, release, dan reverb. Jangan menambahkan attack sintetis panjang di atas sample karena akan terdengar seperti organ, bukan piano.

## 3. Sample atau sintesis

| Pendekatan | Kelebihan | Kekurangan | Cocok untuk |
|---|---|---|---|
| Sample | Natural, cepat terdengar bagus | Ukuran, lisensi, rekaman | MVP Pino |
| Sintesis fisik | Kecil, parameter bebas | Sulit terdengar seperti piano | Eksperimen |
| Hybrid | Fleksibel | Kompleks | Fase jauh |

Keputusan Pino: sample untuk suara utama. Sintesis hanya untuk test tone dan diagnostik.

## 4. Rantai sinyal

~~~
Input (velocity)
   ↓
Sample selection (note + layer)
   ↓
Voice envelope (attack, decay, release)
   ↓
Voice gain + pan
   ↓
Dry bus ─────────────┐
   ↓                 │
Reverb send → Reverb ┘
   ↓
Master gain
   ↓
Soft limiter
   ↓
Device output
~~~

Setiap tahap punya fungsi berbeda. Jangan mencampur velocity, layer, dan volume menjadi satu angka karena hasilnya sulit dikalibrasi.

## 5. Nada, frekuensi, dan tuning

Standar: A4 = 440 Hz, MIDI note 69.

~~~
f(n) = 440 * 2^((n - 69) / 12)
~~~

Contoh:

| Nada | MIDI | Frekuensi |
|---|---:|---:|
| C4 | 60 | 261,63 Hz |
| A4 | 69 | 440,00 Hz |
| C5 | 72 | 523,25 Hz |
| B5 | 83 | 987,77 Hz |

Gunakan MIDI number sebagai sumber kebenaran. Nama nada adalah hasil turunan. Jika sample direkam dari piano yang tidak persis 440 Hz, lakukan tuning di load time atau gunakan sample yang sudah disetel.

## 6. Sample rate dan bit depth

- **Sample rate** menentukan frekuensi tertinggi yang dapat direpresentasikan. 48 kHz cukup untuk piano.
- **Bit depth** menentukan dynamic range dan noise floor. 24-bit untuk master; 16-bit dapat dipakai untuk distribusi jika noise floor masih dapat diterima.
- **Internal engine:** f32.
- **Disk:** WAV PCM 16/24-bit.

Mengapa 48 kHz:

- Umum pada perangkat modern.
- Lebih mudah menyamakan dengan device.
- Tidak membuang bandwidth untuk 96 kHz yang tidak dibutuhkan MVP.

Jika device hanya mendukung 44,1 kHz, resample sample sekali saat load. Jangan resample per callback.

## 7. Buffer dan latency

Latency buffer:

~~~
buffer_ms = buffer_frames / sample_rate * 1000
~~~

| Buffer | 44,1 kHz | 48 kHz |
|---:|---:|---:|
| 128 | 2,90 ms | 2,67 ms |
| 256 | 5,80 ms | 5,33 ms |
| 512 | 11,61 ms | 10,67 ms |

Total latency bukan hanya buffer. Ada input polling, antrean, driver, dan output device. Angka realistis di laptop:

- Buffer 128: 8–15 ms, risiko xrun tinggi.
- Buffer 256: 10–20 ms, titik seimbang MVP.
- Buffer 512: 18–30 ms, lebih aman tetapi mulai terasa.

Target MVP: p95 ≤ 20 ms pada buffer 256. Jika tidak tercapai, optimalkan callback sebelum menurunkan buffer.

## 8. Gain staging

Gunakan desibel untuk kontrol pengguna, tetapi simpan nilai internal sebagai gain linear.

~~~
linear = 10^(dB / 20)
dB = 20 * log10(linear)
~~~

Default yang disarankan:

- Sample peak: -3 dBFS.
- Voice gain maksimum: -6 dB.
- Master: -6 dB.
- Reverb wet: 0,15–0,20.

Headroom penting karena 10 nada dapat berbunyi bersamaan. Jika sample sudah -0,1 dBFS dan 10 voice dijumlahkan, clipping hampir pasti terjadi.

Limiter sederhana:

~~~
out = tanh(x * drive) / tanh(drive)
~~~

Gunakan sebagai pengaman, bukan alasan mengabaikan gain staging.

## 9. Velocity

Velocity bukan sekadar volume. Pada piano, tekanan mengubah timbre: palu memukul lebih keras menghasilkan harmonik berbeda. Karena itu sample dipisah per layer.

Normalisasi:

~~~
x = velocity / 127
~~~

Kurva yang disarankan:

| Kurva | Rumus | Efek |
|---|---|---|
| Soft | x^0,70 | Velocity rendah lebih terdengar |
| Linear | x | Netral |
| Hard | x^1,40 | Velocity rendah lebih pelan |

Pastikan kurva monotonik dan x=1 menghasilkan 1. Untuk velocity 1, beri gain minimum agar tidak senyap total.

Pemilihan layer:

- Soft: velocity 1–79.
- Hard: velocity 80–127.

Crossfade 8–15 ms dapat mengurangi lompatan timbre, tetapi juga dapat menyebabkan fase saling meniadakan. Uji dengan telinga.

## 10. Envelope

ADSR:

- **Attack:** 0–10 ms. Jangan menutupi attack sample.
- **Decay:** 0–200 ms.
- **Sustain:** 0,7–1,0.
- **Release:** 180–450 ms, default 260 ms.

Untuk sample one-shot, envelope lebih sederhana: gain awal 1, lalu release saat note-off. Untuk sample loop, envelope sustain menahan loop sampai note-off.

Smoothing:

~~~
alpha = 1 - exp(-1 / (tau * sample_rate))
current += (target - current) * alpha
~~~

Gunakan tau 10–30 ms untuk volume dan 20–50 ms untuk reverb wet.

## 11. Loop dan sustain

Piano alami tidak memiliki loop, tetapi sample panjang mahal. Ada tiga pilihan:

1. **One-shot 3–4 detik:** sederhana, cocok untuk MVP. Sustain dibatasi oleh panjang sample.
2. **Loop body:** sample memiliki loop di bagian decay; dapat menahan lebih lama.
3. **Model resonansi:** paling realistis, paling mahal.

Rekomendasi MVP:

- Gunakan one-shot 3–4 detik untuk semua nada.
- Batas sustain efektif 3–4 detik, bukan 8 detik.
- Jika ingin sustain 8 detik, tambahkan loop body yang diuji bebas klik.

Ini penting agar dokumentasi tidak menjanjikan sustain yang tidak didukung sample.

## 12. Reverb

Reverb membuat piano terdengar berada di ruangan. Untuk MVP:

- Algoritmik Freeverb.
- Wet default 0,18.
- Decay 1,2–1,8 detik.
- Damping 0,35.
- Room size 0,55.

Mengapa bukan IR:

- IR convolution lebih realistis tetapi membutuhkan FFT dan CPU.
- IR yang buruk terdengar seperti ruangan palsu.
- Algoritmik cukup untuk satu piano dan lebih mudah diubah.

Parameter pengguna cukup satu slider "Ruang" 0–100%. Jangan membuka semua parameter internal.

## 13. Polyphony dan voice stealing

32 voice cukup untuk:

- 10 jari.
- Sustain pedal.
- Tail note yang masih berbunyi.

Saat penuh:

1. Pilih voice release dengan gain terendah.
2. Jika tidak ada, pilih voice tertua.
3. Fade out 5–10 ms.
4. Mulai voice baru.

Jangan memotong voice secara instan. Diskontinuitas gain adalah penyebab klik yang paling umum.

## 14. Parameter yang dilihat pengguna

MVP:

- Volume master: -60 sampai 0 dB, default -6 dB.
- Ruang/reverb: 0–100%, default 18%.
- Sensitivitas velocity: Soft, Linear, Hard.
- Velocity keyboard komputer: 0,1–1,0, default 0,72.

MVP 1.5:

- Bright/Warm/Soft.
- Reverb lebih detail.
- Mod wheel sebagai reverb send.

Jangan menampilkan sample rate, buffer, dan latency sebagai angka besar di layar utama. Letakkan di panel audio lanjutan.

## 15. Cara menguji kualitas suara

### Test nada tunggal

- Mainkan setiap nada dari C4 sampai B5.
- Pastikan tidak ada nada yang lebih pelan/keras secara ekstrem.
- Dengarkan loop dan release.

### Test akor

- C mayor, A minor, F mayor, G mayor.
- 10 nada bersamaan.
- Pastikan tidak clipping.

### Test transisi

- Velocity 79 ke 80.
- Note-off saat sample panjang.
- Voice stealing saat 40 note.
- Sustain on/off.

### Test perangkat

- Speaker laptop.
- Headphone.
- Audio interface eksternal.
- 44,1 kHz dan 48 kHz.

## 16. Kesalahan umum

1. Menjumlahkan 32 sample tanpa headroom.
2. Memotong sample saat note-off tanpa fade.
3. Memakai attack sintetis panjang di atas sample piano.
4. Menganggap velocity hanya volume.
5. Meresample di audio callback.
6. Mengalokasikan voice saat note-on.
7. Memakai loop tanpa crossfade.
8. Menjanjikan sustain lebih panjang daripada sample.
9. Menguji hanya dengan headphone mahal.
10. Menilai latency dari perasaan, bukan pengukuran.

## 17. Eksperimen yang disarankan di Phase 0

1. Bandingkan 2 layer dan 3 layer pada C4, E4, G4, C5.
2. Ukur peak setiap sample.
3. Coba one-shot dan loop body.
4. Rekam loop sederhana dengan piano MIDI.
5. Ukur latency buffer 128/256/512.
6. Dengar reverb wet 0, 0,18, dan 0,35.

Hasil eksperimen menentukan default final. Jangan mengunci angka sebelum mendengar sample sebenarnya.
