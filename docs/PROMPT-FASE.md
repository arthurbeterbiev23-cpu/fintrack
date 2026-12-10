# FinTrack — Prompt Per Fase (untuk Google Antigravity)

> **Catatan (Desember 2026).** Dokumen ini adalah catatan historis prompt per fase saat proyek masih memakai MySQL. Database sudah pindah ke **PostgreSQL/Supabase** dan aturan terbaru ada di `AGENTS.md` A2 serta `docs/DEPLOY-RAILWAY.md`. Langkah MySQL/phpMyAdmin di bawah tidak dipakai lagi.

> **Peringatan.** Laravel Rust masih beta (dirilis 1 Desember 2026) dan bisa berubah sebelum versi 1.0. AI kemungkinan belum mengenalnya, jadi aturan di `AGENTS.md` memaksa AI membaca dokumentasi resmi dulu.

## Cara pakai

1. **Install alat.** Rust 1.99 atau lebih baru (rustup.rs; di Windows biasanya perlu Microsoft C++ Build Tools), Node.js LTS, Git, lalu Laravel CLI. macOS atau Linux: `curl -fsSL https://laravel.com/install.sh | sh`. Windows (PowerShell): `powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"`. Buka terminal baru dan jalankan `laravel --version`. Hasilnya harus diawali `Laravel CLI`.

   **Cek dulu mana yang sudah terpasang.** Buka terminal (di Antigravity lewat menu Terminal, atau PowerShell di Windows), lalu jalankan satu per satu. Pasang hanya yang belum ada.
   - `rustc --version` dan `cargo --version`. Rust harus versi 1.99 atau lebih baru. Kalau lebih lama, jalankan `rustup update`.
   - `node --version` dan `npm --version`. Kalau muncul nomor versi, sudah terpasang.
   - `git --version`.
   - `laravel --version`. Hasilnya harus diawali `Laravel CLI`. Kalau diawali tulisan lain, ada installer Laravel lain (Herd atau Composer) yang menimpa. Lihat bagian "Resolving PATH conflicts" di dokumentasi instalasi Laravel Rust.
   - Khusus Windows, tes C++ Build Tools: jalankan `cargo new tes`, lalu `cd tes`, lalu `cargo run`. Kalau muncul `Hello, world!`, sudah beres. Kalau muncul error `linker` atau `link.exe not found`, pasang Microsoft C++ Build Tools. Setelah selesai tes, hapus folder `tes`.
   - Kalau muncul pesan "command not found" atau "tidak dikenali", programnya belum terpasang. Pasang yang itu saja, buka terminal baru, lalu cek ulang.

   **Kalau perintah install Laravel CLI di Windows gagal** dan yang muncul teks HTML panjang berisi "Just a moment...", berarti laravel.com memblokir PowerShell dengan pemeriksaan bot. Pakai installer yang sama dari repositori rilis resmi Laravel di GitHub (jalankan di PowerShell biasa):
   ```
   powershell -ExecutionPolicy Bypass -c "irm https://github.com/laravel/cli-releases/releases/download/v0.3.0/laravel-cli-installer.ps1 | iex"
   ```
   Setelah selesai, buka terminal baru dan jalankan `laravel --version`. Kalau perintah `laravel` tidak dikenali, baca pesan terakhir installer untuk melihat folder tempat program dipasang, lalu tambahkan folder itu ke PATH. Cara manual: unduh `laravel-cli-x86_64-pc-windows-msvc.zip` dari `https://github.com/laravel/cli-releases/releases` (untuk CPU ARM64 pilih `laravel-cli-aarch64-pc-windows-msvc.zip`; cek jenis CPU dengan `echo $env:PROCESSOR_ARCHITECTURE`, hasil `AMD64` berarti x64), ekstrak, lalu taruh file program di dalamnya (seharusnya bernama `laravel.exe`) di folder yang sudah ada di PATH.

2. **Buat proyek** di terminal: `laravel new fintrack --rust`, lalu `cd fintrack`. Sebelum Fase 1, nyalakan MySQL/MariaDB (tombol Start pada MySQL di XAMPP Control Panel, atau Start All di Laragon), buka phpMyAdmin, lalu buat database `fintrack` dengan collation `utf8mb4_unicode_ci`.
3. **Buka folder `fintrack` di Antigravity** (Open Folder atau buka sebagai project).
4. **Salin file `AGENTS.md` ke root folder `fintrack`.** Taruh file `PROMPT-FASE.md` ini di `fintrack/docs/` (buat foldernya kalau belum ada). Setelah itu cek di panel Customizations bahwa aturan `AGENTS.md` terdaftar. Antigravity memotong satu file aturan yang lebih dari 24.000 byte, dan `AGENTS.md` ini masih di bawah batas itu, jadi jangan menambahkan teks panjang ke dalamnya.

   **Apa itu root folder?** Root folder adalah folder paling atas dari proyek, yaitu folder `fintrack` itu sendiri (misalnya `C:\Users\Administrator\Documents\fintrack`), tempat file `Cargo.toml` dan `.env` berada. Jadi `AGENTS.md` ditaruh langsung di dalam `fintrack`, sejajar dengan `Cargo.toml`, bukan di dalam subfolder seperti `src` atau `docs`.

   **Caranya di Windows:**
   - Buka File Explorer, lalu buka folder tempat file diunduh (biasanya Downloads).
   - Salin `AGENTS.md` (klik kanan, Copy), buka `Documents\fintrack`, lalu tempel (klik kanan, Paste). Kalau Windows menanyakan soal menimpa file, pilih Replace.
   - Di dalam `fintrack`, buat folder baru bernama `docs` (klik kanan, New, Folder), lalu tempel `PROMPT-FASE.md` ke dalam `docs`.
   - Cara lain: seret kedua file langsung ke daftar file di sisi kiri Antigravity.
   - Cek hasilnya: di daftar file Antigravity, `AGENTS.md` harus muncul sejajar dengan `Cargo.toml`, dan `PROMPT-FASE.md` ada di dalam `docs`. Nama filenya harus persis `AGENTS.md`. Kalau namanya `AGENTS (1).md` atau berakhiran `.txt`, ganti namanya. Supaya ekstensi file terlihat, di File Explorer pilih View, Show, lalu File name extensions.

5. **Atur kebijakan terminal** agar Antigravity meminta persetujuanmu sebelum menjalankan perintah (di wizard awal, pilihan yang disarankan adalah Review-driven). Baca setiap permintaan sebelum menyetujui, dan tolak yang menghapus folder.
6. **Pakai Planning mode** untuk setiap fase. Di mode itu agent membuat dokumen Implementation Plan dulu, dan kamu bisa membaca serta memberi komentar sebelum ada file yang disentuh. Fast mode cukup untuk perbaikan kecil.
7. **Satu percakapan baru per fase.** Tempel satu prompt fase di bawah. Di akhir tiap fase, minta agent menulis ringkasan ke `docs/PROGRESS.md` (termasuk versi Laravel Rust yang terpasang), dan di awal fase berikutnya minta ia membacanya dulu. Bikin commit git di akhir tiap fase yang kamu setujui, dan export database `fintrack` lewat phpMyAdmin (menu Export, format SQL) sebelum mulai fase baru.
8. **Menjalankan aplikasi:** `laravel dev`, lalu buka `http://127.0.0.1:8000`. Perintah itu harus berjalan setiap kali mau memakai aplikasi.
9. **Kalau agent tidak bisa membuka dokumentasi Laravel Rust,** tempel link halaman docs langsung ke percakapan, atau pakai tombol "Copy as markdown" di halaman docs dan simpan hasilnya sebagai file di `docs/laravel-rust/`.
10. **Kuota.** Paket gratis memakai batas mingguan, dan model yang tersedia berbeda tiap paket. Pilih model terkuat yang tersedia di pemilih model, dan jangan memulai fase besar kalau kuota hampir habis.
11. **Jangan upgrade Laravel Rust di tengah proyek,** kecuali kamu sengaja memintanya.

---

# PROMPT PER FASE (tempel satu per percakapan baru)

## FASE 0 — Riset dan perencanaan (belum ada kode)

> Baca seluruh aturan di `AGENTS.md`. Jangan menulis kode dulu. Kerjakan ini:
> 1. **Riset dokumentasi.** Baca halaman berikut di `https://laravel.com/rust/docs`: Installation, Development, Configuration, Directory Structure, Routing, Validation, Database, Migrations, Schema, Models, Model Relationships, Views, Templates, Testing, Deployment, serta bagian Security (authentication dan authorization), Middleware, dan console commands. Cari dan baca juga panduan agent yang dibuat otomatis oleh `laravel new` di proyek ini (misalnya di folder `.agents/` atau `skills/`). Laporkan dengan bahasa sederhana apa yang kamu pelajari dan versi persis Laravel Rust yang terpasang.
> 2. **Periksa proyek bawaan.** Jelaskan struktur proyek hasil `laravel new`: apa yang sudah ada (halaman login/register? halaman React?) dan apa yang belum.
> 3. **Beri dua opsi untuk tampilan,** lengkap dengan kelebihan dan kekurangan dalam bahasa sederhana, lalu beri rekomendasi dan tunggu pilihan saya. Opsi A: views Jinja dengan Alpine.js (sesuai spesifikasi). Opsi B: mengikuti starter bawaan (Inertia dan React). Jelaskan mana yang lebih berisiko di versi beta.
> 4. Jelaskan rencana authentication, CSRF, validasi dengan pesan Indonesia, dan pembatasan data per pengguna.
> 5. Usulkan skema database lengkap (tabel, kolom, tipe data, constraint, relasi) yang sesuai aturan A4.
> 6. Jelaskan dengan contoh angka cara menghitung: saldo setiap dompet, realisasi anggaran per kelompok anggaran, sisa kegiatan kelompok beserta pemecahan transaksi saat kekurangan, dan progres Dana darurat.
> 7. Daftar risiko karena framework ini masih beta (bagian yang mungkin berubah atau belum lengkap) beserta cara kamu memitigasinya.
> 8. Usulkan design tokens final, daftar halaman beserta route-nya, dan urutan file untuk Fase 1.
>
> Tunggu persetujuan saya sebelum mulai Fase 1.

## FASE 1A — Fondasi data

> Kerjakan Fase 1A sesuai rencana Fase 0 yang sudah disetujui (`docs/FASE-0-RENCANA.md`) dan aturan terbaru di `AGENTS.md`. Jangan mengerjakan tampilan atau halaman login di fase ini. Kerjakan: (1) konfigurasi database MySQL/MariaDB di `src/config/database.rs` dan `.env` (pastikan `APP_KEY` terisi tanpa menampilkan isinya), (2) migration untuk semua tabel (satu tabel per file, InnoDB, utf8mb4_unicode_ci), (3) semua model beserta relasinya dan scope `active()`, (4) service `format` (Rupiah), `waktu` (Asia/Jakarta), dan `onboarding::setup_akun_baru` dalam satu transaction, (5) hapus seeder `Test User` bawaan starter, (6) test untuk `setup_akun_baru`, pemformat Rupiah, dan helper waktu.
>
> Selesai jika: `laravel migrate` berhasil dan seluruh tabel muncul di phpMyAdmin, build dan test lulus, dan tidak ada data palsu di database. Beri daftar tabel yang harus saya lihat di phpMyAdmin.

## FASE 1B — Tampilan dasar dan autentikasi

> Kerjakan Fase 1B setelah saya menyetujui Fase 1A. Lepas file starter Inertia/React sesuai Opsi A, tapi sebelum menghapus apa pun tampilkan daftar jalur lengkapnya dan tunggu persetujuan saya. Pasang Alpine.js dan Tailwind sesuai design tokens, font lokal, layout dengan sidebar (menu geser di mobile), komponen dasar (button, input, select, alert, modal, empty state), halaman error 403/404/419/5xx berbahasa Indonesia, authentication (register, login, logout, flag `REGISTRATION_ENABLED`, pembatas percobaan login, CSRF di setiap form) dengan validasi dan pesan Indonesia, serta dashboard kosong. Tambahkan test: register beserta `setup_akun_baru`, login, logout, `REGISTRATION_ENABLED=false`, dan isolasi data antar pengguna.
>
> Selesai jika: saya bisa menjalankan `laravel dev`, register, login, logout, dan melihat dashboard kosong dengan sidebar yang berfungsi di desktop dan HP. Akun baru otomatis punya 4 dompet, kategori, dan anggaran awal. Test lulus. Beri daftar yang harus saya cek di browser dan perintah terminal berurutan.

## FASE 2 — Pemasukan, pengeluaran, dashboard dasar

> Kerjakan Fase 2: CRUD pemasukan dan pengeluaran (validasi server, filter, pencarian, pagination, tabel rapi), service perhitungan saldo dompet sesuai A4 (saldo tidak boleh negatif), fitur khusus rokok dan jajan, serta dashboard dasar dengan stat card, saldo per dompet, riwayat terakhir, dan filter bulan/tahun. Tambahkan test untuk pemasukan, pengeluaran yang mengurangi dompet yang tepat, saldo, dan isolasi data antar pengguna.
>
> Selesai jika: semua angka dashboard berubah sesuai transaksi yang saya input, dan test lulus.

## FASE 3 — Anggaran dan kegiatan kelompok

> Kerjakan Fase 3: halaman anggaran (ubah nominal, kelompok anggaran, sisa, persentase, progress bar, peringatan 80% dan 100%), halaman kegiatan kelompok sesuai A4 (sisa, pilihan pindah ke Uang Saku lewat transfer, pemecahan transaksi saat kekurangan dengan pratinjau), bagian "Dana kelompok terpakai bulan ini" di dashboard, pengingat uang saku, dan ringkasan akhir bulan dengan tombol pindah ke tabungan. Tambahkan test untuk anggaran, persentase, Dana Kelompok vs Uang Saku, dan pemecahan transaksi.
>
> Selesai jika: mengubah anggaran dan mencatat pengeluaran dari dompet berbeda menghasilkan angka yang benar di semua halaman, dan test lulus.

## FASE 4 — Tabungan

> Kerjakan Fase 4: modul tabungan sesuai A4 dan A5 (target Dana darurat, setoran, penarikan, edit, hapus, target baru, progres, estimasi waktu). Setoran dan penarikan adalah transfer antar dompet yang dijalankan dalam satu transaction. Tambahkan test: transfer ke tabungan tidak dihitung sebagai pengeluaran, target dan estimasi dihitung benar.
>
> Selesai jika: setoran Rp50.000 menaikkan saldo Tabungan, menurunkan Uang Saku, tidak menaikkan total pengeluaran, dan test lulus.

## FASE 5 — Investasi

> Kerjakan Fase 5: modul investasi reksadana sesuai A4 dan A5 (produk manual, transaksi pembelian sebagai transfer ke dompet Investasi, nilai terkini manual, untung/rugi dan persentase, grafik modal, keterangan risiko, rencana bertahap yang hanya menyarankan). Tambahkan test: tidak ada double counting, perhitungan untung/rugi benar.
>
> Selesai jika: pembelian Rp25.000 mengurangi Uang Saku, menambah modal investasi, tidak masuk pengeluaran, dan test lulus.

## FASE 6 — Laporan dan ekspor

> Kerjakan Fase 6: halaman laporan dengan Chart.js sesuai A5, pilihan periode (bulanan, tahunan, rentang tanggal), grafik pada dashboard, dan ekspor CSV yang aman. Semua grafik memakai data dari database dan file Chart.js lokal.
>
> Selesai jika: setiap laporan cocok dengan angka di halaman lain dan file CSV terbuka rapi di Excel.

## FASE 7 — Pengujian akhir, perapihan, dokumentasi

> Kerjakan Fase 7: lengkapi test sampai 11 poin berikut tercakup (pemasukan benar, pengeluaran mengurangi dompet tepat, dana kelompok tidak tercampur, transfer tabungan bukan pengeluaran, tidak ada double counting investasi, saldo benar, anggaran bekerja, persentase anggaran benar, target tabungan benar, untung/rugi investasi benar, tidak bisa mengakses data pengguna lain). Cek seluruh halaman di ukuran desktop dan HP, hapus tombol atau halaman yang hanya dekorasi, jalankan semua pemeriksaan kode yang tersedia di proyek dan perbaiki, lalu periksa semua poin di A8.
>
> Siapkan panduan backup lewat phpMyAdmin sesuai bagian Backup di A7 (tanpa console command tambahan).
>
> Buat README.md berisi: persyaratan sistem (Rust 1.99+, MySQL atau MariaDB lewat XAMPP atau Laragon, Node.js, Git, Laravel CLI, Microsoft C++ Build Tools di Windows), cara install Laravel CLI dan mengatasi konflik PATH (`laravel --version` harus diawali `Laravel CLI`), instalasi proyek, membuat database `fintrack` di phpMyAdmin, pengaturan `.env`, `laravel migrate`, `laravel dev`, cara build produksi (`npm run build` dan `cargo run --release`, termasuk catatan bahwa folder `resources/views` harus ikut di samping program), cara backup database, akun demo (jika ada), penjelasan fitur, cara menjalankan test, versi Laravel Rust yang dipakai beserta catatan bahwa framework ini masih beta, dan cara mengatasi error umum (konflik PATH, port sudah dipakai, error koneksi database (MySQL belum dinyalakan atau kata sandi salah), error Node atau Vite, kompilasi pertama yang lama). Berikan perintah terminal berurutan yang mudah diikuti pemula.

## FASE 8 (opsional) — PWA

**Catatan untuk kamu sebelum memakai fase ini.** Data FinTrack tersimpan di database MySQL/MariaDB lokal, jadi PWA di sini hanya bisa menyimpan tampilan (CSS, JS, ikon) agar aplikasi bisa dipasang seperti aplikasi biasa. Data tetap tidak bisa dibuka saat program tidak berjalan. Selain itu, browser hanya mengaktifkan service worker di `localhost` atau alamat HTTPS. Artinya PWA berjalan di laptop yang sama, tapi tidak akan aktif kalau HP membuka alamat IP laptop lewat HTTP biasa. Untuk dipakai dari HP dengan benar, aplikasi perlu di-hosting dengan HTTPS. Pakai fase ini hanya setelah kamu memutuskan aplikasi akan dipakai dari mana.

> Kerjakan Fase 8: tambahkan web app manifest (nama, ikon, warna tema dari design tokens), service worker yang menyimpan aset statis, dan halaman offline sederhana yang menjelaskan bahwa program lokal belum berjalan. Jelaskan dengan jujur batasannya kepada saya. Jangan membuat antrean sinkronisasi offline dan jangan menyimpan data keuangan di browser pada versi ini.
>
> Selesai jika: aplikasi bisa dipasang dari browser di laptop lewat `localhost`, dan halaman offline muncul saat program dimatikan.
