# Deploy FinTrack online (gratis)

## Kenapa Netlify tidak bisa

FinTrack bukan situs statis. Aplikasi ini adalah **server Rust yang hidup terus** (Laravel Rust) yang merender template Jinja dan berbicara ke **PostgreSQL** (Supabase) dengan 21 trigger audit. Netlify hanya menyajikan file statis dan Netlify Functions berdurasi pendek (JavaScript/TypeScript/Go); Netlify tidak bisa menjalankan proses server Rust. Netlify DB memang PostgreSQL, tetapi itu tidak menyelesaikan masalah server; aplikasi juga butuh trigger, queue, dan session. Jadi ini bukan soal salah setting — arsitekturnya memang tidak cocok.

Memaksakan Netlify berarti menulis ulang backend ke Functions, memindahkan database ke layanan yang cocok dengan Functions, dan kehilangan trigger/queue/session. Itu proyek baru, bukan deploy.

## GitHub dan Azure for Students (tanpa kartu)

GitHub bukan tempat menjalankan server. GitHub Pages hanya menyajikan file statis; GitHub Actions hanya menjalankan build/test/deploy. Untuk FinTrack, GitHub berguna sebagai repo + CI/CD.

Kalau kamu mahasiswa aktif, GitHub Student Pack memberi **Azure for Students**: $100 kredit (12 bulan) dan 750 jam/bulan VM Linux B1s (1 GB RAM) selama 12 bulan, tanpa kartu kredit. Alur yang cocok:

1. Repo private di GitHub; Actions menjalankan test dan build image Docker ke GHCR.
2. VM Azure Ubuntu 24.04 menarik image dan menjalankan `docker compose up -d`.
3. Port 80/443 dibuka di Network Security Group.

B1s hanya 1 GB RAM; tambahkan swap 2 GB atau pakai sebagian kredit $100 untuk VM B2s (4 GB) saat build. GitHub Codespaces bisa untuk demo, tetapi berhenti saat idle dan bukan untuk produksi.

## Opsi gratis yang masuk akal

Panduan khusus **Railway + Supabase**: `docs/DEPLOY-RAILWAY.md`.

### A. Oracle Cloud Always Free — rekomendasi (selalu online)

Oracle memberikan resource Always Free tanpa batas waktu: 2 OCPU + 12 GB RAM (Ampere ARM), 200 GB disk, 10 TB egress/bulan. Satu VPS ini cukup untuk FinTrack + PostgreSQL + Caddy dalam Docker. Perlu kartu debit/kredit untuk verifikasi akun (tidak ditagih selama tetap di Always Free).

1. Daftar di https://www.oracle.com/cloud/free/ dan pilih home region **Singapore** (tidak bisa diganti setelah dibuat).
2. Compute > Instances > Create instance:
   - Image: **Ubuntu 24.04**
   - Shape: **VM.Standard.A1.Flex**, 2 OCPU, 12 GB RAM
   - Boot volume: 50 GB
   - Centang **Assign a public IPv4 address**
   - Tambahkan SSH public key kamu
3. Buka **VCN > Security Lists > Default Security List**, tambah Ingress Rule:
   - TCP 80 dari `0.0.0.0/0`
   - TCP 443 dari `0.0.0.0/0`
   (port 22 biasanya sudah ada)
4. Masuk ke server:
   ```sh
   ssh -i ~/.ssh/id_ed25519 ubuntu@IP_PUBLIK
   ```
5. Ambil kode proyek (pilih salah satu):
   ```sh
   git clone <URL-REPO> fintrack
   # atau dari komputer lokal: scp -r C:/fintrack ubuntu@IP_PUBLIK:~/fintrack
   ```
6. Pasang Docker + buka port 80/443:
   ```sh
   cd ~/fintrack
   bash deploy/oracle-setup.sh
   ```
   Script memasang Docker/Compose/Git, mengaktifkan Docker, membuka port 80/443 di iptables (dan ufw bila aktif), lalu menyimpan aturannya. Setelah script selesai, logout lalu login lagi agar grup `docker` aktif.
7. Siapkan konfigurasi:
   ```sh
   cd deploy
   cp .env.production.example .env
   nano .env
   ```
   Isi:
   - `APP_KEY` — hasil `openssl rand -base64 48`
   - `APP_URL=https://IP_PUBLIK.sslip.io`
   - `DOMAIN=IP_PUBLIK.sslip.io` (sslip.io gratis, tanpa beli domain)
   - `DB_PASSWORD` — huruf/angka saja
   - `ALBANI_PASSWORD` — kata sandi akun utama
8. Build, migrasi, jalankan:
   ```sh
   docker compose build
   docker compose run --rm app ./fintrack migrate --force
   docker compose up -d
   docker compose ps
   ```
9. Buka `https://IP_PUBLIK.sslip.io`. Caddy meminta sertifikat HTTPS otomatis. Jika gagal, cek port 80/443 di Security List dan firewall.

Update aplikasi:
```sh
git pull
docker compose build
docker compose run --rm app ./fintrack migrate --force
docker compose up -d
```

Backup:
```sh
docker compose exec postgres pg_dump -U fintrack -d fintrack > backup-$(date +%F).sql
```

Catatan: kapasitas A1 gratis kadang penuh di region ramai. Coba beberapa kali atau pakai 1 OCPU/6 GB (masih cukup). Jangan pakai shape AMD micro 1 GB untuk build Rust — compilernya bisa kehabisan RAM.

### B. Cloudflare Tunnel — instan, tapi PC harus nyala

Cocok untuk demo atau dipakai sendiri sementara. Tidak perlu kartu dan tidak perlu VPS.

1. Pastikan aplikasi lokal jalan di `http://127.0.0.1:8000` (misalnya `laravel dev`).
2. Pasang cloudflared di Windows:
   ```sh
   winget install --id Cloudflare.cloudflared
   ```
3. Jalankan:
   ```sh
   cloudflared tunnel --url http://127.0.0.1:8000
   ```
4. cloudflared mencetak URL `https://....trycloudflare.com`. Buka URL itu dari HP/laptop lain.

Kekurangan: URL berubah setiap cloudflared dijalankan, PC harus tetap hidup dan tidak sleep, dan tunnel berhenti saat terminal ditutup. Untuk URL tetap, perlu domain + named tunnel Cloudflare (gratis, tapi butuh domain).

### C. VPS murah (berbayar, paling tenang)

VPS 1–2 GB RAM sekitar USD 4–6/bulan (Contabo, Hetzner, DigitalOcean, Vultr). Langkahnya sama dengan Oracle di atas, tanpa risiko kapasitas gratis. Pilih Ubuntu 24.04 dan ikuti `deploy/README.md`.

## Perbandingan singkat

| Opsi | Biaya | Selalu online | Postgres lokal | Kartu |
|---|---|---|---|---|
| Netlify | gratis | ya | tidak bisa | tidak |
| Oracle Always Free | gratis | ya | ya | ya (verifikasi) |
| Cloudflare Tunnel | gratis | tidak (PC harus nyala) | ya | tidak |
| VPS murah | ~$4–6/bln | ya | ya | ya |

## Checklist sebelum online

- `APP_DEBUG=false` dan `APP_ENV=production`.
- `APP_KEY` disimpan di tempat aman; tanpa itu catatan terenkripsi tidak bisa dibuka.
- Kata sandi akun dan database kuat, bukan bawaan.
- HTTPS aktif (Caddy/Cloudflare), port 5432 tidak terbuka ke internet.
- Backup database rutin dan salin keluar server.
