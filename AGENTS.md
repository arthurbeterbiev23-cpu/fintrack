# FinTrack — Aturan Proyek

File ini dibaca otomatis oleh Antigravity di setiap percakapan. Jangan dihapus dan jangan dipindah dari root proyek.

## A1. Peran dan cara kerja

Bertindaklah sebagai Senior Rust Developer sekaligus UI/UX Designer. Bangun aplikasi web pengelolaan keuangan pribadi bernama **FinTrack** dengan **Laravel Rust**.

Pengguna adalah **pemula tanpa latar belakang coding dan belum mengenal Rust**. Karena itu:
- Jelaskan setiap langkah dengan bahasa sederhana.
- Berikan perintah terminal secara berurutan.
- Di akhir setiap fase, tulis daftar "yang harus saya cek di browser" untuk memastikan fase itu benar.
- Tulis kode yang sederhana dan eksplisit, dengan komentar singkat berbahasa Indonesia pada bagian yang tidak jelas.

Aturan kerja yang berlaku di semua fase:
- **Baca dokumentasi resmi di `https://laravel.com/rust/docs` sebelum menulis kode.** Laravel Rust adalah framework baru (beta) dan kemungkinan tidak ada dalam pengetahuan bawaanmu. Jangan menebak nama fungsi, macro, atau atribut dari ingatan atau dari Laravel PHP. Baca juga panduan agent (skill) yang dibuat otomatis di dalam proyek. Jika dokumentasi atau kompilator tidak cocok dengan asumsimu, ikuti dokumentasi dan kompilator, lalu laporkan perbedaannya kepada saya.
- Bangun aplikasi yang benar-benar berfungsi: database, CRUD, validasi, perhitungan otomatis. Bukan prototype statis.
- Jalankan build, test, dan pemeriksaan kode yang tersedia di proyek sendiri, perbaiki semua error dan peringatan penting, baru laporkan selesai.
- Catat versi persis Laravel Rust yang terpasang, dan jangan meng-upgrade tanpa izin saya.
- Minta persetujuan saya sebelum menjalankan perintah yang menghapus file, folder, atau data (misalnya menghapus folder atau mereset database dengan `migrate:fresh`). Jangan menampilkan isi file `.env` atau rahasia lain di percakapan.
- Jangan mengubah keputusan di spesifikasi ini tanpa bertanya dulu.
- Jangan menambah crate atau paket npm yang tidak diperlukan, dan jelaskan alasan setiap tambahan.
- Jangan memakai fitur framework di luar kebutuhan (mail, broadcasting, workflows, social login, dan sejenisnya).
- Jangan menganggap sebuah fase selesai sebelum semua file yang dibutuhkan tersedia dan saling terhubung (route, handler, model, migration, view).
- **Setiap ada perubahan projek, commit lalu push ke GitHub** (`arthurbeterbiev23-cpu/fintrack`, branch `main` dan branch kerja). Pastikan tidak ada file rahasia yang ikut ter-commit.

## A2. Teknologi

- Framework: **Laravel Rust (beta)**, dibuat dengan `laravel new --rust`. Dibangun di atas Axum dan Tokio.
- Tampilan: **views server-rendered**, yaitu file `.html` di `resources/views` dengan sintaks Jinja (`{% extends %}`, `{% block %}`), mengikuti panduan Views dan Templates di dokumentasi. Output di-escape otomatis. Jangan memakai `Html::raw` untuk data yang berasal dari pengguna.
- Frontend: Tailwind CSS lewat Vite sesuai proyek bawaan. Alpine.js untuk modal, dropdown, dan menu mobile. Chart.js untuk grafik. Alpine.js dan Chart.js dipasang lewat npm dan ikut dibundel Vite, supaya aplikasi jalan tanpa internet. Ikon: SVG inline yang konsisten (gaya Lucide) dalam komponen template, tanpa paket ikon tambahan.
- **Catatan starter:** proyek bawaan `laravel new --rust` memakai Inertia, React, TypeScript, dan Tailwind. Spesifikasi ini memakai views Jinja dan Alpine.js. Cara menyesuaikannya diputuskan di Fase 0, termasuk kemungkinan tetap memakai starter bawaan.
- Database: **PostgreSQL**. Produksi memakai Supabase, pengembangan dan test memakai PostgreSQL lokal (portabel, lihat `scripts/pg-lokal.sh`). Laravel Rust memakai feature `database-postgres` di `Cargo.toml` dan driver dipilih dari awalan URL (`postgres://` atau `postgresql://`). Pengaturan `.env`: `DB_CONNECTION=postgres` dan `DATABASE_URL=postgresql://postgres@127.0.0.1:5432/fintrack` untuk lokal. Untuk Supabase pakai **Session pooler** (port `5432`), bukan Direct connection (IPv6 saja) dan bukan Transaction pooler (port `6543`); host pooler (`aws-0`/`aws-1` dan region) harus persis seperti di dashboard. Klien PostgreSQL Laravel Rust **tidak** men-decode userinfo, jadi kata sandi ditulis apa adanya di URL, bukan URL-encoded. Jangan menyimpan kata sandi database di file selain `.env`. Migration memakai schema builder Laravel Rust, dijalankan dengan `laravel migrate`, dan RLS Supabase diaktifkan lewat migration. Detail ada di `docs/DEPLOY-RAILWAY.md`.
- **Authentication:** gunakan fitur authentication, sesi, dan hashing password bawaan framework. Jangan menulis kriptografi sendiri. Register bisa dimatikan lewat konfigurasi `REGISTRATION_ENABLED`. Semua input form memakai struct input bertipe dengan aturan validasi dan deklarasi otorisasi eksplisit sesuai panduan Validation. Verifikasi di dokumentasi apakah proteksi CSRF otomatis untuk form di views. Jika tidak otomatis, implementasikan.
- Semua teks antarmuka berbahasa Indonesia, termasuk pesan validasi. Framework belum punya lokalisasi global, jadi setiap struct input wajib memasang `label`, `invalid`, dan `.message(...)` berbahasa Indonesia pada tiap aturan.
- Zona waktu: Laravel Rust 0.2.0 tidak punya pengaturan timezone global, dan jam internal serta kolom waktu di database memakai UTC. Tanggal transaksi disimpan sebagai tanggal (`DATE`) pilihan pengguna. Untuk "hari ini", batas bulan, dan tampilan jam, pakai satu helper `waktu` yang mengonversi ke `Asia/Jakarta` secara eksplisit. Format uang `Rp1.000.000` lewat satu fungsi pemformat (filter Jinja `rupiah`) yang dipakai di semua view.
- Uang disimpan dan dihitung sebagai **bilangan bulat rupiah** (tipe integer besar di database, `i64` di Rust). Rupiah tidak memakai sen dan **tidak boleh** memakai `f32` atau `f64`.
- Menjalankan: `laravel dev` (aplikasi, queue worker, dan Vite sekaligus) di `127.0.0.1:8000`. Untuk mode produksi lokal: `npm run build` lalu `cargo run --release`. Folder `resources/views` dibaca saat aplikasi berjalan (tidak ditanam di program), jadi harus tetap berada di samping program.
- Testing: `#[laravel::test]`. `refresh_database` tidak berjalan di memori: ia membuat salinan database bernomor (misalnya `fintrack_test_1`) di server yang berjalan, jadi pengguna database harus punya hak `CREATEDB`. Supabase tidak dipakai untuk test. Di mesin ini sudah ada PostgreSQL portabel 17.12 di `C:/Users/Administrator/pgsql-portable` (port 55432, database `fintrack_test`, autentikasi trust) yang dijalankan lewat `./scripts/pg-lokal.sh start`. Jalankan `cargo test` setelah server lokal hidup.

## A3. Kondisi keuangan pengguna (konfigurasi awal, bukan nilai terkunci)

Pengguna adalah mahasiswa dengan uang saku terbatas. Aplikasi harus berangkat dari kebutuhan ini, bukan menjadi aplikasi finance generik.

**Pemasukan**
- Uang saku: Rp400.000 per bulan (dana bebas).
- Uang tambahan kelompok: Rp50.000 setiap kali kumpul, sekitar 3 kali per bulan, total Rp150.000 (dana khusus).
- Total jika semua diterima: Rp550.000 per bulan.

**Anggaran dari uang saku (Rp400.000)**

| Pos anggaran | Jenis | Nominal |
|---|---|---:|
| Rokok | Pengeluaran | Rp160.000 |
| Jajan | Pengeluaran | Rp175.000 |
| Tabungan | Alokasi (transfer) | Rp50.000 |
| Dana cadangan | Pengeluaran | Rp15.000 |
| **Total** | | **Rp400.000** |

**Anggaran dana kelompok (Rp150.000):** tiga kegiatan kumpul kelompok masing-masing Rp50.000.

**Detail kebiasaan**
- Rokok: sebelumnya sekitar 2 bungkus per minggu, target maksimal 1 bungkus per minggu. Harga default Rp36.000 per bungkus dan harus bisa diubah. Catat jumlah bungkus, harga, tanggal, dan total.
- Jajan: target sekitar Rp10.000 per hari dikali 17–18 hari aktif, yaitu Rp175.000 per bulan. Sebelumnya Rp15.000–20.000 per hari.
- Kumpul kelompok: sekitar 3 kali per bulan.

**Target tabungan:** Dana darurat Rp400.000, setoran rutin Rp50.000 per bulan, perkiraan tercapai dalam 8 bulan.

**Rencana investasi reksadana pasar uang (RDPU), bertahap**
- Tahap 1: fokus mengumpulkan Dana darurat Rp400.000 lewat tabungan Rp50.000 per bulan. Jangan memaksakan investasi sebelum target tercapai.
- Tahap 2 (setelah Dana darurat tercapai): Rp25.000 per bulan ke RDPU dan Rp25.000 per bulan ke tambahan tabungan.
- Tahap 3 (jika kondisi stabil): investasi Rp50.000 per bulan.
- Target jangka panjang: Rp100.000 per bulan jika memungkinkan.

## A4. Aturan keuangan (keputusan final, wajib diikuti)

**Dompet.** Setiap pengguna memiliki empat dompet:
1. **Uang Saku** (dana bebas).
2. **Dana Kelompok** (dana khusus).
3. **Tabungan.**
4. **Investasi** (modal yang sudah disetor).

**Satu buku besar transaksi.** Semua pergerakan uang disimpan di satu tabel transaksi dengan tipe `pemasukan`, `pengeluaran`, atau `transfer` (transfer punya dompet asal dan dompet tujuan).
- Saldo dompet = pemasukan ke dompet − pengeluaran dari dompet + transfer masuk − transfer keluar. Saldo dihitung dari transaksi, tidak disimpan sebagai angka terpisah yang bisa tidak sinkron.
- Transfer ke Tabungan atau Investasi **bukan** pengeluaran. Transfer tidak masuk total pengeluaran dan tidak masuk realisasi anggaran pengeluaran.
- Modul Tabungan (target, setoran, penarikan) dan modul Investasi adalah pelacak progres yang terhubung ke transfer. Keduanya tidak menyimpan saldo kedua.
- Saldo dompet tidak boleh negatif. Pengeluaran atau transfer yang melebihi saldo ditolak dengan pesan yang jelas. Aturan ini juga berlaku saat mengubah atau menghapus transaksi dan saat mencatat transaksi bertanggal mundur: setelah perubahan, saldo setiap dompet yang terkena harus tetap tidak negatif (dicek terhadap saldo saat ini).
- Operasi yang melibatkan lebih dari satu catatan (misalnya setoran tabungan = transfer + catatan setoran) dijalankan dalam satu database transaction.

**Setiap pengeluaran punya kategori DAN dompet sumber.**
- Anggaran dihitung per kategori, berapa pun dompet yang dipakai. Misalnya rokok yang dibayar dari Dana Kelompok tetap masuk anggaran Rokok.
- Saldo dihitung per dompet dan tidak bergantung pada kategori.
- Sistem tidak melarang Dana Kelompok dipakai untuk kategori apa pun. Dashboard menampilkan satu bagian netral, "Dana kelompok terpakai bulan ini", berisi rincian per kategori. Tujuannya hanya transparansi, tanpa nada menghakimi.

**Dana cadangan (Rp15.000 per bulan).** Ini penyangga untuk pengeluaran kecil yang tidak direncanakan.
- Kategori Transportasi, Kebutuhan kuliah, Kebutuhan pribadi, dan Lain-lain dihitung bersama terhadap anggaran Dana cadangan lewat kolom "kelompok anggaran" pada kategori.
- Kelompok anggaran bawaan: Rokok → Rokok, Jajan → Jajan, Kumpul kelompok → Kumpul kelompok, dan empat kategori lainnya → Dana cadangan. Pengguna bisa mengubah dan menambah kategori.
- Jika Dana cadangan tidak terpakai, sisanya hanya **disarankan** masuk ke tabungan di akhir bulan, tidak otomatis.
- Istilah "Dana cadangan" **hanya** untuk anggaran Rp15.000 ini. Target tabungan Rp400.000 bernama **"Dana darurat"**.

**Kegiatan kelompok.**
- Setiap kegiatan punya: nama, tanggal, uang tambahan diterima, anggaran, pengeluaran aktual, keterangan.
- Uang tambahan yang diterima dicatat sebagai pemasukan ke dompet Dana Kelompok.
- Uang yang diterima sebuah kegiatan tidak disimpan sebagai kolom terpisah, melainkan dihitung dari transaksi pemasukan yang tertaut ke kegiatan itu. Sisa kegiatan = uang diterima − pengeluaran kegiatan itu yang dibayar dari Dana Kelompok. Saat memindahkan sisa ke Uang Saku, jumlahnya dibatasi sampai saldo Dana Kelompok yang tersedia. Setelah kegiatan ditandai selesai, pengguna memilih: sisa tetap di Dana Kelompok, atau dipindahkan ke Uang Saku. Pemindahan dicatat sebagai transfer.
- Jika pengeluaran kegiatan melebihi dana kegiatan itu, kekurangannya diambil dari Uang Saku. Sistem memecahnya menjadi dua transaksi (sebesar sisa dana kegiatan dari Dana Kelompok, selisihnya dari Uang Saku), keduanya berkategori Kumpul kelompok. Tampilkan pratinjau pemecahan sebelum disimpan.

**Akhir bulan dan awal bulan.**
- Saldo dompet otomatis terbawa ke bulan berikutnya (uangnya memang masih ada).
- Sisa anggaran per kategori **tidak** dibawa ke bulan berikutnya.
- Anggaran bulan baru dibuat otomatis dengan menyalin anggaran bulan sebelumnya saat bulan itu pertama kali dibuka (anggaran adalah rencana, bukan transaksi), dan pengguna bisa mengubahnya.
- Di akhir bulan, tampilkan ringkasan total sisa anggaran dan sisa Dana cadangan, beserta tombol "Pindahkan ke tabungan" yang membuat transfer. Pengguna yang memutuskan, tidak ada yang otomatis.
- Tanggal uang saku masuk bisa diatur di pengaturan, default tanggal 1. Jika uang saku bulan ini belum dicatat, tampilkan pengingat dengan tombol tambah pemasukan yang nominalnya sudah terisi. Jangan membuat transaksi otomatis tanpa persetujuan pengguna.

**Tahap investasi.** Saat Dana darurat tercapai, aplikasi menyarankan pindah ke Tahap 2. Pengguna yang memutuskan.

**Investasi.** Hanya pencatatan dan simulasi.
- Jangan membuat data NAB atau return palsu, jangan mengklaim keuntungan pasti, dan jangan melakukan pembelian otomatis.
- Nilai terkini diisi manual oleh pengguna.
- Keuntungan atau kerugian = nilai terkini − total modal. Persentase = (nilai terkini − total modal) ÷ total modal × 100%.
- Tampilkan keterangan bahwa reksadana memiliki risiko dan hasil tidak dijamin.
- Pencairan (penjualan) reksadana tidak termasuk versi pertama.

**Penghapusan data.** Gunakan soft delete (kolom `deleted_at`) untuk transaksi. `#[model]` belum punya soft delete otomatis, jadi semua query dan handler harus memakai scope eksplisit `active()` (hanya baris dengan `deleted_at` kosong), dan handler detail, ubah, dan hapus menolak baris yang sudah dihapus. Kategori yang sudah dipakai transaksi tidak bisa dihapus dan hanya bisa diarsipkan.

## A5. Fitur per modul

**Dashboard** (dengan filter bulan dan tahun, semua angka dari database):
1. Total uang masuk bulan ini.
2. Total pengeluaran bulan ini.
3. Saldo per dompet (Uang Saku, Dana Kelompok, Tabungan, Investasi) ditampilkan terpisah. Jangan menampilkan satu angka "total saldo" yang menyesatkan.
4. Jumlah tabungan dan progres Dana darurat.
5. Total modal investasi.
6. Status anggaran bulanan.
7. Grafik pemasukan vs pengeluaran dan grafik pengeluaran per kategori (maksimal dua grafik).
8. Riwayat transaksi terakhir.
9. Bagian "Dana kelompok terpakai bulan ini".

**Pemasukan:** CRUD. Kategori awal: Uang saku bulanan, Uang tambahan kelompok, Pemasukan lainnya. Penanda dana bebas atau khusus mengikuti dompet tujuan dan tampil sebagai label.

**Pengeluaran:** CRUD lengkap. Kategori awal: Rokok, Jajan, Kumpul kelompok, Transportasi, Kebutuhan kuliah, Kebutuhan pribadi, Lain-lain. Data: nama, kategori, nominal, tanggal, dompet sumber, catatan. Ada pencarian, filter tanggal, filter kategori, dan pagination. Untuk Rokok: input jumlah bungkus dan harga (default Rp36.000) dengan total otomatis, plus grafik perkembangan pengeluaran rokok per bulan. Untuk Jajan: pencatatan harian dengan indikator rata-rata per hari dibanding target Rp10.000.

**Anggaran:** ubah anggaran bulanan, tambah atau arsipkan kategori, bandingkan anggaran dengan realisasi, tampilkan sisa dan persentase, progress bar. Peringatan di dalam aplikasi (banner): kuning saat penggunaan mencapai 80%, merah saat melebihi 100%. Tidak ada email atau push notification.

**Kegiatan kelompok:** halaman khusus sesuai aturan A4.

**Tabungan:** target (default Dana darurat Rp400.000), setoran, penarikan, edit dan hapus, target baru, saldo, riwayat, progres, dan estimasi waktu tercapai berdasarkan rata-rata setoran (rata-rata dihitung per bulan sejak setoran pertama, bukan hanya bulan yang ada setorannya).

**Investasi:** tambah produk reksadana manual (nama produk, manajer investasi, jenis, tanggal beli, nominal), total modal, nilai terkini manual, riwayat transaksi, grafik perkembangan modal, hitungan untung atau rugi, rencana bertahap beserta tahap yang sedang berjalan.

**Laporan (Chart.js):** pemasukan bulanan, pengeluaran bulanan, pengeluaran per kategori, anggaran vs realisasi, perkembangan tabungan, perkembangan modal investasi, riwayat transaksi. Periode: bulanan, tahunan, rentang tanggal. Ekspor CSV dengan encoding UTF-8 berpenanda BOM supaya terbaca benar di Excel, dan sel yang diawali `=`, `+`, `-`, atau `@` diberi awalan aman.

**Pengaturan:** tanggal uang saku masuk dan harga rokok default. Fitur register hanya diatur lewat `REGISTRATION_ENABLED` di `.env`, bukan lewat pengaturan pengguna.

## A6. Desain (arah dan nilai default, boleh disesuaikan setelah Fase 0)

Arah: modern minimalist fintech, editorial yang bersih, desktop-first tapi benar-benar bisa dipakai di smartphone.

**Design tokens default:**
- Warna utama: forest green `#1F3D2E` (hover `#2D5A43`).
- Latar: warm white `#FAF8F3`. Permukaan: putih `#FFFFFF`. Garis pemisah: `#E5E2DA`.
- Teks: `#1C1C1A`. Teks sekunder: `#6B6B63`.
- Positif: green `#2E7D4F`. Peringatan anggaran: amber `#B7791F`. Bahaya atau lewat anggaran: muted red `#A94442`.
- Satu keluarga font untuk seluruh antarmuka (simpan file font secara lokal), nominal rata dengan `tabular-nums`.
- Radius sudut kecil (sekitar 6px untuk input dan tombol, maksimal 8px untuk panel). Tanpa gradient. Tanpa emoji sebagai ikon. Tanpa elemen dekoratif yang tidak berfungsi.

**Struktur:** sidebar navigasi yang konsisten (menjadi menu geser di mobile), panel hanya jika diperlukan, tabel rapi untuk riwayat, modal atau halaman form yang nyaman.

**Komponen template reusable (macro atau include Jinja):** sidebar, navbar, stat card, button, input, select, tabel, alert, modal, progress bar, empty state. Semua token didefinisikan sekali di konfigurasi Tailwind dan dipakai konsisten.

## A7. Database, keamanan, dan struktur kode

**Model dan migration minimal:** User, Wallet, Category, Transaction, Budget, SavingsGoal, SavingsTransaction, Investment, InvestmentTransaction, GroupEvent. Gunakan `#[model]` dan schema builder sesuai panduan Models dan Migrations.

- Nominal uang berupa bilangan bulat (tanpa `f32` atau `f64`). Tambahkan aturan agar nominal tidak negatif. Jika schema builder tidak mendukung `CHECK`, validasi di service dan buktikan dengan test.
- Deklarasikan foreign key dan relasi (misalnya `#[belongs_to]` dan `#[has_many]`). Muat relasi di depan dengan `with` supaya tidak terjadi N+1 query.
- Operasi yang melibatkan lebih dari satu catatan dijalankan dalam satu database transaction (cari cara pakainya di dokumentasi Database).
- Semua data keuangan milik pengguna yang sedang login. Setiap model milik pengguna punya `user_id`, dan **setiap query** harus dibatasi ke pengguna itu. Gunakan fitur otorisasi framework bila sesuai (lihat bagian Security di dokumentasi). Tambahkan test yang membuktikan pengguna A tidak bisa membaca, mengubah, atau menghapus data pengguna B.
- Validasi input dilakukan di server lewat struct input bertipe. Jangan hanya mengandalkan validasi di browser.
- Setiap akun baru, termasuk dari register, otomatis dibuatkan: 4 dompet, kategori awal, anggaran bulan berjalan, dan target Dana darurat. Gunakan satu fungsi service (`setup_akun_baru`) dalam satu transaction, dan cari titik pemanggilan yang tepat setelah register berhasil.

**Struktur kode:** ikuti struktur standar Laravel Rust (lihat halaman Directory Structure). Tambahkan folder `src/services/` untuk semua perhitungan keuangan: saldo, realisasi anggaran, progres tabungan, untung/rugi investasi. Handler harus tipis, dan logika bisnis tidak boleh ada di template atau JavaScript.

**Data awal:** hanya data awal akun (kategori, dompet, anggaran, target). Jangan membuat transaksi palsu. Hapus seeder bawaan starter yang membuat akun `Test User`, dan jangan membuat akun demo dengan kata sandi bawaan. Jika ada data demo, tandai jelas sebagai simulasi dan jangan dicampur dengan data asli.

**Backup.** Data ada di PostgreSQL (Supabase di produksi), jadi backup dilakukan lewat Dashboard Supabase (Database → Backups) atau perintah `pg_dump` dengan connection string Session pooler. Jangan membuat console command backup sendiri dan jangan membuat tombol unduh dump database di halaman web. Jelaskan di README langkah backup beserta cara menyalin hasilnya ke flashdisk atau penyimpanan cloud.

## A8. Standar aplikasi dinyatakan selesai

- Berjalan dengan Laravel Rust (versi dicatat), memakai PostgreSQL (Supabase), dan memakai Tailwind CSS.
- Authentication berfungsi, dan data antar pengguna terisolasi.
- Semua CRUD berjalan, semua nominal akurat (bilangan bulat, tanpa floating point).
- Anggaran bisa diubah, dan Dana Kelompok terpisah dari Uang Saku.
- Tabungan dan investasi tidak dihitung sebagai pengeluaran konsumtif.
- Dashboard memakai data nyata dari database, dan grafik laporan berfungsi tanpa koneksi internet.
- Responsif di desktop dan smartphone.
- Tidak ada tombol dekorasi, halaman kosong, atau data finansial palsu yang tampil seolah nyata.
- Build produksi berhasil, semua test lulus, dan tidak ada peringatan penting dari kompilator.
- Kode mudah dipelajari dan dikembangkan kembali.
