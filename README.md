# Pino

Pino adalah aplikasi piano desktop native berbasis Rust. MVP menampilkan 14 nada natural C4–B5, memakai sample piano berlisensi, dan dirancang untuk latensi rendah.

## Mulai di sini

1. Baca [AGENTS.md](AGENTS.md) — kontrak kerja untuk semua agent dan developer.
2. Baca [docs/QUICK_START_AGENT.md](docs/QUICK_START_AGENT.md) — langkah sesi pertama.
3. Buka [tasks/README.md](tasks/README.md) — papan task dan urutan pengerjaan.
4. Baca [docs/README.md](docs/README.md) — PRD, FRD, arsitektur, audio, dan roadmap.
5. Gunakan [templates/TASK_ASSIGNMENT.md](templates/TASK_ASSIGNMENT.md) saat menugaskan pekerjaan.
6. Isi [templates/HANDOFF.md](templates/HANDOFF.md) lalu simpan di [handoffs/](handoffs/README.md).

## Git hooks

Setelah clone, aktifkan hook sekali:

~~~powershell
git config core.hooksPath .githooks
~~~

Hook `commit-msg` akan menghapus atribusi Claude Code, Codex, Cursor, Copilot, dan agent lain dari pesan commit.

## Struktur

~~~text
AGENTS.md                  Kontrak kerja agent
docs/                      PRD, FRD, arsitektur, audio, roadmap
tasks/                     Backlog dan satu file per task
templates/                 Assignment, handoff, review
playbooks/                 Testing, audio realtime, release
handoffs/                  Handoff per task
prompts/                   Prompt siap pakai untuk subagent
.agents/skills/pino-audio/         Skill proyek untuk pekerjaan audio
~~~

## Status

Tahap saat ini: **perencanaan selesai, implementasi belum dimulai**.

Task pertama: **P0-001 Bootstrap Workspace Rust**.

## Prinsip singkat

- Desktop native, bukan website.
- 14 nada natural pada MVP.
- Sample piano, bukan sintesis.
- Audio callback realtime-safe.
- Satu task, satu tujuan, satu handoff.

