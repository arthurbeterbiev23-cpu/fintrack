# Deploy produksi FinTrack (Docker + Caddy HTTPS)

Panduan ini untuk VPS Linux (Ubuntu 24.04) dengan domain sendiri. Di Windows, Docker Desktop bisa dipakai untuk uji lokal, tetapi produksi sebaiknya Linux.

## 1. Prasyarat

- VPS dengan IP publik, minimal 1 GB RAM (2 GB lebih nyaman untuk build Rust).
- Domain yang A record-nya sudah diarahkan ke IP VPS.
- Port 80 dan 443 terbuka.
- Docker Engine + Docker Compose plugin terpasang.

## 2. Siapkan file

```sh
git clone <repo> fintrack
cd fintrack/deploy
cp .env.production.example .env
```

Isi `.env`:

- `APP_KEY`: hasilkan nilai acak panjang, misalnya `openssl rand -base64 48`.
- `APP_URL` dan `DOMAIN`: domain HTTPS kamu.
- `DB_PASSWORD`: kata sandi database yang kuat (huruf/angka saja agar aman di URL).
- `ALBANI_PASSWORD`: kata sandi akun utama.

Jangan commit `deploy/.env`. File itu sudah diabaikan git lewat `.gitignore`.

## 3. Build dan migration

```sh
docker compose build
docker compose run --rm app ./fintrack migrate --force
```

Migration membuat tabel, 21 trigger audit PostgreSQL, akun Albani, dan data awal.

## 4. Jalankan

```sh
docker compose up -d
docker compose ps
```

Caddy otomatis meminta sertifikat HTTPS untuk `DOMAIN`. Tunggu 1–2 menit, lalu buka `https://domain-kamu.example`.

## 5. Update aplikasi

```sh
git pull
docker compose build
docker compose run --rm app ./fintrack migrate --force
docker compose up -d
```

## 6. Backup

```sh
docker compose exec postgres pg_dump -U fintrack -d fintrack > backup-$(date +%F).sql
```

Restore:

```sh
docker compose exec -T postgres psql -U fintrack -d fintrack < backup.sql
```

Simpan juga `APP_KEY` di tempat aman. Tanpa kunci itu, catatan transaksi yang terenkripsi tidak bisa dibuka.

## 7. Catatan keamanan

- `APP_DEBUG=false` wajib di produksi.
- `APP_URL` harus sama dengan domain; framework menolak host lain.
- Hanya port 80/443 yang terbuka ke publik. Port app 8000 tidak dipublikasikan.
- Login dibatasi 5 percobaan per menit per IP; log login tersimpan terenkripsi.
- Service worker PWA tidak menyimpan halaman keuangan, hanya aset statis.

## Tanpa Docker (systemd)

Jika tidak memakai Docker:

1. Build: `npm ci && npm run build && cargo build --release`.
2. Salin `target/release/fintrack`, `resources/views`, `public`, `database`, `storage`, dan `.env` ke `/opt/fintrack`.
3. Jalankan migration: `/opt/fintrack/fintrack migrate --force`.
4. Buat service systemd `fintrack.service` yang menjalankan `/opt/fintrack/fintrack` sebagai user non-root, lalu `systemctl enable --now fintrack`.
5. Pasang Nginx/Caddy sebagai reverse proxy ke `127.0.0.1:8000` dengan HTTPS.

Contoh unit systemd ada di `deploy/fintrack.service`.
