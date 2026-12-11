# Progres FinTrack

Versi framework: **laravel-rust 0.2.0 (beta)**. Jangan upgrade tanpa izin.

## Status per fase

### Fase 0 — Riset dan rencanaan
Selesai. Hasil ada di `docs/FASE-0-RENCANA.md`. Opsi tampilan dipilih: Jinja + Alpine (server-rendered), bukan Inertia/React.

### Fase 1A — Fondasi data
Selesai.
- 11 migration: wallets, categories, transactions, budgets, savings_goals, savings_transactions, investments, investment_transactions, group_events, user_settings (+ tabel bawaan).
- Model + relasi + `Transaction::active()` untuk soft delete.
- Service `format` (Rupiah), `waktu` (Asia/Jakarta), `onboarding::setup_akun_baru` (satu transaction).
- Seeder "Test User" dihapus.
- Test: format Rupiah, onboarding (4 dompet, 10 kategori, 4 anggaran, 1 target, 1 pengaturan).

Catatan beta: `constrained()` menebak nama tabel dari nama kolom, sehingga `source_wallet_id` mengarah ke `source_wallets`. Diperbaiki dengan `references("wallets")`. Nama index otomatis bisa melebihi 64 karakter MySQL; diberi nama pendek eksplisit.

### Fase 1B — Tampilan dan autentikasi
Selesai; login memakai nama + kata sandi akun utama.
- Layout sidebar responsif (drawer di mobile), komponen tombol/input/alert/progress/empty/pagination, halaman error 403/404/419/500 Bahasa Indonesia.
- Login `POST /login` dengan nama dan kata sandi. Akun utama (Albani) dibuat migration dari `.env`, password bcrypt, peran admin. Tidak ada register publik dan route Google.
- Hanya akun berperan admin yang boleh login; rate limit 5 percobaan/menit/IP; sesi di database.
- Setiap percobaan login dicatat di `login_logs` (nama, IP, user agent terenkripsi AES-256).
- Test: login benar, sandi salah, nama tak dikenal, akun non-admin ditolak, halaman login tampil, route Google/register mati, logout, halaman butuh login, isolasi data antar pengguna.

### Fase 2 — Pemasukan, pengeluaran, dashboard
Selesai.
- CRUD pemasukan dan pengeluaran, pencarian, filter kategori/bulan, pagination 20.
- Rokok: jumlah bungkus × harga, grafik 6 bulan. Jajan: rata-rata harian vs target Rp10.000.
- Saldo dari ledger; perubahan yang membuat saldo negatif ditolak (dicek setelah mutasi di dalam transaction).
- Dashboard: stat card, saldo per dompet, anggaran, riwayat, grafik arus dan kategori.

### Fase 3 — Anggaran dan kegiatan kelompok
Selesai.
- Ubah nominal 4 kelompok, status 80%/100%, progress bar, tambah/arsip kategori.
- Salin anggaran bulan sebelumnya saat bulan baru pertama dibuka.
- Kegiatan: uang diterima sebagai pemasukan tertaut, sisa, pemecahan otomatis dua transaksi, pindah sisa sebagai transfer, tandai selesai.
- Pengingat uang saku (tautan prefill) dan ringkasan akhir bulan.

### Fase 4 — Tabungan
Selesai. Setoran/penarikan = transfer + catatan dalam satu transaction; target baru, edit, hapus, progres, estimasi dari rata-rata setoran per bulan sejak setoran pertama.

### Fase 5 — Investasi
Selesai. Produk manual, pembelian sebagai transfer, nilai terkini manual, untung/rugi, riwayat, saran Tahap 2 saat Dana darurat tercapai. Tidak ada NAB atau return palsu.

### Fase 6 — Laporan dan ekspor
Selesai. Laporan bulanan/tahunan/rentang, tiga grafik Chart.js lokal, anggaran vs realisasi, ekspor CSV UTF-8 BOM dengan proteksi formula.

### Fase 7 — Pengujian dan dokumentasi
Sebagian besar selesai.
- `cargo test` lulus 30 test: auth/login (8), api (1), format (3), keamanan (6), kegiatan (1), keuangan (5), onboarding (1), pwa (1), validasi (3), welcome (1). Cakupan termasuk login benar/salah, akun non-admin ditolak, command ganti password, isolasi antar pengguna, saldo, transfer bukan pengeluaran, anggaran lintas dompet, progres tabungan, investasi, pemecahan pengeluaran kegiatan, edit/hapus yang membuat saldo negatif ditolak, validasi field wajib, RBAC, trigger audit, enkripsi catatan/PII, dan aset PWA.
- Verifikasi manual di browser: pemasukan Rp400.000 → pengeluaran rokok Rp36.000 → kegiatan Rp50.000 diterima lalu pengeluaran Rp60.000 terpecah menjadi Rp50.000 Dana Kelompok + Rp10.000 Uang Saku → setoran tabungan Rp50.000 → pembelian investasi Rp25.000 → laporan dan CSV. Angka dashboard, anggaran, dan saldo cocok.
- Salin anggaran otomatis diverifikasi: membuka Januari 2027 menyalin anggaran Desember 2026.
- `npm run build` dan `cargo build --release` berhasil.
- README lengkap (instalasi, login, PWA, keamanan database, deploy, backup, error umum).

### Fase 8 — PWA (opsional)
Selesai. `manifest.webmanifest`, service worker (`/sw.js`), halaman `offline.html`, ikon 192/512/maskable, dan pendaftaran service worker. Aset statis di-cache; halaman login/keuangan tidak di-cache. Font Instrument Sans dibundel lokal lewat `@fontsource-variable/instrument-sans`.

## Yang belum / catatan

- Google OAuth sudah tidak dipakai; route `/auth/google/*` dimatikan.
- Password akun utama bisa diganti dengan `laravel akun:password Albani --password '...'`.
- Akun lama `budi@example.com` berperan user dan sengaja tidak bisa login.
- Edit pengeluaran yang tertaut kegiatan ditolak dengan pesan; hapus lalu catat ulang.
- Kode login Google (`src/http/handlers/social.rs`) dan `resources/views/auth/register.html` tidak dirutekan (kode mati) dan menunggu izin untuk dihapus.
- Folder starter React/Inertia sudah dihapus; frontend hanya `resources/js/app.js` + `resources/css/app.css`, dengan Alpine, Chart.js, dan font lokal.
- Database kini PostgreSQL (Supabase). 21 trigger audit sudah ditulis ulang ke PL/pgSQL; MySQL service lama tidak dipakai lagi.
- Deploy online belum dijalankan ke VPS/domain; artefak Docker + Caddy + systemd sudah disiapkan di `deploy/`.
- Database dipindah ke PostgreSQL (Supabase) dan Railway; lihat bagian 2026-12-09.

## 2026-12-09 — PostgreSQL/Supabase + Railway

- `Cargo.toml` memakai fitur `database-postgres`; seluruh opsi MySQL (InnoDB/utf8mb4) dibersihkan dari migration.
- 21 trigger audit ditulis ulang ke PL/pgSQL (`json_build_object`, `current_user`, `now()`).
- Migration `2026_12_10_000200_enable_row_level_security.rs` mengaktifkan RLS di schema `public` agar tabel tidak terbuka lewat API Supabase anon. Aplikasi tetap bisa karena konek sebagai pemilik tabel. (Migration RLS lama `2026_12_09_150000` sempat dihapus saat proyek memakai MySQL; proteksi dikembalikan lewat migration baru karena migration bersifat maju saja.)
- Test lokal: `cargo test` lulus 30 test pada PostgreSQL 17 (25 tabel, 24 RLS, 21 trigger).
- CI GitHub kini memakai service PostgreSQL 17.
- Tambah `railway.toml`, Dockerfile bind `0.0.0.0`, `trust_proxies(["*"])`, dan panduan `docs/DEPLOY-RAILWAY.md`.
- `AGENTS.md` A2 sudah diperbarui ke PostgreSQL/Supabase pada 2026-12-11 (sebelumnya masih menyebut MySQL).

## 2026-12-11 — Koneksi database diperbaiki + PostgreSQL lokal untuk test

- APP_KEY dibuat dan diisi di `.env` (sebelumnya kosong).
- `DATABASE_URL` diperbaiki ke Session pooler yang benar: `aws-1-ap-southeast-2.pooler.supabase.com`. Alamat lama (`aws-0-ap-southeast-1`) menghasilkan `tenant/user ... not found`.
- Ditemukan perilaku kerangka: klien PostgreSQL Laravel Rust **tidak** men-decode userinfo pada URL, jadi password yang mengandung karakter khusus harus ditulis apa adanya (bukan `%25`). Sudah dicatat di `docs/DEPLOY-RAILWAY.md`.
- Verifikasi dengan binary proyek: `fintrack migrate` → "No pending migrations found", `fintrack serve` → `/up` dan `/login` balas 200.
- PostgreSQL portabel 17.12 dipasang di `C:/Users/Administrator/pgsql-portable` (di luar repo) untuk menjalankan `cargo test`. Port 55432, database `fintrack_test`, autentikasi trust, hanya listen di 127.0.0.1. Data aplikasi tetap di Supabase; server ini hanya untuk test.
- Helper: `./scripts/pg-lokal.sh start|stop|status`. Jangan menjalankan `postgres.exe` langsung dari terminal Administrator (PostgreSQL menolak), gunakan script ini.
- `cargo test` lulus 30 test terhadap PostgreSQL lokal.

## 2026-12-11 — Perbaikan temuan keamanan

Laporan `docs/SECURITY-AUDIT-2026-12-11.md` (8 temuan) ditindaklanjuti; status per temuan ada di bagian "Status perbaikan" pada laporan itu.

- Login: rate limit `attempt` (atomik) dengan kunci IP + nama akun, `trust_proxies` hanya dari `TRUSTED_PROXIES` (default tidak percaya siapa pun), verifikasi bcrypt dummy saat nama tidak ada, pesan gagal seragam.
- Host: validasi dilakukan framework terhadap host `APP_URL` + subdomain (aktif di produksi); diuji: `Host: evil.example` → 400.
- Header keamanan global: CSP dengan nonce per request, HSTS saat HTTPS, Referrer-Policy, Permissions-Policy, `Cache-Control: no-store` untuk HTML/CSV.
- Ekspor CSV: `sel_aman` membuang CR/LF/TAB, memeriksa formula setelah spasi di depan, selalu mengutip sel (5 unit test).
- Enkripsi catatan fail-closed + log; `APP_PREVIOUS_KEYS` didokumentasikan untuk rotasi kunci.
- Dependensi: `serde_json` 1.0.157, `serde` 1.0.230; `cargo audit` bersih.
- Sisa yang saat itu sengaja dibiarkan (ditutup di bagian berikutnya): RBAC belum dipakai, versi framework tampil publik, RLS tanpa policy.
- `cargo test` lulus 36 test (31 integrasi + 5 unit); `cargo build` dan `npm run build` bersih.

## 2026-12-11 — RBAC dipakai, versi publik dihapus, RLS diberi policy

- `src/services/rbac.rs`: pemeriksaan izin lewat tabel `permissions` + `permission_role`. Halaman `/admin/audit` memakai izin `audit.view`, bukan membandingkan nama peran. Test `rbac_membaca_tabel_izin_bukan_nama_peran` mencabut izin dari peran admin dan membuktikan akses ditolak walau nama perannya tetap `admin`.
- Nomor versi framework tidak lagi tampil publik: `/api/version` menjawab `{"app":"FinTrack","status":"ok"}`, footer login dan halaman pengaturan tidak menampilkan versi.
- Migration `2026_12_11_000000_policy_tolak_akses_publik` menambahkan policy `tolak_akses_publik` (`USING (false)`) ke semua tabel `public`. Sudah dijalankan di Supabase: 24 tabel RLS, 24 policy. Pemilik tabel (`postgres`) tetap melewati RLS, jadi aplikasi tidak berubah.
- Teks usang diperbaiki: pengaturan (MySQL/phpMyAdmin/Google OAuth → PostgreSQL/Supabase, login nama + kata sandi), sidebar, halaman audit (TRIGGER PostgreSQL, status login hanya sukses/gagal, kolom Nama), dan teks batas login (10/menit per IP + 20/jam per nama akun).
- `cargo test` lulus 38 test (2 test baru: RBAC memakai tabel izin, halaman pengaturan menyebut PostgreSQL); `cargo check --all-targets`, `cargo build`, dan `npm run build` bersih.
