# Rencana Fase 0 — FinTrack

Status: rancangan untuk ditinjau sebelum implementasi Fase 1.
Tanggal audit: 8 Desember 2026.

## 1. Kondisi proyek saat ini

- Framework di `Cargo.lock`: `laravel-rust 0.2.0` (beta). Jangan upgrade tanpa izin.
- Tool lokal: Rust/Cargo 1.100.1, Node 24.22.1, npm 11.19.1, Laravel CLI 0.5.1.
- Ini masih scaffold bawaan: route welcome dan API version, model User, migration users/cache/jobs, dua tes starter, halaman React/Inertia Welcome dan Error.
- Belum ada tabel, service, route, atau halaman untuk fitur keuangan.
- `Cargo.toml` sudah mengaktifkan `database-mysql`, tetapi `src/config/database.rs` masih mendaftarkan koneksi bernama `postgres` seperti scaffold. `.env` ada; nilainya tidak disalin ke dokumen ini.
- `database/seeders/mod.rs` masih membuat akun `Test User`; penghapusannya direncanakan pada Fase 1A, tetapi file/data tidak akan dihapus tanpa persetujuan.
- Direktori proyek saat ini tidak memiliki `.git`; jadi belum ada commit atau checkpoint.
- Pemeriksaan awal: `cargo check`, `cargo test --no-run`, `npm run types:check`, `npm run check`, dan `npm run build` berhasil. Tes belum dieksekusi karena `refresh_database()` dengan MySQL dapat membuat database tes tambahan.

## 2. Riset framework dan keputusan teknis

Dokumentasi resmi yang ditinjau:
- Installation: https://laravel.com/rust/docs/installation
- Development: https://laravel.com/rust/docs/development
- Configuration: https://laravel.com/rust/docs/configuration
- Directory Structure: https://laravel.com/rust/docs/structure
- Routing: https://laravel.com/rust/docs/routing
- Validation: https://laravel.com/rust/docs/validation
- Database: https://laravel.com/rust/docs/database
- Migrations: https://laravel.com/rust/docs/migrations
- Schema Builder: https://laravel.com/rust/docs/schema
- Models: https://laravel.com/rust/docs/models
- Model Relationships: https://laravel.com/rust/docs/model-relationships
- Views: https://laravel.com/rust/docs/views
- Templates: https://laravel.com/rust/docs/templates
- Testing: https://laravel.com/rust/docs/testing
- Authentication: https://laravel.com/rust/docs/authentication
- Authorization: https://laravel.com/rust/docs/authorization
- Middleware: https://laravel.com/rust/docs/middleware
- CSRF: https://laravel.com/rust/docs/csrf
- Console: https://laravel.com/rust/docs/console
- Deployment: https://laravel.com/rust/docs/deployment

Implikasi untuk FinTrack:
- Laravel Rust masih beta dan perubahan sebelum 1.0 dapat memutus kompatibilitas. API harus diverifikasi terhadap docs versi terpasang 0.2.0 dan kompilator.
- Driver basis data dipilih dari scheme `mysql://` atau `mariadb://`; MariaDB perlu scheme `mariadb://`. Fitur Cargo MySQL sudah aktif. Konfigurasi koneksi di `src/config/database.rs` masih perlu disesuaikan.
- Migration adalah file Rust yang dikompilasi ke aplikasi; schema builder menyediakan integer besar, foreign key, indeks, dan constraint. Pada MySQL/MariaDB, operasi DDL bisa commit implisit, sehingga satu tabel per file adalah pilihan aman.
- Model menggunakan `#[model]`, relasi eksplisit, `create!`/`update!`, dan eager loading. Tidak ada lazy loading relasi.
- Web middleware bawaan memberi session dan proteksi CSRF. CSRF memeriksa mutasi request non-GET/HEAD/OPTIONS; form Jinja harus mengikuti cara token resmi di panduan Templates.
- Validasi request memakai struct `#[laravel::input]`/`Valid<T>` dan setiap input wajib menyatakan otorisasi (`anyone`, `authenticated`, atau hook authorize). Validasi tidak menggantikan pemeriksaan kepemilikan data.
- Testing menggunakan `#[laravel::test]`; `refresh_database()` mengisolasi basis data. Untuk MySQL/MariaDB, perlu server tersedia dan user DB berhak membuat database tes.
- `laravel dev` menjalankan web server, queue worker, dan Vite. Build produksi memerlukan `cargo build --release` serta `npm run build`; folder `public`, `resources/views`, dan `storage` harus tetap tersedia di samping binary.

## 3. Pilihan tampilan

Opsi A — Jinja views + Alpine.js, sesuai AGENTS.md:
- Kelebihan: mengikuti spesifikasi, HTML server-rendered, data form tidak perlu dikirim sebagai props React, Alpine cukup untuk modal/menu.
- Kekurangan: perlu menyesuaikan starter React/Inertia; dokumentasi framework dan starter lebih banyak mengarahkan ke Inertia, sehingga integrasi perlu diuji pada 0.2.0.

Opsi B — starter Inertia + React:
- Kelebihan: starter, routing halaman, validasi form Inertia, dan proses build sudah tersedia; lebih sedikit perubahan awal.
- Kekurangan: berbeda dari keputusan AGENTS.md yang mewajibkan Jinja dan Alpine; aplikasi menjadi lebih kompleks untuk pemula yang ingin fokus pada server-rendered views.

Rekomendasi: Opsi A, karena mempertahankan spesifikasi proyek. Untuk mengurangi risiko beta, gunakan API `view(...)`, template Jinja, CSRF, dan Vite yang dibuktikan di dokumentasi versi terpasang. Jangan menghapus file starter sebelum daftar jalur yang akan dihapus ditampilkan dan disetujui.

## 4. Authentication, CSRF, validasi, dan isolasi pengguna

- Gunakan `User` bawaan dengan `Authenticatable` dan session guard yang sudah terdaftar. Tambahkan halaman/handler login, register, logout dengan hash password dan sesi framework; tidak membuat kriptografi sendiri.
- Form pada route web memakai middleware CSRF bawaan. Semua form mutasi memiliki token menurut sintaks template yang didukung framework; jangan mengecualikan route mutasi dari middleware.
- `REGISTRATION_ENABLED` hanya mengendalikan register; login tetap tersedia. Batasi percobaan login menggunakan rate limiter bawaan.
- Setiap input form mempunyai struct bertipe, label, pesan error Bahasa Indonesia, aturan validasi server, dan deklarasi otorisasi.
- Semua query finansial selalu dibatasi `user_id` pengguna terautentikasi. Model detail/ubah/hapus mengambil record melalui scope user; record milik pengguna lain sebaiknya menghasilkan 404.
- Tambahkan tes lintas pengguna yang membuktikan pengguna A tidak bisa membaca, mengubah, atau menghapus data pengguna B.

## 5. Skema database usulan

Semua tabel keuangan memiliki `user_id` dan foreign key ke `users.id`, memakai InnoDB/utf8mb4_unicode_ci, timestamps UTC, serta nominal rupiah sebagai integer besar bertanda (`i64` di model). Nominal positif diverifikasi di service dan tes. Tanggal transaksi disimpan sebagai DATE.

1. `users` (bawaan, perlu penyesuaian bila diperlukan): identitas/auth; tambahkan tanggal uang saku bulanan dan harga rokok default hanya bila desain akhir memilih menyimpannya pada akun.
2. `wallets`: `id`, `user_id`, `name`, `kind` (uang_saku/dana_kelompok/tabungan/investasi), timestamps. Unique `(user_id, kind)`. Saldo tidak disimpan.
3. `categories`: `id`, `user_id`, `name`, `kind` (income/expense), nullable `budget_group` (rokok/jajan/kumpul_kelompok/dana_cadangan), `is_archived`, timestamps. Kategori yang pernah dipakai transaksi diarsipkan, bukan dihapus.
4. `transactions`: `id`, `user_id`, `type` (income/expense/transfer), `name`, `amount` (BIGINT), `transaction_date` (DATE), nullable `category_id`, nullable `source_wallet_id`, nullable `destination_wallet_id`, nullable `group_event_id`, nullable `note`, nullable `deleted_at`, timestamps. Index untuk `(user_id, transaction_date)`, `(user_id, type, transaction_date)`, dan relasi wallet/category/event. Income harus punya dompet tujuan; expense dompet sumber dan kategori; transfer dompet asal serta tujuan berbeda.
5. `budgets`: `id`, `user_id`, `category_id`, `year`, `month`, `amount` (BIGINT), timestamps. Unique `(user_id, category_id, year, month)`. Anggaran adalah rencana bulanan, bukan transaksi.
6. `savings_goals`: `id`, `user_id`, `name`, `target_amount` (BIGINT), `is_archived`, timestamps. Target default bernama Dana darurat dengan nilai Rp400.000.
7. `savings_transactions`: `id`, `user_id`, `savings_goal_id`, `transaction_id` (unique FK ke ledger), `kind` (deposit/withdrawal), `amount` (BIGINT), `transaction_date` (DATE), timestamps. Saldo/progres bersumber dari transaksi ledger, tidak ada saldo kedua.
8. `investments`: `id`, `user_id`, `name`, `manager`, `investment_type`, `current_value` (BIGINT nullable/manual), timestamps. Nilai modal berasal dari ledger.
9. `investment_transactions`: `id`, `user_id`, `investment_id`, `transaction_id` (unique FK ke ledger), `purchase_date` (DATE), `amount` (BIGINT), timestamps. Pembelian adalah transfer ke dompet Investasi, bukan pengeluaran.
10. `group_events`: `id`, `user_id`, `name`, `event_date` (DATE), `budget_amount` (BIGINT), `notes`, `status` (planned/completed), timestamps. Uang diterima dan pengeluaran aktual dihitung dari ledger yang terkait; tidak ada nominal penerimaan duplikat.

Pencatatan setoran/penarikan tabungan, pembelian investasi, dan pemindahan sisa kegiatan menulis ledger plus catatan modul dalam satu transaksi database. Penghapusan transaksi memakai soft delete; semua query harus scope `active()` secara eksplisit.

## 6. Perhitungan yang harus diuji

- Saldo dompet = pemasukan tujuan + transfer masuk − pengeluaran sumber − transfer keluar. Contoh: Uang Saku Rp400.000, belanja Rp175.000, transfer tabungan Rp50.000 menghasilkan saldo Rp175.000; transfer tabungan bukan pengeluaran.
- Realisasi anggaran = jumlah transaksi expense aktif dalam periode dan kelompok kategori yang sama, dari semua dompet. Contoh: Rokok Rp36.000 dibayar dari Dana Kelompok tetap menambah realisasi Rokok Rp36.000.
- Kegiatan kelompok: jika Rp50.000 diterima dan pengeluaran acara Rp60.000, transaksi pengeluaran dipecah Rp50.000 dari Dana Kelompok dan Rp10.000 dari Uang Saku; keduanya masuk kategori Kumpul kelompok dan pratinjau ditampilkan sebelum simpan.
- Dana darurat: progres = jumlah setoran yang terkait target dikurangi penarikan; target awal Rp400.000. Setoran Rp50.000 per bulan menghasilkan Rp50.000/400.000 = 12,5%; estimasi awal sekitar 8 bulan bila ritme tersebut berlanjut.
- Pengeluaran/transfer bertanggal mundur, edit, atau soft-delete harus menghitung ulang dampak dan menolak perubahan yang membuat saldo dompet mana pun negatif.

## 7. Risiko beta dan mitigasi

- API framework masih beta: gunakan hanya API yang tercantum di docs 0.2.0; jalankan `cargo check` setelah tiap tahap; jangan upgrade.
- Integrasi Jinja pada starter Inertia/React: validasi route/view minimal lebih dulu sebelum migrasi tampilan; jangan menghapus starter tanpa persetujuan daftar path.
- MySQL DDL/foreign key: gunakan migration satu tabel per file, InnoDB, dan uji pada MySQL/MariaDB lokal; jangan menjalankan `migrate:fresh`.
- Tes dapat membuat database bernomor dan memerlukan hak `CREATE DATABASE`: verifikasi koneksi dan hak DB sebelum menjalankan tes; tidak menampilkan `.env`.
- Repo belum memiliki Git: sebelum perubahan besar, buat checkpoint/version control atau salinan yang disetujui pengguna; jangan mengklaim commit tersedia.
- Tidak ada saldo snapshot: semua perhitungan berasal dari ledger; indeks dan pagination diperlukan saat data bertambah.
- Tanggal: waktu sistem/database UTC, tanggal transaksi DATE; helper tunggal mengonversi jam ke Asia/Jakarta.
- Tidak ada data NAB/return palsu: nilai terkini investasi hanya input manual pengguna.

## 8. Token desain dan rute awal

Token: forest `#1F3D2E`, hover `#2D5A43`, warm white `#FAF8F3`, putih `#FFFFFF`, garis `#E5E2DA`, teks `#1C1C1A`, teks sekunder `#6B6B63`, positif `#2E7D4F`, peringatan `#B7791F`, bahaya `#A94442`. Radius 6–8 px, tanpa gradient/emoji ikon; gunakan SVG inline; nominal pakai tabular numerals. Font lokal setelah pilihan font dan lisensi diverifikasi.

Rute halaman awal: `/login`, `/register` (sesuai flag), `/logout`, `/dashboard`, `/pemasukan`, `/pengeluaran`, `/anggaran`, `/kegiatan-kelompok`, `/tabungan`, `/investasi`, `/laporan`, `/pengaturan`. CRUD memakai pola resource index/create/store/show/edit/update/destroy; seluruh route finansial berada di middleware auth. Tambahkan filter tanggal/kategori/bulan/tahun sesuai modul.

## 9. Urutan kerja yang disarankan

1. Fase 1A: MySQL config (tanpa menampilkan secret), migration, model, relasi, scope `active()`, formatter Rupiah, helper Asia/Jakarta, onboarding, tes unit/service. Jangan menjalankan migration ke database pengguna sebelum konfirmasi.
2. Fase 1B: layout dan komponen, autentikasi, CSRF, register flag, dashboard kosong, tes auth dan isolasi.
3. Fase 2: CRUD income/expense, ledger, saldo dan dashboard dasar.
4. Fase 3: budget dan group events.
5. Fase 4: savings.
6. Fase 5: investment.
7. Fase 6: reports, Chart.js lokal, CSV aman.
8. Fase 7: audit, responsif, tes final, README dan backup.

Rujukan proyek: `AGENTS.md` dan `docs/PROMPT-FASE.md`. Rencana ini belum menjalankan migration; implementasi awal formatter Rupiah dan tesnya sudah dimulai setelah pengguna meminta dilanjutkan.