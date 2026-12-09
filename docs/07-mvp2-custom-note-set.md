# Spesifikasi MVP 2 — Custom Note Set

## 1. Tujuan

MVP 2 memungkinkan pengguna memilih nada sendiri tanpa mengubah engine audio. Fokusnya adalah **note set**, bukan sequencer, rekaman, atau pembelajaran. Pengguna dapat membuat, menyimpan, memuat, dan mengimpor kumpulan nada, lalu memainkannya dengan keyboard yang menyesuaikan.

Contoh use case:

- Latihan C mayor satu oktaf.
- Melodi pentatonik.
- Nada rendah dan tinggi tanpa nada tengah.
- Eksperimen akor dengan nada kres/mol.
- Preset untuk lagu tertentu.

## 2. Batas produk

Termasuk:

- Membuat dan mengedit note set.
- Memilih nada dari C4–B5 chromatic (MIDI 60–83).
- Layout keyboard dengan tuts hitam.
- Menyimpan minimal 20 preset.
- Impor dan ekspor JSON.
- Memetakan tombol komputer ke nada dalam set.

Tidak termasuk:

- Rekaman dan playback.
- Not balok.
- Perubahan sample atau sintesis.
- Nada di luar C4–B5.
- Cloud sync.
- Marketplace preset.

Batas C4–B5 dipilih karena sample yang dipaketkan mencakup 24 nada chromatic tersebut. Memperluas rentang berarti menambah asset, bukan sekadar mengubah UI.

## 3. Model data

~~~rust
struct NoteSet {
    id: Uuid,
    name: String,
    notes: BTreeSet<u8>, // MIDI 60..=83
    built_in: bool,
    created_at: String,
    updated_at: String,
}
~~~

Aturan:

- notes selalu terurut menaik.
- Tidak boleh kosong.
- Maksimum 24 nada.
- Tidak boleh duplikat.
- built-in hanya untuk Natural 14 dan tidak dapat dihapus.
- Nama 1–40 karakter setelah trim.
- ID tidak berubah saat rename.

## 4. State editor

~~~
List -> Editing (dirty) -> Validating -> Saved
                |                |
                +---- Error <----+
                |
                +---- Cancelled -> List
~~~

Aturan:

- Membuka editor dengan note set yang ada menyalin ke draft.
- Perubahan hanya diterapkan saat Simpan.
- Batal mengembalikan draft.
- Jika pengguna menutup editor saat dirty, tampilkan konfirmasi.
- Menghapus preset aktif harus mengalihkan ke Natural 14.

## 5. Alur pengguna

### 5.1 Membuat note set

1. Pengguna membuka Pengaturan > Note Set.
2. Menekan "Buat baru".
3. Memasukkan nama.
4. Memilih nada pada grid chromatic C4–B5.
5. Melihat pratinjau keyboard.
6. Menekan Simpan.
7. Note set muncul di daftar dan dapat diaktifkan.

### 5.2 Mengedit

- Pilih note set.
- Ubah nama atau nada.
- Simpan.
- Jika sedang aktif, keyboard langsung berubah setelah simpan.

### 5.3 Menghapus

- Hanya untuk non-built-in.
- Dialog konfirmasi menyebut nama.
- Jika aktif, beralih ke Natural 14 setelah penghapusan.

### 5.4 Mengganti note set aktif

1. Semua note yang sedang ditekan di-release.
2. Sustain di-reset.
3. Mapping tombol komputer dihitung ulang.
4. Keyboard dirender ulang.
5. Audio engine tidak direstart.

## 6. Layout chromatic

### 6.1 Grid

Setiap oktaf memiliki 7 tuts putih dan 5 tuts hitam. Untuk lebar putih w dan tinggi h:

- Lebar hitam: 0,62w.
- Tinggi hitam: 0,62h.
- Posisi hitam: setelah C, D, F, G, A.

Rumus posisi x tuts hitam relatif awal oktaf:

~~~
C#: 1*w - 0.31*w
D#: 2*w - 0.31*w
F#: 4*w - 0.31*w
G#: 5*w - 0.31*w
A#: 6*w - 0.31*w
~~~

### 6.2 Nada yang tidak dipilih

Ada dua pilihan desain:

- **Slot kosong:** tuts tidak dirender, tetapi ruang tetap ada.
- **Tuts redup:** tuts dirender dengan kontras rendah dan tidak dapat diklik.

Rekomendasi: slot kosong untuk natural yang tidak dipilih, dan tuts hitam hanya dirender jika dipilih. Ini menjaga posisi musik tetap benar tanpa menyesatkan pengguna.

### 6.3 Hit testing

Urutan hit test:

1. Tuts hitam (lapisan atas).
2. Tuts putih.
3. Area kosong.

Jangan memakai urutan render sebagai satu-satunya penentu hit test. Hitung area secara eksplisit agar tuts hitam tidak "mencuri" klik area putih di luar bentuknya.

### 6.4 Lebar minimum

- Tuts putih minimal 32 px.
- Tuts hitam minimal 20 px.
- Jika tidak muat, izinkan scroll horizontal dengan indikator.

## 7. Pemetaan keyboard komputer

Default untuk Natural 14 tetap Z–M dan Q–U.

Untuk note set custom:

- Nada diurutkan menaik.
- Tombol dipetakan dari kiri ke kanan memakai urutan default.
- Jika nada lebih dari 14, gunakan baris tambahan atau shift.
- Jika nada kurang dari 14, tombol sisanya tidak aktif.

Aturan konflik:

- Satu tombol hanya untuk satu nada.
- Pengguna dapat memetakan ulang di MVP 2.1.
- Konflik ditampilkan sebelum simpan.

## 8. Validasi dan pesan error

| Kondisi | Pesan |
|---|---|
| Nama kosong | "Nama note set tidak boleh kosong." |
| Nama > 40 | "Nama maksimal 40 karakter." |
| Nada kosong | "Pilih minimal satu nada." |
| Nada > 24 | "Maksimal 24 nada per note set." |
| Nada di luar rentang | "Nada harus berada di C4–B5." |
| Duplikat | "Nada yang sama dipilih lebih dari sekali." |
| File impor rusak | "File note set tidak valid." |
| File terlalu besar | "File terlalu besar (maksimal 256 KB)." |

Pesan harus menyebut tindakan, bukan hanya kesalahan.

## 9. Format impor dan ekspor

~~~json
{
  "schema_version": 1,
  "exported_at": "2026-12-09T10:00:00Z",
  "note_sets": [
    {
      "name": "Pentatonik C",
      "notes": [60, 62, 64, 67, 69]
    }
  ]
}
~~~

Aturan impor:

- Maksimal 256 KB.
- Maksimal 100 note set per file.
- Nama dan nada divalidasi.
- ID baru dibuat saat impor untuk menghindari konflik.
- Jika nama sama, tambahkan akhiran "(impor)".
- Jangan menimpa preset yang ada tanpa konfirmasi.

## 10. Penyimpanan

File: `notesets.json`.

~~~json
{
  "schema_version": 1,
  "note_sets": []
}
~~~

Penulisan atomik dan backup sebelum migrasi, sama seperti settings. Jangan menyimpan data biner di JSON.

## 11. Integrasi dengan engine

Note set tidak boleh:

- Mengubah sample bank.
- Mengubah sample rate.
- Merestart stream.
- Menghentikan voice yang tidak terkait.

Note set hanya mengubah:

- Daftar note yang dirender.
- Daftar note yang menerima input.
- Mapping tombol.

Saat note dihapus dari set:

- Jika sedang berbunyi, kirim note-off.
- Jika sustain aktif, release tetap mengikuti pedal.

## 12. Test matrix

| Kasus | Harapan |
|---|---|
| 1 nada | Bisa dimainkan, tidak error |
| 24 nada | Semua tampil dan dapat diklik |
| Nada hanya kres | Tuts hitam tampil tanpa natural |
| Nada rendah + tinggi tanpa tengah | Slot kosong tetap menjaga posisi |
| 20 preset | Daftar dan pemuatan stabil |
| File impor 300 KB | Ditolak dengan pesan |
| File impor JSON rusak | Ditolak tanpa crash |
| Hapus preset aktif | Beralih ke Natural 14 |
| Ganti set saat note berbunyi | Tidak ada stuck note |

## 13. Estimasi dan fase

| Paket | Estimasi |
|---|---|
| Model dan validasi | 1 hari |
| Storage dan migrasi | 1–2 hari |
| Editor UI | 2–3 hari |
| Layout chromatic | 2 hari |
| Mapping input | 1 hari |
| Impor/ekspor | 1 hari |
| Test dan perbaikan | 1–2 hari |

Total: 8–12 hari kerja.

## 14. Kriteria selesai

MVP 2 selesai jika:

1. Pengguna dapat membuat, mengedit, menyimpan, dan menghapus note set.
2. Layout chromatic benar dan dapat dimainkan.
3. Mengganti note set tidak menyebabkan stuck note.
4. Impor file rusak ditolak dengan aman.
5. Data bertahan setelah restart.
6. Tidak ada regresi pada MVP.
