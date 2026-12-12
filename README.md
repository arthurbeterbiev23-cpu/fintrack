# FinTrack

Aplikasi web pengelolaan keuangan pribadi untuk mahasiswa dengan uang saku terbatas. Dibangun dengan **Laravel Rust 0.2.0 (beta)**, PostgreSQL (Supabase), Tailwind CSS, Alpine.js, dan Chart.js. Semua halaman dirender di server memakai template Jinja; data keuangan disimpan di database PostgreSQL.

> **Penting:** Laravel Rust masih beta dan bisa berubah sebelum 1.0. Jangan meng-upgrade `laravel-rust` di tengah pemakaian tanpa membaca catatan rilis. Versi yang dipakai proyek ini: **0.2.0**.

## Fitur

- Empat dompet terpisah: **Uang Saku**, **Dana Kelompok**, **Tabungan**, **Investasi**. Tidak ada satu angka "total saldo" yang menyesatkan.
- Satu buku besar transaksi: pemasukan, pengeluaran, dan transfer. Saldo dihitung dari transaksi, bukan disimpan terpisah.
- Anggaran bulanan per kelompok (Rokok, Jajan, Kumpul kelompok, Dana cadangan) dengan peringatan 80% dan 100%.
- Kategori bisa ditambah dan diarsipkan; kategori yang sudah dipakai tidak dihapus.
- Kegiatan kelompok: uang tambahan, sisa kegiatan, pemecahan otomatis ke Uang Saku saat dana kurang, dan pemindahan sisa sebagai transfer.
- Tabungan dengan target (default **Dana darurat Rp400.000**), setoran, penarikan, edit, hapus, progres, dan estimasi waktu tercapai.
- Investasi reksadana manual: modal, nilai terkini manual, untung/rugi, dan saran tahap berikutnya (tanpa data NAB palsu).
- Laporan bulanan/tahunan/rentang tanggal dengan grafik lokal dan ekspor CSV (UTF-8 BOM, sel aman dari formula injection).
- Pengaturan tanggal uang saku dan harga rokok default.
- **PWA**: bisa dipasang ke home screen, manifest + service worker lokal, halaman offline, ikon 192/512, dan font Instrument Sans dibundel lokal.
- Isolasi data per pengguna; semua query dibatasi `user_id`.
- **Login nama + kata sandi** untuk akun utama (default `Albani`, dibuat dari `.env`). Password disimpan sebagai hash bcrypt di tabel `users`, bukan plaintext. Tidak ada register publik.
- **RBAC** (`roles`, `permissions`, `permission_role`), **audit log** yang diisi 21 TRIGGER PostgreSQL (PL/pgSQL), dan **enkripsi AES-256** untuk catatan transaksi serta PII log login.

## Persyaratan

- **Rust 1.99+** (proyek ini diuji dengan 1.100.1) lewat [rustup.rs](https://rustup.rs). Di Windows perlu **Microsoft C++ Build Tools**.
- **Node.js LTS** (diuji dengan 24.22.1) dan npm.
- **PostgreSQL 17** (lokal) atau akun **Supabase**. Untuk Supabase gunakan **Session pooler** (port 5432) dan `sslmode=require`.
- **Git**.
- **Laravel CLI** 0.5.x. Cek dengan `laravel --version`; hasilnya harus diawali `Laravel CLI`.

Jika `laravel --version` menampilkan hal lain, ada installer lain (Herd/Composer) yang menimpa PATH. Lihat bagian "Resolving PATH conflicts" di dokumentasi instalasi Laravel Rust.

## Instalasi dari nol

1. Siapkan database PostgreSQL. Pilih salah satu:
   - **Supabase (produksi):** buka tombol **Connect** di dashboard, pilih **Session pooler** (port 5432), salin connection string, lalu pastikan ada `?sslmode=require`. Simpan string itu di `.env.production` (berkas ini di-ignore git).
   - **Lokal (pengembangan):** proyek ini sudah menyiapkan PostgreSQL portabel di port `55432`. Nyalakan dengan `./scripts/pg-lokal.sh start`, lalu buat database `fintrack` sekali saja:
     ```sh
     ./scripts/pg-lokal.sh start
     "C:/Users/Administrator/pgsql-portable/pgsql/bin/createdb.exe" -h 127.0.0.1 -p 55432 -U postgres fintrack
     ```
2. Masuk ke folder proyek, lalu salin konfigurasi:

   ```sh
   cp .env.example .env
   ```

   Isi `DATABASE_URL` sesuai database. Contoh lokal (dipakai sehari-hari, tanpa latensi jaringan):

   ```env
   DB_CONNECTION=postgres
   DATABASE_URL=postgresql://postgres@127.0.0.1:55432/fintrack
   SESSION_DRIVER=file
   ```

   Contoh Supabase (ganti `<project-ref>`, `<password>`, dan host pooler dari dashboard):

   ```env
   DB_CONNECTION=postgres
   DATABASE_URL=postgres://postgres.<project-ref>:<password>@aws-0-<region>.pooler.supabase.com:5432/postgres?sslmode=require
   DB_MAX_CONNECTIONS=10
   ```

   Gunakan **Session pooler**, bukan Direct (IPv6) atau Transaction pooler (tidak mendukung prepared statement). Kalau password mengandung `@`, `:`, `/`, atau `#`, URL-encode dulu.

   Isi `APP_KEY` dengan nilai acak yang panjang (jangan bagikan isinya). Aplikasi tidak akan berjalan tanpa kunci ini.

3. Pasang dependensi:

   ```sh
   npm install
   ```

4. Jalankan migration:

   ```sh
   laravel migrate
   ```

5. Jalankan aplikasi (server + queue worker + Vite sekaligus):

   ```sh
   laravel dev
   ```

6. Buka `http://127.0.0.1:8000`, lalu masuk dengan nama dan kata sandi akun utama.

Setiap akun baru otomatis mendapat 4 dompet, 10 kategori awal, 4 anggaran bulan berjalan (Rokok Rp160.000, Jajan Rp175.000, Kumpul kelompok Rp150.000, Dana cadangan Rp15.000), target Dana darurat Rp400.000, dan pengaturan awal. Tidak ada akun demo dan tidak ada transaksi palsu.

## Login

Akun utama dibuat otomatis dari `.env` saat migration:

```env
ALBANI_NAME=Albani
ALBANI_PASSWORD='kata-sandi-kamu'
```

Password di-hash bcrypt sebelum masuk database. Setelah migration, mengubah nilai di `.env` tidak otomatis mengganti password; jalankan `laravel migrate` ulang hanya jika migration akun belum tercatat, atau minta bantuan untuk reset password lewat command.

Aturan login:

- form memakai **nama** dan **kata sandi**;
- hanya akun berperan `admin` yang boleh masuk (akun aplikasi ini satu pengguna);
- percobaan login dibatasi 5 kali per menit per IP;
- setiap percobaan (sukses/gagal) dicatat di `login_logs`, IP dan user agent dienkripsi;
- tidak ada route `/register` maupun login Google.

Ganti kata sandi akun utama lewat command (password langsung di-hash bcrypt):

```sh
laravel akun:password Albani --password 'SandiBaru#123'
```

Perintah yang sama juga bisa dijalankan dari binary release: `./fintrack akun:password Albani --password '...'`.

## PWA (pasang di HP/laptop)

Buka aplikasi di browser, lalu pilih **Install app / Tambahkan ke layar utama**. Service worker hanya menyimpan aset statis (CSS/JS/ikon) dan halaman `offline.html`; halaman yang butuh login tidak pernah di-cache agar data tidak bocor. Karena server berjalan lokal, data tetap butuh koneksi ke server FinTrack.

## Keamanan database: RBAC, trigger, audit, enkripsi

**RBAC.** Tabel `roles`, `permissions`, dan `permission_role` menentukan izin. Setiap pengguna punya `users.role_id`. Peran bawaan: `admin` (semua izin) dan `user` (`finance.manage`). Izin `audit.view` dan `user.manage` hanya untuk admin.

Akun utama (dari `ALBANI_NAME`) otomatis berperan admin. Halaman `/admin/audit` hanya bisa dibuka peran admin; pengguna biasa mendapat `403`.

**TRIGGER + log audit.** Migration membuat 21 trigger PostgreSQL (PL/pgSQL, `AFTER INSERT`, `AFTER UPDATE`, `AFTER DELETE`) pada tabel `transactions`, `budgets`, `wallets`, `group_events`, `savings_transactions`, `investment_transactions`, dan `user_settings`. Setiap perubahan menulis baris ke `audit_logs` berisi tabel, aksi, row ID, user ID, JSON data lama/baru, user database, dan waktu. Aplikasi tidak bisa memalsukan log ini karena dijalankan oleh database. Lihat di `/admin/audit`.

**Log login.** Setiap percobaan login (sukses, dibatalkan, email belum verified, bukan Gmail) dicatat di `login_logs`. Kolom `email`, `ip`, dan `user_agent` disimpan sebagai ciphertext AES-256, bukan teks biasa.

**Enkripsi data.** `transactions.note` dan `group_events.notes` dienkripsi AES-256 dengan `APP_KEY` sebelum masuk database; view mendekripsinya lewat filter `buka`. Data lama yang masih plaintext tetap terbaca (fallback), lalu berubah menjadi ciphertext saat diedit. Kunci enkripsi ada di `APP_KEY` — jangan ganti tanpa `APP_PREVIOUS_KEYS`, karena ciphertext lama tidak bisa dibaca.

> Catatan: ini enkripsi tingkat aplikasi (ciphertext tersimpan di kolom database), bukan enkripsi tablespace PostgreSQL. Untuk enkripsi at-rest, aktifkan fitur enkripsi penyimpanan di penyedia (Supabase) atau server PostgreSQL; itu konfigurasi server, bukan aplikasi.

## Build produksi (lokal)

```sh
npm run build
cargo run --release
```

Folder `resources/views`, `public`, dan `storage` dibaca saat aplikasi berjalan, jadi harus tetap berada di samping program hasil build. Untuk deployment, jalankan `migrate --force` sekali dari satu server.

## Deploy online (VPS + domain + HTTPS)

Artefak siap pakai ada di `deploy/`: Dockerfile multi-stage, `docker-compose.yml` (PostgreSQL + app + queue + Caddy), `Caddyfile` untuk HTTPS otomatis, `.env.production.example`, dan unit systemd. Panduan langkah demi langkah: `deploy/README.md`.

Untuk **Railway + Supabase**, ikuti `docs/DEPLOY-RAILWAY.md`. Panduan memilih hosting lain — termasuk kenapa Netlify tidak bisa menjalankan aplikasi ini, opsi Oracle Cloud Always Free, dan Cloudflare Tunnel — ada di `docs/DEPLOY-ONLINE.md`.

Deploy sebenarnya butuh VPS, domain, dan akses DNS yang hanya bisa kamu sediakan. Di mesin ini artefaknya sudah dibuat dan compose-nya tervalidasi struktur YAML-nya, tetapi belum dijalankan ke server publik.

## Menjalankan test

```sh
cargo test
```

Dengan PostgreSQL, `refresh_database()` membuat salinan database bernomor (misalnya `fintrack_1`) di server yang sama. Karena itu pengguna database di `.env` harus punya hak `CREATEDB`. Di Supabase role `postgres` biasanya tidak diizinkan membuat database baru, jadi jalankan test terhadap PostgreSQL lokal. Test yang tersedia mencakup:

- login nama + kata sandi lewat form `/login`, penolakan sandi salah dan nama tak dikenal, akun non-admin ditolak, logout, halaman yang butuh login;
- isolasi data antar pengguna (baca dan ubah data pengguna lain menghasilkan 404);
- saldo dompet, transfer tabungan bukan pengeluaran;
- realisasi anggaran lintas dompet;
- progres dan estimasi target tabungan;
- modal investasi tidak dihitung dua kali dan hitungan untung/rugi.

## Backup dan restore

Data ada di PostgreSQL. Backup dan restore:

**Supabase**
- Buka Dashboard → Database → Backups untuk backup otomatis (sesuai paket).
- Manual dengan `pg_dump` memakai connection string Session pooler:
  ```sh
  pg_dump "postgresql://postgres.<project-ref>:<password>@<pooler-host>:5432/postgres?sslmode=require" -f fintrack.sql
  ```

**Lokal**
```sh
pg_dump -U postgres -d fintrack -f fintrack.sql
psql -U postgres -d fintrack -f fintrack.sql
```

Simpan file `.sql` ke flashdisk atau penyimpanan cloud. File dump sudah diabaikan `.gitignore`, jadi tidak akan ikut ke GitHub.

## Cara kerja perhitungan

- **Saldo dompet** = pemasukan ke dompet − pengeluaran dari dompet + transfer masuk − transfer keluar. Saldo tidak boleh negatif; perubahan yang membuat negatif ditolak, termasuk saat mengedit atau menghapus transaksi lama.
- **Realisasi anggaran** = total pengeluaran aktif pada kelompok kategori itu, dari dompet mana pun. Rokok yang dibayar dari Dana Kelompok tetap masuk anggaran Rokok.
- **Kegiatan kelompok**: sisa = uang diterima − pengeluaran dari Dana Kelompok. Jika pengeluaran melebihi sisa, sistem membuat dua transaksi: sebesar sisa dana dari Dana Kelompok, sisanya dari Uang Saku.
- **Tabungan dan investasi** adalah transfer, bukan pengeluaran. Tidak masuk total pengeluaran dan tidak masuk realisasi anggaran.
- **Dana darurat** = target tabungan Rp400.000. **Dana cadangan** = anggaran Rp15.000 per bulan untuk kategori Transportasi, Kebutuhan kuliah, Kebutuhan pribadi, dan Lain-lain.

## Struktur singkat

```
src/models/        model & relasi (Wallet, Category, Transaction, Budget, ...)
src/services/      logika keuangan: buku (saldo/anggaran), kegiatan, onboarding, waktu, format
src/http/handlers/ handler tipis per modul (auth, dashboard, pemasukan, ...)
resources/views/   template Jinja (layout, komponen, halaman)
database/migrations/ migration schema (satu tabel per file, PostgreSQL)
tests/             test HTTP dan test service
```

## Error umum

- **`laravel: command not found`** — Laravel CLI belum ada di PATH. Buka terminal baru atau tambahkan folder instalasinya ke PATH.
- **Error koneksi database** — PostgreSQL/Supabase belum siap atau `DATABASE_URL` salah. Pastikan database bisa diakses.
- **Supabase timeout / connection refused** — gunakan **Session pooler** (IPv4), bukan Direct (IPv6), dan pastikan `sslmode=require`.
- **Prepared statement error** — jangan pakai **Transaction pooler** (port 6543); gunakan Session pooler (port 5432).
- **`link.exe not found` saat kompilasi** — pasang Microsoft C++ Build Tools.
- **Port 8000 sudah dipakai** — hentikan proses lain atau jalankan `laravel dev` dengan port berbeda.
- **Halaman blank / aset 404** — jalankan `npm run build` (mode produksi) atau pastikan Vite berjalan saat `laravel dev`.
- **Kompilasi pertama lama** — Cargo mengompilasi semua dependensi sekali; build berikutnya jauh lebih cepat.
- **419 Page Expired** — token CSRF kedaluwarsa; muat ulang halaman lalu kirim ulang form.
- **Login gagal / “Nama atau kata sandi salah”** — nama akun tidak ada, sandi salah, atau akun bukan admin. Cek juga batas 5 percobaan per menit per IP.
- **Akun Albani belum ada** — isi `ALBANI_PASSWORD` di `.env` lalu jalankan `laravel migrate`; migration membuat akun dan data awal.
- **“Hanya akun admin yang boleh login”** — akun dengan peran `user` sengaja ditolak; aplikasi ini satu pengguna.
- **Test gagal membuat database** — role PostgreSQL perlu hak `CREATEDB`; gunakan PostgreSQL lokal, bukan Supabase.

## Lisensi

MIT. Framework: Laravel Rust (beta) — https://laravel.com/rust/docs
