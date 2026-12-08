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
Selesai.
- Layout sidebar responsif (drawer di mobile), komponen tombol/input/alert/progress/empty/pagination, halaman error 403/404/419/500 Bahasa Indonesia.
- Register (flag `REGISTRATION_ENABLED`), login dengan rate limit 5/menit, logout, CSRF di semua form.
- Dashboard kosong dengan data nyata.
- Test: register + data awal, login gagal, logout, halaman butuh login, isolasi data antar pengguna.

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
- `cargo test` lulus 15 test: auth (5), format (3), keuangan (5), onboarding (1), welcome (1). Cakupan: register + data awal, login gagal, logout, halaman butuh login, isolasi antar pengguna termasuk 404 saat ubah data orang lain, saldo, transfer bukan pengeluaran, anggaran lintas dompet, progres tabungan, investasi tanpa double counting.
- Verifikasi manual di browser: register → login → pemasukan Rp400.000 → pengeluaran rokok Rp36.000 → kegiatan Rp50.000 diterima lalu pengeluaran Rp60.000 terpecah menjadi Rp50.000 Dana Kelompok + Rp10.000 Uang Saku → setoran tabungan Rp50.000 → pembelian investasi Rp25.000 → laporan dan CSV. Angka dashboard, anggaran, dan saldo cocok.
- Salin anggaran otomatis diverifikasi: membuka Januari 2027 menyalin anggaran Desember 2026.
- `npm run build` dan `cargo build --release` berhasil.
- README lengkap (instalasi, backup, error umum).
- Belum ada test otomatis untuk pemecahan transaksi kegiatan lewat HTTP (diverifikasi manual).

## Yang belum / catatan

- PWA (Fase 8 opsional) belum dikerjakan.
- Font lokal belum dibundel; antarmuka memakai system font stack.
- Edit pengeluaran yang tertaut kegiatan tidak menghitung ulang pemecahan; gunakan hapus lalu catat ulang bila perlu.
- Test flag `REGISTRATION_ENABLED=false` belum otomatis (butuh environment terpisah); perilakunya diverifikasi manual.
- Folder starter React/Inertia tidak dihapus (menunggu persetujuan), tetapi tidak dipakai lagi: Vite hanya membangun `resources/js/app.js` dan `resources/css/app.css`.
