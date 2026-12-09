# Hasil Spike Audio — P0-002

Spike: `spikes/audio_spike` (`cargo run -p audio_spike`). Sine 440 Hz, amplitudo 0,1, 3 detik per tes, fade-in/out linear 10 ms, cpal 0.18.2, build debug.

## Ringkasan

~~~text
Tanggal:     2026-12-09
Perangkat:   laptop target user, Windows 11 Home Single Language 10.0.26300
Device:      Headphones (Realtek(R) Audio) — headset kabel 3,5 mm
             (juga berjalan di Speakers (Realtek(R) Audio) sebelum headset dicolok)
Backend:     WASAPI shared mode (host default cpal)
Sample rate: 44.100 Hz dan 48.000 Hz — keduanya berhasil; default device 48.000 Hz
Format:      f32, 2 channel
Buffer:      BufferSize::Default; device hanya menawarkan 441 frame @44,1 kHz dan
             480 frame @48 kHz (periode tetap 10,00 ms)
Durasi:      3 detik per rate + 0,5 detik ekor sunyi
Drop-out:    0 callback terlambat, 0 error xrun, 0 error stream (kedua rate, kedua device)
Hasil dengar: kedua nada jelas, tanpa putus-putus, klik, atau letupan (dikonfirmasi user
             lewat headset)
~~~

## Log run (headset)

~~~text
Host audio: Wasapi
Device output: Headphones (Realtek(R) Audio)
Konfigurasi default: SupportedStreamConfig { channels: 2, sample_rate: 48000, buffer_size: Range { min: 480, max: 480 }, sample_format: F32 }

=== Tes 44100 Hz ===
Konfigurasi dipakai (buffer diminta: Default): SupportedStreamConfig { channels: 2, sample_rate: 44100, buffer_size: Range { min: 441, max: 441 }, sample_format: F32 }
Memainkan sine 440 Hz, amplitudo 0.1, 3 detik...
Callback: 350 | frame/callback: min 441 (~10.00 ms), maks 1036
Callback terlambat (>2x buffer): 0 | error xrun: 0 | error stream lain: 0

=== Tes 48000 Hz ===
Konfigurasi dipakai (buffer diminta: Default): SupportedStreamConfig { channels: 2, sample_rate: 48000, buffer_size: Range { min: 480, max: 480 }, sample_format: F32 }
Memainkan sine 440 Hz, amplitudo 0.1, 3 detik...
Callback: 350 | frame/callback: min 480 (~10.00 ms), maks 1056
Callback terlambat (>2x buffer): 0 | error xrun: 0 | error stream lain: 0

Selesai: 2 dari 2 tes berbunyi.
~~~

Run dengan `Speakers (Realtek(R) Audio)` menghasilkan angka yang sama (350 callback, 441/480 frame, 0 terlambat, 0 xrun), tetapi tidak didengarkan.

## Cara membaca angka xrun

- **Callback terlambat**: jeda antar-callback (timestamp `OutputCallbackInfo`) lebih dari 2× durasi buffer callback tersebut. Ini heuristik sederhana, bukan xrun dari driver.
- **Error xrun / error stream lain**: dihitung dari error callback cpal (`ErrorKind::Xrun` vs lainnya).
- Semua counter memakai `AtomicU64` (`Relaxed`); callback tidak mengalokasi, tidak mengunci, dan tidak mencetak.

## Temuan

1. **Buffer 256 frame tidak tersedia di WASAPI shared mode.** Device Realtek hanya menawarkan satu ukuran periode (441/480 frame = 10 ms). Asumsi default 256 frame di `docs/03-technical-architecture.md` §9 tidak dapat dipakai lewat host default; latency buffer minimum di jalur ini ≈ 10 ms. Perlu diputuskan di P1-006/P4 (terima 10 ms, atau uji WASAPI exclusive/ASIO).
2. **Callback dengan frame lebih besar (1036/1056)** muncul pada hitungan maksimum. Kemungkinan besar callback pertama yang mengisi buffer WASAPI penuh; tidak terdengar dan tidak memicu counter terlambat. Belum dibuktikan per callback.
3. Device default memakai f32 di kedua rate, sehingga konversi i16/u16 tidak dibutuhkan di mesin ini. Spike sengaja hanya menerima f32 dan mencetak pesan "Dilewati" bila rate tidak tersedia dalam f32.

## Belum diuji

- Jalur "tanpa device output" belum dijalankan secara fisik (tidak ada device yang dinonaktifkan). Kodenya mengembalikan pesan `Galat: tidak ada device output audio. Sambungkan speaker/headphone ...` dan exit code 1 tanpa `unwrap()`/`expect()`.
- Build release, Bluetooth/USB, perubahan device saat stream berjalan, dan durasi panjang (soak).
