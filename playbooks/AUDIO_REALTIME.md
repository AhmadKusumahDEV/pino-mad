# Playbook Audio Realtime — Pino

Panduan operasional untuk pekerjaan audio. Baca sebelum mengubah engine, callback, atau gain.

## 1. Tujuan

Mencegah empat cacat audio yang paling mahal:

1. Klik/pop.
2. Drop-out karena callback melewati tenggat.
3. Suara tidak seimbang karena gain staging.
4. Stuck note karena event hilang.

## 2. Checklist callback

Sebelum merge, jawab:

- [ ] Tidak ada alokasi heap.
- [ ] Tidak ada Mutex atau RwLock.
- [ ] Tidak ada I/O file.
- [ ] Tidak ada println!.
- [ ] Tidak ada channel blocking.
- [ ] Tidak ada decode.
- [ ] Tidak ada perubahan sample rate.
- [ ] Semua loop memiliki batas tetap.

## 3. Alur event

~~~text
UI / MIDI
   ↓
rtrb command queue
   ↓
audio callback
   ↓
voice pool → mixer → reverb → limiter
   ↓
device output
~~~

Event yang hilang harus dicatat. Note-off memiliki prioritas lebih tinggi daripada note-on.

## 4. Gain

- Sample dinormalisasi ke -3 dBFS.
- Voice gain dari velocity.
- Master default -6 dB.
- Reverb wet 0,18.
- Limiter sebagai pengaman.

Gunakan ramp minimal 5 ms untuk voice stealing dan 10 ms untuk master.

## 5. Voice stealing

Urutan:

1. Voice release dengan gain terendah.
2. Voice tertua.
3. Fade 5–10 ms.
4. Mulai voice baru.

Jangan menghentikan voice tanpa ramp.

## 6. Sustain

- Gabungkan semua sumber dengan OR.
- Lepas saat semua sumber off.
- Batas keras 8 detik.
- Sustain efektif mengikuti sample.

## 7. Device

- Jangan membuka device dari audio callback.
- Jangan merestart stream saat note set berubah.
- Saat device hilang, hentikan engine dengan aman dan tampilkan status.
- Saat device berubah, fade out lalu buka ulang.

## 8. Diagnostik

Catat:

- Jumlah voice aktif.
- Peak dan RMS.
- Xrun.
- Event drop.
- Sample rate dan buffer.

Jangan menulis log di callback; kirim snapshot ke UI.

## 9. Test audio

- Impulse untuk diskontinuitas.
- Sine untuk level.
- Akor 10 nada untuk clipping.
- 32 voice untuk CPU.
- 44,1 kHz dan 48 kHz.

## 10. Tanda bahaya

- Klik hanya muncul pada perangkat tertentu: kemungkinan buffer atau format.
- Klik saat note-off: release tidak memakai ramp.
- Klik saat banyak note: voice stealing tidak fade.
- Crackle periodik: callback terlalu lambat.
- Nada salah: mapping sample atau root note.
- Suara pelan: gain staging atau layer.

