# Deploy FinTrack online (gratis)

## Kenapa Netlify tidak bisa

FinTrack bukan situs statis. Aplikasi ini adalah **server Rust yang hidup terus** (Laravel Rust) yang merender template Jinja dan berbicara ke **MySQL** dengan 21 trigger audit. Netlify hanya menyajikan file statis dan Netlify Functions berdurasi pendek (JavaScript/TypeScript/Go); Netlify tidak bisa menjalankan proses server Rust, tidak menyediakan MySQL, dan Netlify DB adalah PostgreSQL. Jadi ini bukan soal salah setting — arsitekturnya memang tidak cocok.

Memaksakan Netlify berarti menulis ulang backend ke Functions, memindahkan database ke Postgres, dan kehilangan trigger/queue/session. Itu proyek baru, bukan deploy.

## Opsi gratis yang masuk akal

### A. Oracle Cloud Always Free — rekomendasi (selalu online)

Oracle memberikan resource Always Free tanpa batas waktu: 2 OCPU + 12 GB RAM (Ampere ARM), 200 GB disk, 10 TB egress/bulan. Satu VPS ini cukup untuk FinTrack + MySQL + Caddy dalam Docker. Perlu kartu debit/kredit untuk verifikasi akun (tidak ditagih selama tetap di Always Free).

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
5. Buka firewall Ubuntu. Oracle Ubuntu memakai iptables; jalankan:
   ```sh
   sudo iptables -I INPUT 6 -m state --state NEW -p tcp --dport 80 -j ACCEPT
   sudo iptables -I INPUT 6 -m state --state NEW -p tcp --dport 443 -j ACCEPT
   sudo apt update && sudo apt install -y iptables-persistent
   sudo netfilter-persistent save
   ```
   Jika memakai ufw: `sudo ufw allow 80,443/tcp`.
6. Pasang Docker dan Git:
   ```sh
   sudo apt install -y docker.io docker-compose-v2 git curl
   sudo systemctl enable --now docker
   sudo usermod -aG docker "$USER"
   newgrp docker
   ```
7. Ambil kode proyek (pilih salah satu):
   ```sh
   git clone <URL-REPO> fintrack
   # atau dari komputer lokal: scp -r C:/fintrack ubuntu@IP_PUBLIK:~/fintrack
   ```
8. Siapkan konfigurasi:
   ```sh
   cd fintrack/deploy
   cp .env.production.example .env
   nano .env
   ```
   Isi:
   - `APP_KEY` — hasil `openssl rand -base64 48`
   - `APP_URL=https://IP_PUBLIK.sslip.io`
   - `DOMAIN=IP_PUBLIK.sslip.io` (sslip.io gratis, tanpa beli domain)
   - `DB_PASSWORD` dan `DB_ROOT_PASSWORD` — huruf/angka saja
   - `ALBANI_PASSWORD` — kata sandi akun utama
9. Build, migrasi, jalankan:
   ```sh
   docker compose build
   docker compose run --rm app ./fintrack migrate --force
   docker compose up -d
   docker compose ps
   ```
10. Buka `https://IP_PUBLIK.sslip.io`. Caddy meminta sertifikat HTTPS otomatis. Jika gagal, cek port 80/443 di Security List dan firewall.

Update aplikasi:
```sh
git pull
docker compose build
docker compose run --rm app ./fintrack migrate --force
docker compose up -d
```

Backup:
```sh
docker compose exec mysql mysqldump -u root -p"$DB_ROOT_PASSWORD" fintrack > backup-$(date +%F).sql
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

| Opsi | Biaya | Selalu online | MySQL lokal | Kartu |
|---|---|---|---|---|
| Netlify | gratis | ya | tidak bisa | tidak |
| Oracle Always Free | gratis | ya | ya | ya (verifikasi) |
| Cloudflare Tunnel | gratis | tidak (PC harus nyala) | ya | tidak |
| VPS murah | ~$4–6/bln | ya | ya | ya |

## Checklist sebelum online

- `APP_DEBUG=false` dan `APP_ENV=production`.
- `APP_KEY` disimpan di tempat aman; tanpa itu catatan terenkripsi tidak bisa dibuka.
- Kata sandi akun dan database kuat, bukan bawaan.
- HTTPS aktif (Caddy/Cloudflare), port 3306 tidak terbuka ke internet.
- Backup database rutin dan salin keluar server.
