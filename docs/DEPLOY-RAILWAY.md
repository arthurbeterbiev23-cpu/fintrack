# Deploy FinTrack ke Railway + Supabase

Panduan ini memakai kombinasi:

- **Railway** untuk menjalankan server Rust (container Docker).
- **Supabase** untuk PostgreSQL, bukan untuk menjalankan kode Rust.

Database sudah dipindah dari MySQL ke PostgreSQL. Migration memakai 21 trigger
PL/pgSQL dan satu migration RLS untuk menutup akses API Supabase.

## 1. Siapkan Supabase

1. Buat project di https://supabase.com/dashboard. Pilih region **Southeast Asia (Singapore)** bila tersedia.
2. Buka **Connect** di dashboard project.
3. Pilih **Session pooler** (port `5432`), bukan **Direct connection** (IPv6) dan bukan **Transaction pooler** (port `6543`).
4. Salin connection string. Bentuknya seperti:

   ```text
   postgresql://postgres.<project-ref>:***@aws-1-<region>.pooler.supabase.com:5432/postgres
   ```

   **Penting:** awalan host (`aws-0` atau `aws-1`) dan region **harus persis** seperti yang tertulis di dashboard. Contoh nyata proyek ini: project tampak di region Singapore, tetapi pooler-nya ternyata `aws-1-ap-southeast-2` (Sydney). Kalau salah, muncul error `tenant/user postgres.<ref> not found`.
5. Tambahkan `?sslmode=require` di akhir URL. **Jangan** URL-encode password: klien PostgreSQL di Laravel Rust tidak men-decode userinfo, jadi password harus ditulis apa adanya (kalau password mengandung `%`, `@`, atau `:`, tulis karakter aslinya, bukan `%25`/`%40`).

Jangan memakai kunci `anon` atau `service_role` untuk aplikasi ini. Server Rust konek langsung ke PostgreSQL sebagai role `postgres`.

## 2. Siapkan Railway

1. Buka https://railway.app dan login dengan GitHub.
2. **New Project → Deploy from GitHub repo**, pilih repo `arthurbeterbiev23-cpu/fintrack`.
3. Railway membaca `railway.toml` di root repo:
   - build memakai `deploy/Dockerfile`
   - start command menjalankan `migrate --force` lalu server
   - healthcheck di `/up`
4. Buka **Settings → Networking → Generate Domain**. Salin domain `https://...up.railway.app`.
5. Buka **Variables**, tambahkan:

   ```env
   APP_NAME=FinTrack
   APP_ENV=production
   APP_DEBUG=false
   APP_KEY=base64:<hasil-openssl>
   APP_URL=https://<domain-railway-kamu>
   APP_PREVIOUS_KEYS=
   TRUSTED_PROXIES=
   TRUSTED_HOSTS=
   LOG_CHANNEL=stderr
   LOG_LEVEL=info

   DB_CONNECTION=postgres
   DATABASE_URL=postgresql://postgres.<project-ref>:<password>@aws-0-<region>.pooler.supabase.com:5432/postgres?sslmode=require
   DB_MAX_CONNECTIONS=10

   ALBANI_NAME=Albani
   ALBANI_PASSWORD=<kata-sandi-kuat>

   SESSION_DRIVER=database
   CACHE_STORE=database
   QUEUE_CONNECTION=database
   MAIL_MAILER=log
   BROADCAST_CONNECTION=log
   INERTIA_SSR=false
   ```

   Hasilkan `APP_KEY` di Git Bash:

   ```sh
   echo "base64:$(openssl rand -base64 32)"
   ```

   `APP_URL` harus sama persis dengan domain Railway (termasuk `https://`). Kalau domain berubah, ubah juga `APP_URL`, lalu redeploy.

6. Deploy. Pantau **Deploy Logs**. Baris pertama harus menunjukkan migration berjalan, lalu server listen di port yang diberikan Railway.

## 3. Verifikasi

1. Buka `https://<domain-railway>/up` — harus mengembalikan respons sukses.
2. Buka `/login`, masuk dengan `ALBANI_NAME` dan `ALBANI_PASSWORD`.
3. Dashboard harus menampilkan 4 dompet, kategori awal, anggaran bulan berjalan, dan target Dana darurat.
4. Coba catat satu pemasukan dan satu pengeluaran. Cek saldo dompet berubah. Hapus data uji itu setelah selesai.
5. Buka `/admin/audit` sebagai admin dan pastikan trigger mencatat perubahan.
6. Cek Supabase **Table Editor**: tabel harus ada, dan RLS aktif. Aplikasi tetap bisa membaca karena konek sebagai pemilik tabel, bukan lewat API anon.

## 4. Kalau migration perlu dijalankan manual

Start command di `railway.toml` sudah menjalankan migration setiap boot. Kalau perlu manual:

1. Install Railway CLI: `npm install -g @railway/cli`
2. `railway login` lalu `railway link`
3. `railway ssh`
4. Di dalam container: `./fintrack migrate --force`

Jangan menjalankan `migrate --force` dari dua instance sekaligus.

## 5. Kalau terjadi error

- **`password authentication failed`** — password di `DATABASE_URL` salah, atau password ditulis dalam bentuk URL-encoded padahal klien Rust tidak men-decode-nya. Tulis karakter asli apa adanya.
- **`tenant/user postgres.<ref> not found`** — host pooler salah (`aws-0` vs `aws-1`) atau regionnya beda dari dashboard. Salin ulang dari Supabase **Session pooler**.
- **`connection refused` / timeout** — jangan pakai Direct connection (IPv6). Pakai Session pooler dan `sslmode=require`.
- **`prepared statement ... does not exist`** — kamu memakai Transaction pooler (port `6543`). Ganti ke Session pooler (`5432`).
- **Aplikasi 404 / host ditolak** — `APP_URL` tidak sama dengan domain Railway. Perbaiki lalu redeploy.
- **Healthcheck gagal** — lihat log; pastikan container listen di `PORT` Railway. Start command sudah mengekspor `SERVER_PORT` dari `PORT`.
- **Build Rust kehabisan memori** — ulangi deploy atau naikkan resource build. Build release Rust butuh RAM lebih dari build biasa.

## 6. Biaya dan batas

- Railway bukan gratis selamanya. Trial memberi kredit awal; setelah itu ada paket berbayar (Hobby sekitar $5/bulan). Cek halaman harga Railway sebelum dipakai terus-menerus.
- Supabase free tier bisa di-pause setelah sekitar 7 hari tanpa aktivitas. Aplikasi yang dipakai rutin akan menjaga project tetap aktif.
- Jangan commit `.env`, connection string, atau password ke GitHub. Semua rahasia hanya di Railway Variables dan file `.env` lokal yang sudah diabaikan git.

## 7. Data lama

Data MySQL lokal tidak pindah otomatis. Kalau ingin memindahkan data lama, perlu export dari MySQL, konversi tipe/format, lalu import ke Supabase. Minta bantuan sebelum melakukannya; jangan menyalin dump mentah karena schema dan trigger berbeda.
