# P6-003 — Keyboard Chromatic

**Status:** Todo
**Fase:** P6
**Depends on:** P6-002
**Handoff:** `handoffs/P6-003.md`
**Estimasi:** 2 hari

## Tujuan

Merender tuts hitam dan slot kosong dengan posisi musik yang benar.

## Konteks wajib

- `docs/07-mvp2-custom-note-set.md` bagian 6.
- `docs/03-technical-architecture.md` bagian 12.3.

## Scope file

- `crates/pino-ui/src/keyboard_chromatic.rs`
- `crates/pino-ui/tests/chromatic_layout.rs`

## Langkah

1. Render 7 tuts putih per oktaf.
2. Render tuts hitam dengan lebar 0,62w.
3. Hit test tuts hitam lebih dulu.
4. Render slot kosong untuk natural yang tidak dipilih.
5. Tambahkan scroll horizontal bila perlu.
6. Pastikan label tetap terbaca.

## Acceptance criteria

- Posisi C# relatif C benar.
- Tidak ada area klik bertumpuk.
- Nada yang tidak dipilih tidak dapat dimainkan lewat klik.
- Lebar minimum tuts terpenuhi.

## Verifikasi

~~~powershell
cargo test -p pino-ui chromatic
cargo run -p pino-app
~~~

## Batas

- Jangan mengubah keyboard Natural 14.
- Jangan menambahkan animasi.
- Jangan mengubah engine.

## Handoff

Sertakan screenshot set dengan hanya nada kres.

