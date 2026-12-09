# Playbook Release — Pino

Checklist untuk membawa build dari branch ke rilis.

## 1. Gerbang rilis

- [ ] Semua task P0–P4 berstatus Done.
- [ ] Acceptance criteria MVP di PRD terpenuhi.
- [ ] Lisensi sample terdokumentasi.
- [ ] Build Windows teruji di mesin bersih.
- [ ] Tidak ada crash pada soak test 30 menit.
- [ ] Tidak ada stuck note.
- [ ] Latency p95 ≤ 20 ms atau batasannya didokumentasikan.

## 2. Build

~~~powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p pino-app
~~~

## 3. Artefak

- Installer.
- Checksum.
- Changelog.
- Lisensi sample.
- Panduan troubleshooting audio.
- Catatan known issues.

## 4. Uji instalasi bersih

- [ ] Mesin tanpa Rust.
- [ ] Instalasi berhasil.
- [ ] Aplikasi terbuka.
- [ ] Nada berbunyi.
- [ ] Pengaturan bertahan.
- [ ] Uninstall berjalan.
- [ ] Data pengguna tidak terhapus tanpa konfirmasi.

## 5. Uji audio

- [ ] Speaker internal.
- [ ] Headphone.
- [ ] Audio interface eksternal.
- [ ] Ganti device.
- [ ] Cabut device.
- [ ] Buffer 256.
- [ ] 32 voice.

## 6. Uji input

- [ ] Mouse.
- [ ] Keyboard komputer.
- [ ] Touchscreen bila didukung.
- [ ] MIDI note-on/off.
- [ ] Sustain.
- [ ] Hot-plug.

## 7. Kriteria rollback

Rilis dibatalkan jika:

- Ada crash saat startup di mesin bersih.
- Ada klik/pop yang jelas pada note-off.
- Ada stuck note yang tidak dapat dipulihkan.
- Installer merusak data pengguna.
- Lisensi sample tidak valid.

## 8. Setelah rilis

- Pantau laporan audio.
- Kumpulkan perangkat yang bermasalah.
- Prioritaskan perbaikan latency dan crash sebelum fitur baru.

