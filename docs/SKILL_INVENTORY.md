# Skill Inventory — Pino

Daftar skill yang relevan dan statusnya.

## Skill proyek

| Skill | Status | Lokasi | Dipakai untuk |
|---|---|---|---|
| pino-audio | Tersedia | `.agents/skills/pino-audio/SKILL.md` | Engine audio, voice, reverb, latency, klik/pop |

## Skill bawaan yang dapat membantu

Periksa apakah skill tersedia di sesi agent. Jangan mengasumsikan.

| Skill | Kapan dipakai | Catatan |
|---|---|---|
| skill-creator | Membuat atau memperbarui SKILL.md | Gunakan format frontmatter yang benar |
| split-to-prs | Memecah pekerjaan besar menjadi PR | Setelah beberapa task selesai |
| create-rule | Membuat aturan proyek tambahan | Jika AGENTS.md mulai terlalu besar |
| create-subagent | Mendefinisikan subagent khusus | Jika orkestrasi manual mulai berat |
| canvas | Visualisasi arsitektur atau backlog | Bukan untuk deliverable utama |

## Skill eksternal yang relevan

Gunakan dokumentasi resmi, bukan skill tidak terpercaya.

| Kebutuhan | Sumber |
|---|---|
| cpal | docs.rs/cpal |
| egui/eframe | docs.rs/egui, docs.rs/eframe |
| midir | docs.rs/midir |
| rtrb | docs.rs/rtrb |
| Inno Setup | dokumentasi resmi Inno Setup |
| MSIX | dokumentasi Microsoft |

## Aturan

- Skill tidak menggantikan AGENTS.md.
- Skill tidak boleh memperluas scope produk.
- Skill baru harus punya checklist yang dapat diverifikasi.
- Jangan menambahkan skill untuk pekerjaan satu kali.

