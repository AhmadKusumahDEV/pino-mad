# P5-002 — Preset Suara

**Status:** Todo
**Fase:** P5
**Depends on:** P1-005
**Handoff:** `handoffs/P5-002.md`
**Estimasi:** 2 hari

## Tujuan

Memberi tiga karakter suara tanpa menambah bank sample baru.

## Konteks wajib

- `docs/01-product-requirements.md` bagian 7.2.
- `docs/06-audio-deep-dive.md` bagian 8, 12.

## Scope file

- `crates/pino-audio/src/preset.rs`
- `crates/pino-ui/src/preset_picker.rs`
- `crates/pino-audio/tests/preset.rs`

## Langkah

1. Definisikan Bright, Warm, Soft.
2. Ubah hanya parameter yang sudah ada: gain, filter sederhana, reverb.
3. Pastikan perpindahan preset tidak memotong voice.
4. Simpan preset terakhir.
5. Uji A/B secara manual.

## Acceptance criteria

- Tiga preset dapat dipilih.
- Perpindahan tidak menimbulkan klik.
- Tidak ada sample baru.
- Pengaturan bertahan setelah restart.

## Verifikasi

~~~powershell
cargo test -p pino-audio preset
cargo run -p pino-app
~~~

## Batas

- Jangan menambahkan IR.
- Jangan menambahkan EQ kompleks.
- Jangan mengubah sample bank.

## Handoff

Sertakan deskripsi karakter tiap preset dan hasil dengar.

