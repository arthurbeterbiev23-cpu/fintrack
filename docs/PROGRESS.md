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
Selesai, lalu diubah sesuai permintaan terbaru: **login hanya lewat Google Gmail**.
- Layout sidebar responsif (drawer di mobile), komponen tombol/input/alert/progress/empty/pagination, halaman error 403/404/419/500 Bahasa Indonesia.
- Login Google OAuth (`/auth/google/redirect`, `/auth/google/callback`) memakai fitur social login framework. Tidak ada form email/kata sandi; `POST /login` dan `/register` tidak tersedia.
- Ketat: email wajib verified dari Google, wajib berakhiran `@gmail.com`, akun dicari lewat `provider_id` stabil, percobaan redirect dibatasi 20/menit/IP, sesi disimpan di database (SESSION_DRIVER=database).
- Data login di database: tabel `users` menyimpan `provider`, `provider_id`, `email_verified_at`, `last_login_at`; kolom `password` nullable dan tidak pernah dipakai lagi.
- Test (social fake): login Google membuat akun + data awal, menolak email non-Gmail, menolak email belum verified, menangani pembatalan, memastikan route password/register mati, logout, halaman butuh login, isolasi data antar pengguna.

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
- `cargo test` lulus 18 test: auth/Google (8), format (3), keuangan (5), onboarding (1), welcome (1). Cakupan: login Google + data awal, penolakan email non-Gmail dan belum verified, pembatalan, route password mati, logout, halaman butuh login, isolasi antar pengguna termasuk 404 saat ubah data orang lain, saldo, transfer bukan pengeluaran, anggaran lintas dompet, progres tabungan, investasi tanpa double counting.
- Verifikasi manual di browser (sebelum login Google diaktifkan): pemasukan Rp400.000 → pengeluaran rokok Rp36.000 → kegiatan Rp50.000 diterima lalu pengeluaran Rp60.000 terpecah menjadi Rp50.000 Dana Kelompok + Rp10.000 Uang Saku → setoran tabungan Rp50.000 → pembelian investasi Rp25.000 → laporan dan CSV. Angka dashboard, anggaran, dan saldo cocok.
- Salin anggaran otomatis diverifikasi: membuka Januari 2027 menyalin anggaran Desember 2026.
- `npm run build` dan `cargo build --release` berhasil.
- README lengkap (instalasi, login Google, backup, error umum).
- Belum ada test otomatis untuk pemecahan transaksi kegiatan lewat HTTP (diverifikasi manual).
- Login Google belum diuji ke server Google sungguhan karena kredensial OAuth belum diisi; alur diuji dengan `social::fake()`.
- `cargo test` lulus 24 test, termasuk RBAC admin vs pengguna, trigger audit INSERT/UPDATE, tampilan halaman audit, enkripsi catatan, dan enkripsi log login.

## Yang belum / catatan

- Kredensial Google OAuth (`GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`) belum diisi, jadi tombol login Google belum aktif sampai kamu membuat OAuth client di Google Cloud Console. Langkahnya ada di README.
- Akun lama yang dibuat dengan kata sandi (misalnya hasil verifikasi manual) tidak bisa login lagi. Akun akan tertaut otomatis bila login Google memakai email Gmail yang sama; akun non-Gmail harus dibuat ulang lewat Google.
- PWA (Fase 8 opsional) belum dikerjakan.
- Font lokal belum dibundel; antarmuka memakai system font stack.
- Edit pengeluaran yang tertaut kegiatan tidak menghitung ulang pemecahan; gunakan hapus lalu catat ulang bila perlu.
- Folder starter React/Inertia tidak dihapus (menunggu persetujuan), tetapi tidak dipakai lagi: Vite hanya membangun `resources/js/app.js` dan `resources/css/app.css`.
