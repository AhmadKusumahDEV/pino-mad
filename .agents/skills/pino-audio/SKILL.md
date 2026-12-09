---
name: pino-audio
description: Implement or review Pino's Rust audio engine, sample playback, voice management, gain staging, reverb, and realtime-safe callback. Use for work in pino-audio, voice pools, envelopes, mixing, audio latency, and click/pop debugging.
---

# Pino Audio Skill

Gunakan skill ini untuk setiap perubahan pada engine audio Pino.

## Kapan dipakai

- Menambah atau mengubah voice pool.
- Mengubah envelope, gain, mixer, limiter, atau reverb.
- Menghubungkan cpal atau backend audio lain.
- Mendiagnosis klik, pop, crackle, drop-out, stuck note, atau latency.
- Menulis test offline untuk audio.

## Prinsip wajib

1. Audio callback tidak boleh mengalokasikan memori.
2. Audio callback tidak boleh mengunci mutex.
3. Audio callback tidak boleh membaca file.
4. Audio callback tidak boleh memanggil println!.
5. Semua gain berubah dengan ramp.
6. Voice stealing memakai fade.
7. Note-off selalu diteruskan.
8. Sample rate tidak berubah saat stream berjalan.

## Struktur yang disarankan

~~~text
pino-audio/
  engine.rs      // handle command, process buffer
  voice.rs       // voice state dan render
  sample.rs      // sample bank dan loader
  envelope.rs    // ADSR
  gain.rs        // smoothing
  mixer.rs       // bus dan limiter
  reverb.rs      // Freeverb
  timing.rs      // pengukuran latency
~~~

## Alur satu note

~~~text
NoteOn → pilih sample → ambil voice → set envelope
      → render per blok → note-off → release → return voice
~~~

## Checklist review

- [ ] Tidak ada alloc di jalur callback.
- [ ] Tidak ada lock.
- [ ] Tidak ada I/O.
- [ ] Gain memakai ramp.
- [ ] Stealing memakai fade.
- [ ] Buffer tetap dialokasikan saat startup.
- [ ] Test offline ada.
- [ ] Tidak ada NaN/Inf.
- [ ] Output tidak clipping.

## Debug klik

1. Cari perubahan gain tanpa ramp.
2. Cari voice yang dihentikan instan.
3. Cari sample yang dimulai di tengah.
4. Cari loop tanpa crossfade.
5. Cari perubahan sample rate.
6. Cari event note-off yang hilang.

## Debug latency

1. Pastikan buffer 256.
2. Ukur waktu note-on ke blok output.
3. Cek apakah UI menunggu frame berikutnya.
4. Cek apakah ada lock di callback.
5. Cek apakah driver menambah latency.
6. Coba buffer 512 untuk memastikan masalah buffer.

## Aturan test

- Render offline ke Vec<f32>.
- Jangan butuh perangkat audio di CI.
- Uji 44,1 kHz dan 48 kHz.
- Uji 32 voice.
- Uji gain mute.
- Uji bypass reverb.

## Batas

- Jangan menambahkan convolution/FFT pada MVP.
- Jangan menambahkan rekaman.
- Jangan menambahkan plugin host.
- Jangan mengubah sample bank untuk memperbaiki UI.



