# Prompt Pack — Subagent Pino

Kumpulan prompt siap pakai untuk membagi pekerjaan. Ganti placeholder sebelum mengirim.

## Aturan umum

- Satu subagent = satu task.
- Jangan memberi lebih dari 10 file untuk dibaca.
- Jangan meminta subagent "memahami seluruh proyek".
- Selalu sertakan acceptance criteria dan perintah verifikasi.
- Minta handoff dalam format templates/HANDOFF.md.

## 1. Audio engine agent

~~~text
Kamu mengerjakan task P1-003 Pino.

Baca:
- AGENTS.md bagian 3, 6, 8.
- playbooks/AUDIO_REALTIME.md
- .agents/skills/pino-audio/SKILL.md
- docs/03-technical-architecture.md bagian 6, 8.1, 8.8
- tasks/P1-003-voice-pool.md

Ubah hanya:
- crates/pino-audio/src/voice.rs
- crates/pino-audio/src/engine.rs
- crates/pino-audio/tests/voice_pool.rs

Jangan menyentuh UI, cpal, atau storage.

Acceptance:
- 32 voice tetap.
- 64 note-on tanpa panic.
- Stealing dengan fade 8 ms.
- Note-off untuk voice yang sudah di-steal aman.

Verifikasi:
cargo test -p pino-audio voice_pool

Tulis handoff memakai templates/HANDOFF.md.
~~~

## 2. UI keyboard agent

~~~text
Kamu mengerjakan task P2-002 Pino.

Baca:
- AGENTS.md bagian 3, 5, 12.
- docs/02-functional-requirements.md FR-KEY-001.
- docs/03-technical-architecture.md bagian 12.2.
- tasks/P2-002-keyboard-widget.md

Ubah hanya:
- crates/pino-ui/src/keyboard.rs
- crates/pino-ui/src/lib.rs
- crates/pino-ui/tests/layout.rs

Jangan menambahkan tuts hitam. Jangan memanggil engine langsung.

Acceptance:
- 14 tuts terlihat pada 1024x640.
- Tidak ada area klik bertumpuk.
- Label bisa disembunyikan.
- Mengembalikan event, bukan memanggil audio.

Verifikasi:
cargo test -p pino-ui layout
cargo run -p pino-app

Sertakan screenshot 1024 px dan 1440 px dalam handoff.
~~~

## 3. MIDI agent

~~~text
Kamu mengerjakan task P3-001 Pino.

Baca:
- playbooks/AUDIO_REALTIME.md bagian 3.
- docs/02-functional-requirements.md FR-MIDI-003, FR-MIDI-004.
- tasks/P3-001-midi-parser.md

Ubah hanya:
- crates/pino-input/src/midi.rs
- crates/pino-input/tests/midi.rs

Jangan membuka perangkat MIDI. Fokus pada parser byte.

Acceptance:
- Note on/off semua channel.
- Velocity 0 sebagai off.
- CC64 dan CC123.
- Pesan tak dikenal tidak crash.
- Tidak ada Vec per pesan.

Verifikasi:
cargo test -p pino-input midi
~~~

## 4. Storage agent

~~~text
Kamu mengerjakan task P2-004 Pino.

Baca:
- docs/02-functional-requirements.md FR-SET-001..003.
- docs/03-technical-architecture.md bagian 14.
- tasks/P2-004-settings.md

Ubah hanya:
- crates/pino-storage/src/settings.rs
- crates/pino-storage/src/lib.rs
- crates/pino-storage/tests/settings.rs
- crates/pino-core/src/settings.rs

Jangan menambahkan database atau note set.

Acceptance:
- Data bertahan setelah restart.
- File rusak dibackup.
- Penulisan atomik.
- Default jika file hilang.

Verifikasi:
cargo test -p pino-storage
~~~

## 5. Reviewer agent

~~~text
Kamu adalah reviewer untuk PR Pino task [ID].

Baca:
- AGENTS.md bagian 3, 6, 8, 10.
- templates/CODE_REVIEW.md
- File yang berubah di PR.

Jangan mengubah kode. Berikan:
1. Temuan berdasarkan risiko, dengan file dan baris.
2. Checklist audio dan UI.
3. Keputusan approve/perlu perubahan.
4. Test yang belum dijalankan.

Prioritaskan: alokasi di callback, lock, stuck note, missing ramp, dan scope creep.
~~~

## 6. Integrator agent

~~~text
Kamu adalah integrator Pino.

Baca:
- AGENTS.md bagian 4, 7, 10.
- tasks/README.md
- Handoff dari task yang selesai.

Tugas:
1. Pastikan dependency task sudah Done.
2. Jalankan format, clippy, dan test workspace.
3. Periksa konflik kontrak antar crate.
4. Perbarui status task.
5. Laporkan kegagalan integrasi dengan file dan penyebab.

Jangan memperbaiki fitur baru. Fokus pada integrasi dan regresi.
~~~

## 7. Task splitting agent

~~~text
Kamu membantu memecah task Pino yang terlalu besar.

Input: deskripsi task dan file yang terlibat.
Aturan:
- Satu task maksimal 3 modul.
- Maksimal 600 baris logika.
- Setiap task punya acceptance dan verifikasi.
- Tidak ada task yang bergantung pada "memahami seluruh repo".

Output:
- Daftar task kecil dengan ID.
- Dependency graph.
- File scope.
- Acceptance criteria.
~~~

