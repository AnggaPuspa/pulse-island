# Routine dan to-do

Bot pengingat ekosistem (Telegram) tidak membuka port HTTP. PulseIsland tidak membuat server baru.

Isi `REMINDER_API_URL` hanya jika ada layanan yang memenuhi kontrak berikut. Token disimpan di Windows Credential Manager atau `REMINDER_API_TOKEN`.

- `GET /routines/today` → `{ "items": [{ "id", "title", "done" }] }` atau array yang sama
- `GET /todos` → bentuk yang sama
- `POST /todos/{id}/complete`
- `POST /todos/{id}/snooze`
- `POST /routines/{id}/complete`
- `POST /routines/{id}/snooze`

Jika URL kosong atau layanan gagal, daftar terakhir dari cache lokal tetap tampil.
