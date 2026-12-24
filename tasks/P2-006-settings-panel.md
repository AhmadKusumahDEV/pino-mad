# P2-006 — Panel Pengaturan

**Status:** Done
**Fase:** P2
**Depends on:** P2-004, P2-005
**Handoff:** `handoffs/P2-006.md`
**Estimasi:** 1–2 hari

## Tujuan

Membuat panel pengaturan dari layar untuk mengubah volume, reverb, kurva velocity, kekuatan tekan, label, dan tema; setiap perubahan langsung berlaku dan tersimpan lewat autosave yang sudah ada.

## Konteks wajib

- `AGENTS.md` bagian 3, 4, 5, 6, 7, 10, 12, 13.
- `docs/02-functional-requirements.md` bagian 3.1, 3.2, FR-APP-004, FR-KEY-003, FR-KEY-004, FR-AUD-005, FR-AUD-006, FR-AUD-007, FR-SET-003, FR-SET-004.
- `docs/verification/sample-license.md` dan `assets/manifest.json` bagian awal untuk teks lisensi sample.
- Kode `pino-ui`, `pino-app`, `pino-core::settings`, dan `pino-input::velocity`.

## Scope file

- `crates/pino-ui/src/settings_panel.rs` (baru)
- `crates/pino-ui/src/contracts.rs` (baru; re-export kontrak pengaturan)
- `crates/pino-ui/src/app.rs`, `input.rs`, `theme.rs`, `strings.rs`, `lib.rs`, `input` test
- `crates/pino-ui/tests/settings_panel.rs`
- `crates/pino-app/src/settings.rs`, `audio.rs`, `main.rs`
- `tasks/P2-006-settings-panel.md`, tabel task, graph, traceability, roadmap
- `handoffs/P2-006.md`, ADR di `docs/05-decisions-and-risks.md`

Di luar scope: pemilihan perangkat, sample rate, buffer (P3-003); MIDI (P3); panel bantuan lengkap (FR-ONB-002); tombol "Buka pengaturan" di banner error; preset suara; perubahan engine/callback audio, `pino-audio-io`, `pino-storage`, skema settings, dan CI.

## Langkah

1. Perluas kontrak settings (`SoundPreferences`, setter per field, reset, read-only) dan `AudioMessage` untuk volume/reverb; hubungkan ke `AppSettings` dengan AutoSave yang ada.
2. Buat `settings_panel.rs`: layout murni sheet kanan/overlay penuh, format nilai, panel Suara/Tampilan/Tentang, kontrol kustom, read-only note, reset dua langkah + auto-scroll.
3. Pasang tombol "Pengaturan" di top bar; buka/tutup panel lewat X, Escape, klik luar, atau tombol; lepas semua nada saat buka.
4. Isolasi pointer dan fokus panel dari keyboard; terapkan volume/reverb sebelum nada pertama setiap audio siap, termasuk setelah "Coba lagi"; sinkronkan tema, label, kurva, dan kekuatan tekan.
5. Tambah warna panel di `theme.rs`, string di `strings.rs`, dan test headless untuk layout, nilai, kontrol, audio, pointer, fokus, Escape, reset, read-only, serta idle repaint.
6. Perbarui dokumen task, ADR, dan handoff; jalankan seluruh verifikasi dan smoke run.

## Acceptance criteria

- Tombol "Pengaturan" di top bar membuka sheet kanan ±360 px di atas latar diredupkan; window sangat sempit memakai overlay penuh.
- Panel menutup lewat X, Escape, klik luar, atau tombol "Pengaturan" lagi.
- Isi panel Suara (volume -60..0 dB dengan "Bisu" di -60, reverb 0–100%, kurva Lembut/Linear/Keras dengan penjelasan, kekuatan tekan 10–100%), Tampilan (tema, label nada, label tombol), dan Tentang (versi, sumber/lisensi sample, reset dua langkah).
- Semua kontrol bekerja langsung tanpa menutup panel; slider hanya mengirim perintah audio saat nilai berubah; perubahan disimpan lewat AutoSave 500 ms.
- Volume dan reverb diterapkan sebelum nada pertama pada startup dan setelah "Coba lagi"; nada tertunda dikirim sesudahnya; kurva dan kekuatan tekan dipakai sejak nada pertama.
- Pointer di panel, click-outside, drag keluar panel, dan scroll tidak membunyikan nada; membuka panel melepas semua nada; setelah panel tertutup tuts langsung dapat diklik.
- Z–U tetap berbunyi saat panel terbuka bila tidak ada kontrol terfokus; Tab ke kontrol memblokir Z–U; kontrol tidak menahan fokus setelah mouse; tidak ada fokus panel setelah panel ditutup.
- Escape pertama menutup panel tanpa menutup onboarding; Escape dua kali tetap melepas semua nada.
- Mode read-only menampilkan keterangan dan kontrol tetap bekerja untuk sesi.
- Reset memakai `reset_preferences()`, langsung berlaku ke audio/tema/velocity, tersimpan, dan onboarding tidak muncul lagi.
- Tampilan kontras teks ≥4.5:1 dan batas kontrol ≥3:1 di kedua tema; status terpilih tidak hanya warna; tidak ada repaint terus-menerus saat idle; tidak membuat `settings.json` tanpa perubahan.
- `app.rs` di bawah 760 baris dan seluruh verifikasi lulus.

## Verifikasi

~~~powershell
cargo test -p pino-ui
cargo test -p pino-app
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p pino-app
~~~

## Batas

- Jangan mengubah engine, callback audio, `pino-audio-io`, `pino-storage`, skema settings, atau CI.
- Jangan menampilkan grup kosong atau kontrol yang belum berfungsi.
- Tidak ada crate baru.

## Handoff

Lihat `handoffs/P2-006.md`. Screenshot diambil orkestrator.
