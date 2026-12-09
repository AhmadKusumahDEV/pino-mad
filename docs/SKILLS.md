# Skill Recommendations — Pino

Catatan skill yang relevan untuk pekerjaan ini. Gunakan hanya jika tersedia dan benar-benar membantu; jangan menambah dependensi hanya karena ada skill.

## Skill yang sudah dibuat

### pino-audio

Lokasi: `.agents/skills/pino-audio/SKILL.md`.

Codex memindai skill repositori di `.agents/skills/` dari direktori kerja sampai root repository. Folder `skills/` biasa tidak dipindai otomatis. Skill pribadi diletakkan di `~/.agents/skills/`.

Gunakan untuk:

- Voice pool.
- Envelope dan gain.
- Mixer dan reverb.
- Debug klik/pop.
- Latency.
- Test offline audio.

## Skill eksternal yang relevan

Periksa ketersediaan sebelum memakai.

| Kebutuhan | Skill/alat | Catatan |
|---|---|---|
| Membuat skill baru | skill-creator | Untuk memperluas skill proyek |
| Memecah perubahan besar | split-to-prs | Berguna setelah beberapa task selesai |
| Review kode | review workflow | Gunakan templates/CODE_REVIEW.md |
| Rust audio | dokumentasi cpal/midir | Prioritaskan dokumentasi resmi crate |
| GUI Rust | dokumentasi egui | Untuk widget dan input |
| Packaging | dokumentasi Inno Setup/MSIX | Untuk P4-003 |

## Yang tidak perlu

- Skill web framework: proyek bukan website pada MVP.
- Skill database: storage lokal JSON.
- Skill desain grafis: belum ada kebutuhan aset visual kompleks.
- Skill mobile/APK: ditunda sampai desktop stabil.

## Cara menambah skill

1. Pastikan skill mengisi kebutuhan berulang.
2. Letakkan di .agents/skills/<nama>/SKILL.md.
3. Jelaskan kapan dipakai dan kapan tidak.
4. Tambahkan checklist yang dapat diverifikasi.
5. Jangan menyalin dokumen panjang; tautkan ke sumber.

