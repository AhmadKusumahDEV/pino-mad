# P3-005 — Panel MIDI: daftar perangkat, pilihan, dan refresh

**Status:** Todo
**Fase:** P3
**Depends on:** P3-002, P2-006
**Handoff:** `handoffs/P3-005.md`
**Estimasi:** 1 hari

## Tujuan

Menambahkan bagian MIDI di panel pengaturan sesuai docs/02 §3.2 dan FR-MIDI-001/002/005: daftar
perangkat input MIDI, status koneksi, pilihan perangkat yang disimpan, serta tombol refresh.
Logika pemilihan, hot-plug, reconnect, dan penggabungan event sudah selesai di P3-002; task ini
hanya lapisan panel pengaturan dan penyimpanan pilihan.

## Konteks wajib

- `docs/02-functional-requirements.md` FR-MIDI-001, FR-MIDI-002, FR-MIDI-005, FR-SET-003,
  FR-SET-004, §3.2.
- `handoffs/P3-002.md` bagian antarmuka untuk P3-005.
- `crates/pino-ui/src/settings_panel.rs`, `contracts.rs`, `app.rs`, `strings.rs`.
- `crates/pino-app/src/midi.rs`, `audio.rs`, `settings.rs`, `main.rs`.

## Scope file

- `crates/pino-ui/src/settings_panel.rs`, `contracts.rs`, `app.rs`, `strings.rs`, test panel/MIDI.
- `crates/pino-app/src/midi.rs`, `audio.rs`, `settings.rs`, `main.rs`.
- `tasks/P3-005-midi-panel.md`, `tasks/README.md`, traceability/roadmap, handoff, ADR baru.

Di luar scope: mengubah parser/engine/callback audio, multi-device aktif, MIDI clock, mod wheel,
pitch bend, dan CI. `pino-ui` tetap tidak mengenal midir.

## Langkah

1. Tambahkan antarmuka kecil di `pino-ui`/`pino-app` untuk membaca daftar port MIDI, memilih
   nama perangkat, dan meminta **reconnect paksa** sambungan yang sedang aktif; pertahankan
   `MidiBackend`/`MidiCoordinator` agar dapat diuji dengan perangkat palsu.
2. Tampilkan bagian MIDI di panel pengaturan: daftar nama perangkat, status terhubung/terputus/tidak
   ada, instruksi singkat bila kosong, dan tombol refresh.
3. Hubungkan pilihan ke `input.midi_device` lewat `SettingsControl`/`AutoSave` tanpa menulis
   `settings.json` saat hanya memakai perangkat pertama secara otomatis.
4. Saat pilihan berubah, minta thread MIDI menyambung ulang ke nama itu. Tombol refresh harus
   menyambung ulang sambungan yang sedang aktif (bukan hanya memindai): bila `Connected`, tutup
   sambungan lama dengan aman (lepas nada/sustain device itu dan pakai nomor device baru) lalu
   sambungkan ulang ke port pilihan. Pemindaian otomatis saat fokus kembali tetap **tidak**
   memutus sambungan aktif.
5. Tambahkan test headless panel dengan backend palsu (termasuk refresh saat `Connected` dan kabel
   goyang yang kembali sebelum 1 detik) dan perbarui dokumen/handoff.

## Acceptance criteria

- Panel MIDI menampilkan daftar perangkat input dan status koneksi; tanpa perangkat menampilkan
  instruksi singkat, bukan error.
- Pengguna dapat memilih satu perangkat aktif; pilihan disimpan dan dipakai saat startup
  berikutnya; nama tersimpan yang hilang tidak memakai perangkat lain.
- Tombol refresh memindai ulang perangkat; bila sambungan sedang aktif, tombol itu menyambung ulang
  sambungan tersebut (sambungan lama ditutup aman, event device lama diabaikan, nada/sustain lama
  dilepas) sehingga kabel yang goyang (cabut lalu colok lagi <1 detik sehingga port dengan id sama
  langsung terlihat kembali) dapat dipulihkan. Pemindaian otomatis saat fokus kembali tetap tidak
  memutus sambungan aktif.
- Semua perubahan status meminta repaint dan tidak ada repaint terus-menerus saat diam.
- Test tanpa perangkat nyata lulus; verifikasi perangkat nyata dan visual oleh orkestrator/user.

## Catatan penting — cabut-colok cepat

Polling port memakai id port yang stabil. Kabel yang goyang (dicabut lalu dicolok lagi dalam waktu
kurang dari ±1 detik) bisa tidak terdeteksi karena port dengan id yang sama sudah terlihat kembali
saat pemeriksaan berikutnya; sambungan lama sebenarnya sudah mati tetapi statusnya masih
"terhubung". Karena itu tombol refresh di panel harus menyambung ulang sambungan yang aktif, bukan
hanya memindai daftar. Sebaliknya, pemindaian otomatis saat fokus window kembali tetap tidak boleh
memutus sambungan yang sedang aktif (perilaku P3-002 dipertahankan).

## Verifikasi

~~~powershell
cargo test -p pino-ui
cargo test -p pino-app
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release -p pino-app
~~~

## Batas

- Jangan menambah crate di luar daftar AGENTS.md §9 (midir sudah disetujui).
- Jangan mengubah engine, callback audio, atau parser MIDI.
- Jangan menambahkan multi-device aktif, MIDI clock, mod wheel, atau pitch bend.

## Handoff

Sebutkan antarmuka daftar/pilihan, perilaku refresh, bukti test panel tanpa perangkat, dan hal yang
belum diuji.
