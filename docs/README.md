# Dokumentasi Perencanaan Pino

Paket ini menjelaskan produk, kebutuhan fungsional, arsitektur, dan rencana eksekusi Pino. Urutan baca yang disarankan:

| Dokumen | Fungsi | Pembaca utama |
|---|---|---|
| [01-product-requirements.md](01-product-requirements.md) | PRD: masalah, target pengguna, ruang lingkup, metrik, dan keputusan produk | Founder, product, design, engineering lead |
| [02-functional-requirements.md](02-functional-requirements.md) | FRD: perilaku UI, audio, input, penyimpanan, error, dan acceptance criteria | Engineering, QA, design |
| [03-technical-architecture.md](03-technical-architecture.md) | Arsitektur Rust, model audio, realtime safety, format data, dan pilihan library | Engineering |
| [04-implementation-roadmap.md](04-implementation-roadmap.md) | Fase kerja, definition of done, batas konteks per task, dan urutan eksekusi agent | Engineering lead, developer, agent |
| [05-decisions-and-risks.md](05-decisions-and-risks.md) | ADR ringkas, asumsi, risiko, dan pertanyaan yang ditunda | Semua pemangku kepentingan |
| [06-audio-deep-dive.md](06-audio-deep-dive.md) | Rantai sinyal, tuning, latency, gain staging, velocity, envelope, loop, reverb, dan pengujian suara | Engineering, audio, QA |
| [07-mvp2-custom-note-set.md](07-mvp2-custom-note-set.md) | Spesifikasi editor note set, layout chromatic, validasi, format impor, dan test matrix | Engineering, design, QA |
| [08-initial-code-blueprint.md](08-initial-code-blueprint.md) | Contoh workspace, kontrak modul, dan skeleton kode Rust | Engineering |
| [09-platform-and-apk-strategy.md](09-platform-and-apk-strategy.md) | Jalur desktop, Android/APK, pilihan UI, backend audio, dan website | Founder, engineering |
| [AGENT_HANDBOOK.md](AGENT_HANDBOOK.md) | Ringkasan operasional agent, alur task, dan aturan berhenti | Semua agent |
| [SKILLS.md](SKILLS.md) | Skill proyek dan rekomendasi skill eksternal | Engineering lead, agent |
| [SKILL_INVENTORY.md](SKILL_INVENTORY.md) | Inventaris skill dan status ketersediaan | Engineering lead |
| [verification/README.md](verification/README.md) | Format log verifikasi audio, latency, dan soak test | QA, engineering |

## Ringkasan keputusan

- Produk MVP adalah aplikasi desktop native, bukan website. Rilis pertama Windows; macOS/Linux menyusul dari codebase yang sama.
- Nada MVP adalah 14 nada natural sepanjang C4 sampai B5 (hampir dua oktaf), tanpa nada kres/mol.
- Suara MVP berasal dari sample piano berlisensi yang dipaketkan bersama aplikasi.
- UI MVP memakai `eframe`/`egui`, audio memakai `cpal`, dan MIDI opsional memakai `midir`.
- MIDI keyboard adalah fitur pendukung MVP; keyboard komputer dan klik/touch tetap jalur utama.
- MVP 2 menambahkan editor custom note set, bukan mengubah engine audio sejak awal.
- Semua dokumen memakai istilah "note set" untuk kumpulan nada yang ditampilkan, dan "voice" untuk satu source suara piano.
