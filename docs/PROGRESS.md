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
- Kode login Google (`src/http/handlers/social.rs`) dan `resources/views/auth/register.html` sudah dihapus; route `/auth/google/*` dan `/register` tetap tidak ada (dijaga test).
- Kolom `provider`/`provider_id` di tabel `users` dibiarkan karena migration bersifat maju saja; nilainya tidak dipakai login.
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

## 2026-12-11 — Optimasi performa halaman (query + database lokal)

Pengukuran awal (Supabase Session Pooler Sydney, ~200 ms per round-trip): dashboard 6,9 s / 38 query, laporan 6,1 s / 34 query, pengeluaran 4,6 s / 21 query, pengaturan 0,9 s / 4 query.

- Pengembangan lokal kini memakai PostgreSQL portabel `127.0.0.1:55432` (database `fintrack`, lihat README); URL Supabase disimpan di `.env.production` (di-ignore git). `SESSION_DRIVER=file` menghapus 2 query sesi per request.
- `buku::snapshot_transaksi`: satu query `LEFT JOIN` ke kategori + dua dompet untuk seluruh rentang grafik, lalu semua metrik (ringkasan, anggaran, per kategori, dana kelompok, seri 6 bulan) dihitung di memori.
- `buku::saldo_dompet`/`saldo_kind` memakai `SUM(CASE ...)` di SQL, bukan memuat seluruh riwayat transaksi.
- `buku::rokok_per_bulan`, `progres_tabungan`, dan `uang_saku_belum_dicatat` memakai satu query agregasi/EXISTS.
- `laporan::index` memakai satu query `date_trunc('month')` + `UNION ALL` (transaksi, tabungan, investasi) dan menghitung kumulatif di Rust; tidak ada lagi loop 6–24 bulan.
- Query independen di dashboard, laporan, dan pengeluaran dijalankan dengan `tokio::join!`.
- Hasil terukur (database lokal, `cargo build` debug): dashboard 41–57 ms / 8 query, laporan 29–45 ms / 4 query, pengeluaran 22–29 ms / 5 query. `cargo test` lulus 42 test (4 unit test baru untuk agregasi di memori).
- Data Supabase disalin ke database lokal `fintrack` dengan `pg_dump --schema=public` (24 tabel, 1 user, 4 dompet, 10 kategori, 4 transaksi, 1 kegiatan, 14 audit log, 93 login log; jumlah baris identik dengan Supabase). Untuk libpq/psql, password harus di-`unquote` dulu (`%25` → `%`); dump berisi `CREATE SCHEMA public` dibuang karena schema itu sudah ada. Database kosong sebelumnya dipertahankan dengan nama `fintrack_kosong`.

## 2026-12-11 — Tes UI Playwright dan perbaikan bug

Laporan lengkap: `docs/UI-TEST-2026-12-11.md`. Tes dijalankan pada salinan database `fintrack_ui_test`, bukan data asli.

- Bug 1: pesan validasi semua form bernama tidak pernah tampil (framework menyimpan di `form_errors.<form>`, template membaca `errors`). 7 template diperbaiki; `error()` inline memakai `form="..."`. Ditambah test regresi login gagal.
- Bug 2: filter bulan/tahun di dashboard, pemasukan, dan anggaran tidak berfungsi karena CSP memblokir `onchange` inline. Diganti `@change="$el.form.submit()"`.
- Bug 3: konfirmasi hapus/arsip tidak muncul (CSP memblokir `onsubmit` inline). Diganti `@submit` Alpine + `preventDefault`.
- Bug 4: form edit pengeluaran rokok selalu memakai Rp36.000, bukan `user_settings.default_cigarette_price`. Kini memakai helper `harga_rokok_default`.
- Hasil akhir: 41/41 cek alur utama lulus (0 console/page error); putaran CRUD 14 cek, 12 lulus dan 2 gagal karena ekspektasi tes yang salah tulis (angka Rp401.000 dan judul "Des 2026"), bukan bug aplikasi. `cargo test` lulus 43 test, `cargo check --all-targets` bersih.
