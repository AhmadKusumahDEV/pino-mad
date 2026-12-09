# CODE REVIEW

Gunakan checklist ini untuk setiap PR. Fokus pada risiko, bukan gaya kosmetik.

## Identitas

- Task ID:
- Reviewer:
- PR/commit:
- Tanggal:

## Tujuan

Apakah PR menyelesaikan satu tujuan yang dinyatakan task?

- [ ] Ya
- [ ] Tidak, alasan:

## Kebenaran

- [ ] Perilaku sesuai FR terkait.
- [ ] Acceptance criteria task terpenuhi.
- [ ] Edge case disebutkan.
- [ ] Tidak ada logika ganda untuk pitch atau note state.

## Audio

- [ ] Tidak ada alokasi heap di callback.
- [ ] Tidak ada lock atau blocking di audio thread.
- [ ] Semua gain memakai ramp.
- [ ] Voice stealing memakai fade.
- [ ] Note-off selalu sampai ke engine.
- [ ] Tidak ada perubahan sample rate saat stream berjalan.

## UI dan input

- [ ] Tidak ada stuck note.
- [ ] Auto-repeat diabaikan.
- [ ] Focus lost memicu all-notes-off.
- [ ] Layout dapat digunakan pada 1024 px.
- [ ] Pesan error menyebut tindakan.

## Storage

- [ ] Penulisan atomik.
- [ ] Schema version naik bila format berubah.
- [ ] File rusak tidak menghapus data lama.
- [ ] Tidak ada data sensitif di log.

## Test

- [ ] Test relevan lulus.
- [ ] Test baru menguji risiko, bukan getter.
- [ ] Tidak ada test yang dinonaktifkan.
- [ ] Verifikasi manual dicatat.

## Scope

- [ ] Perubahan sesuai scope task.
- [ ] Tidak ada refactor tak terkait.
- [ ] Tidak ada dependensi baru tanpa catatan.
- [ ] Dokumen diperbarui bila perlu.

## Keputusan

- [ ] Approve
- [ ] Approve dengan catatan
- [ ] Perlu perubahan
- [ ] Blokir

## Catatan

- 

