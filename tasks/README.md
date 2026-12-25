# Backlog Task Pino

Backlog ini adalah daftar paket kerja yang dapat diambil agent satu per satu. Setiap task punya konteks wajib, langkah, acceptance criteria, perintah verifikasi, dan batas perubahan.

## Cara memakai

1. Baca `AGENTS.md`.
2. Pilih task dengan status `Todo` yang dependency-nya sudah `Done`.
3. Buka file task dan baca hanya konteks wajibnya.
4. Ubah status menjadi `In Progress`.
5. Kerjakan dan verifikasi.
6. Isi handoff, lalu ubah status menjadi `Done` atau `Blocked`.

Jangan mengambil task yang dependency-nya belum selesai.

## Papan status

| ID | Task | Fase | Status | Depends on |
|---|---|---|---|---|
| P0-001 | Bootstrap workspace Rust | P0 | Done | - |
| P0-002 | Spike audio cpal | P0 | Done | P0-001 |
| P0-003 | Lisensi sample dan manifest | P0 | Done | - |
| P0-004 | Lengkapi sample VCSL C4–C6 | P0 | Done | P0-003, P1-002 |
| P1-001 | Model note dan Natural 14 | P1 | Done | P0-001 |
| P1-002 | Sample loader WAV | P1 | Done | P1-001, P0-003 |
| P1-003 | Voice pool dan lifecycle | P1 | Done | P1-002 |
| P1-004 | Envelope, gain, dan mixer | P1 | Done | P1-003 |
| P1-005 | Reverb realtime-safe | P1 | Done | P1-004 |
| P1-006 | Audio host cpal | P1 | Done | P0-002, P1-004 |
| P2-001 | State keyboard dan input sources | P2 | Done | P1-001 |
| P2-002 | Widget keyboard 14 nada | P2 | Done | P2-001 |
| P2-003 | Pointer dan keyboard komputer | P2 | Done | P2-002 |
| P2-004 | Settings persistence | P2 | Done | P0-001 |
| P2-005 | Onboarding dan status audio | P2 | Done | P2-002, P1-006 |
| P2-006 | Panel pengaturan | P2 | Done | P2-004, P2-005 |
| P3-001 | Parser MIDI | P3 | Done | P2-001 |
| P3-002 | Perangkat MIDI | P3 | Done | P3-001, P3-004 |
| P3-003 | Device picker dan buffer | P3 | Todo | P1-006, P2-004, P2-006 |
| P3-004 | Sustain pedal (Spasi + engine) | P3 | Done | P1-004, P2-006 |
| P3-005 | Panel MIDI: daftar, pilihan, refresh | P3 | Todo | P3-002, P2-006 |
| P4-001 | Instrumentasi latency | P4 | Todo | P1-006 |
| P4-002 | Error handling dan recovery | P4 | Todo | P2-004, P3-003 |
| P4-003 | Packaging Windows | P4 | Todo | P2-005, P4-002 |
| P5-001 | Aksesibilitas dasar | P5 | Todo | P2-005 |
| P5-002 | Preset suara | P5 | Todo | P1-005 |
| P5-003 | Update check opt-in | P5 | Todo | P4-003 |
| P6-001 | Model dan storage note set | P6 | Todo | P1-001, P2-004 |
| P6-002 | Editor note set | P6 | Todo | P6-001, P2-002 |
| P6-003 | Keyboard chromatic | P6 | Todo | P6-002 |
| P6-004 | Impor dan ekspor note set | P6 | Todo | P6-001 |

## Aturan status

- **Todo:** belum dikerjakan.
- **In Progress:** satu agent sedang mengerjakan.
- **Blocked:** menunggu keputusan, lisensi, atau perangkat.
- **Review:** implementasi selesai, menunggu review.
- **Done:** acceptance criteria dan verifikasi lulus.

Satu task hanya boleh memiliki satu status. Jika pekerjaan dihentikan di tengah, kembalikan ke `Todo` dan tulis handoff parsial.

## Urutan pengerjaan yang disarankan

~~~text
P0-001 -> P0-002 -> P1-001 -> P1-002 -> P1-003 -> P1-004 -> P1-005 -> P1-006
P0-003 dapat berjalan paralel dengan P0-001/P0-002.
Setelah P1-006: P2-001 -> P2-002 -> P2-003 -> P2-004 -> P2-005 -> P2-006
Lalu P3-001 -> P3-004 -> P3-002 -> P3-003 -> P3-005 -> P4-001 -> P4-002 -> P4-003
P6 hanya setelah MVP stabil dan dirilis.
~~~

## Task yang tidak boleh dikerjakan

- Android/APK sebelum desktop MVP stabil.
- Website sebelum ada keputusan produk baru.
- Rekaman, sequencer, akun, dan marketplace.
- Perluasan nada di luar C4–B5 pada MVP 2.

## Template

- Assignment: `templates/TASK_ASSIGNMENT.md`
- Handoff: `templates/HANDOFF.md`
- Review: `templates/CODE_REVIEW.md`

## Dokumen pendukung

- [Dependency graph](DEPENDENCY_GRAPH.md)
- [FR traceability](FR_TRACEABILITY.md)
- [Roadmap coverage](ROADMAP_COVERAGE.md)

