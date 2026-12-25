# Feature → Task Matrix

Gunakan tabel ini untuk memastikan setiap kebutuhan fungsional memiliki task pemilik.

| FR | Task utama | Catatan |
|---|---|---|
| FR-APP-001 | P0-001, P2-005 | Startup dan shell; P0-002/P0-003 adalah gerbang pendukung |
| FR-APP-002 | P4-002 | Lifecycle dan save |
| FR-APP-003 | Belum ada | Single instance, tunda P4/P5 |
| FR-APP-004 | P2-005, P2-006 | Tema; pilihan tema di panel |
| FR-APP-005 | P2-005, P2-006 | Bahasa; string panel di katalog |
| FR-KEY-001 | P2-002 | Keyboard 14 nada |
| FR-KEY-002 | P2-003 | Pointer |
| FR-KEY-003 | P2-003, P2-006, P3-004 | Keyboard komputer; Spasi = sustain dan fokus kontrol memblokirnya |
| FR-KEY-004 | P2-001, P2-003, P2-006, P3-004, P3-002 | All-notes-off; buka panel melepas semua nada; P3-004 mematikan sustain dan melepas semua voice; P3-002 all-notes-off UI ikut melepas MIDI |
| FR-KEY-005 | P5-001 | Aksesibilitas |
| FR-NOTE-001 | P1-001 | Natural 14 |
| FR-NOTE-002 | P1-001 | Pemetaan pitch |
| FR-NOTE-003 | P6-001, P6-002 | Custom note set |
| FR-NOTE-004 | P6-003 | Layout chromatic |
| FR-NOTE-005 | P6-001 | Batas engine |
| FR-MIDI-001 | P3-002, P3-005 | Enumerasi; daftar port, status, dan tombol refresh di panel P3-005 |
| FR-MIDI-002 | P3-002, P3-005 | Pemilihan; logika P3-002, pilihan tersimpan dan UI panel P3-005 |
| FR-MIDI-003 | P3-001, P3-002 | Parser; pemetaan event di worker P3-002 |
| FR-MIDI-004 | P3-001, P3-002 | Velocity lewat kurva; MIDI di luar 14 dihitung P3-002 |
| FR-MIDI-005 | P3-002, P3-005 | Hot-plug; status reconnect dan refresh paksa panel P3-005 |
| FR-MIDI-006 | Belum ada | Diabaikan MVP |
| FR-AUD-001 | P1-006 | Output |
| FR-AUD-002 | P1-002, P1-003 | Sample playback; sample legal dari P0-003 |
| FR-AUD-003 | P1-003 | Voice stealing |
| FR-AUD-004 | P3-004, P3-002 | Sustain engine + Spasi di P3-004; pedal MIDI memakai jalur sama di P3-002 |
| FR-AUD-005 | P1-005, P2-006 | Reverb; slider panel dan penerapan saat siap |
| FR-AUD-006 | P1-004, P2-006 | Master volume; slider panel dan penerapan saat siap |
| FR-AUD-007 | P2-001, P2-006, P3-002 | Velocity curve; kontrol kurva, kekuatan tekan, dan kurva MIDI P3-002 |
| FR-AUD-008 | P3-003 | Device/buffer |
| FR-AUD-009 | P4-002 | Device hilang |
| FR-AUD-010 | P1-002 | Sample loading |
| FR-SET-001 | P2-004 | Lokasi data |
| FR-SET-002 | P2-004 | Skema |
| FR-SET-003 | P2-004, P2-006, P3-005 | Auto-save; perubahan panel dan pilihan MIDI lewat AutoSave |
| FR-SET-004 | P2-004, P2-006, P3-005 | Reset; reset dua langkah di panel, pilihan MIDI kembali Otomatis |
| FR-SET-005 | P4-002, P6-004 | Migrasi dan impor/ekspor |
| FR-NOTE-003 (impor) | P6-004 | Impor dan ekspor |
| FR-ONB-001 | P2-005, P2-006 | Onboarding; Escape panel tidak menutup onboarding dan reset tidak memunculkannya lagi |
| FR-ONB-002 | P2-005 | Bantuan |
| FR-DIA-001 | P2-005 | Status |
| FR-DIA-002 | P4-002 | Log |
| FR-DIA-003 | P4-001 | Diagnostik |
| FR-DIA-004 | P4-002 | Degradasi |
| FR-PERF-001 | P4-001 | Latency |
| FR-PERF-002 | P2-002 | FPS |
| FR-PERF-003 | P1-002 | Memori |
| FR-PERF-004 | P4-003 | Installer |

## Kebutuhan tanpa task

| Item | Keputusan |
|---|---|
| FR-APP-003 Single instance | Ditunda ke P5; belum masuk MVP |
| FR-MIDI-006 MIDI clock | Diabaikan |
| Preset suara (roadmap 7.2) | P5-002 |
| Update check opt-in (roadmap 7.2) | P5-003 |
| Sample legal dan spike audio | P0-002, P0-003 |
| Filter/EQ lanjutan | Di luar scope |
| Rekaman | Di luar scope |

## Aturan

- Jika FR berubah, perbarui tabel ini.
- Jika task baru dibuat, tambahkan pemetaannya.
- Jangan mengerjakan FR tanpa task.

