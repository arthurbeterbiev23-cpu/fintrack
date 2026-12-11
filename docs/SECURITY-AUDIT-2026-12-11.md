# Laporan Pengecekan Kerentanan — FinTrack

Tanggal: 11 Desember 2026
Target: `C:\fintrack` (Laravel Rust 0.2.0, build debug) — instance lokal `http://127.0.0.1:8000`, database Supabase
Metode: review kode sumber (whitebox) + pengujian dinamis terbatas pada permukaan publik & sesi milik pemilik aplikasi
Otorisasi: pemilik proyek (permintaan langsung)

## Ringkasan

| # | Temuan | Tingkat |
|---|---|---|
| 1 | Rate limit login bisa dilewati (X-Forwarded-For + race condition) → brute force tanpa batas | **Tinggi** |
| 2 | Open redirect setelah login lewat `Host` / `X-Forwarded-Host` | **Sedang** |
| 3 | Enumerasi nama akun lewat beda waktu respons login | Rendah |
| 4 | Formula/row injection pada ekspor CSV (proteksi tidak lengkap) | Rendah |
| 5 | Header keamanan tidak ada (CSP, HSTS, Referrer-Policy, Permissions-Policy) + tidak ada `Cache-Control: no-store` | Rendah |
| 6 | Enkripsi catatan fail-open + rotasi APP_KEY membuat catatan lama tak terbaca | Rendah |
| 7 | 3 advisory dependensi `serde_json` 1.0.154 + `serde` 1.0.229 (yanked) | Rendah |
| 8 | Catatan informasi (CORS, channel broadcast, RBAC, RLS, event IDOR, versi) | Info |

Yang sudah baik (terverifikasi): CSRF aktif di semua mutasi (419), session ID dirotasi saat login, logout benar-benar mematikan sesi, seluruh handler memfilter `user_id` (tidak ada IDOR nyata), tidak ada SQL mentah, input bertipe (tidak ada mass assignment), error tidak membocorkan stack trace, RLS Supabase aktif, PII dienkripsi, `.env` tidak masuk git.

## Status perbaikan — 11 Desember 2026

Delapan temuan ditindaklanjuti pada hari yang sama. Ringkasan bukti:

| # | Status | Perubahan dan bukti |
|---|---|---|
| 1 | **Selesai** | `trust_proxies` dibaca dari `TRUSTED_PROXIES` (default kosong; `*` ditolak). Rate limit memakai `rate_limit::attempt` (atomik) dengan dua kunci: per IP (10/menit) dan per nama akun (20/jam). Test baru `rate_limit_login_tidak_bisa_dilewati_lewat_x_forwarded_for`: 14 percobaan dengan X-Forwarded-For berputar → maksimal 10 diproses, sisanya 429. |
| 2 | **Selesai** | Host divalidasi middleware framework terhadap host `APP_URL` + subdomain (aktif di `APP_ENV=production`; di local/testing pemeriksaan ini memang dilewati). Diuji manual di build produksi: `Host: localhost:8000` → 200, `Host: app.localhost:8000` → 200, `Host: evil.example` → 400. `X-Forwarded-Host` kiriman klien diabaikan: `Location` tetap menunjuk host asli. `TRUSTED_HOSTS` (opsional) kini tetap menyertakan host `APP_URL` saat dipakai. |
| 3 | **Selesai** | Saat nama tidak ditemukan atau akun bukan admin, handler menjalankan `hash::make` atas kata sandi yang dikirim (biaya bcrypt setara) sebelum menolak, sehingga waktu respons tidak membedakan nama yang ada. Pesan gagal juga sama untuk ketiga kasus. |
| 4 | **Selesai** | `sel_aman` membuang CR/LF/TAB, memeriksa formula setelah spasi di depan dibuang (`" =1+1"`, `"\t=1+1"`), menetralkan `'`, dan selalu membungkus sel dengan kutip ganda. 5 unit test baru di `src/http/handlers/laporan.rs`. |
| 5 | **Selesai** | Middleware global `header_keamanan`: CSP per-request dengan nonce (dipakai di tag `<script>`), HSTS saat HTTPS, `Referrer-Policy: same-origin`, `Permissions-Policy`, dan `Cache-Control: no-store` untuk HTML/CSV. Terverifikasi pada respons `/login` di build produksi. |
| 6 | **Sebagian** | Enkripsi catatan kini fail-closed (gagal → simpan dibatalkan + log), PII gagal → tidak dicatat, ciphertext yang tidak bisa dibuka ditampilkan sebagai `[catatan tidak dapat dibuka]`, bukan teks acak. Rotasi kunci didukung lewat `APP_PREVIOUS_KEYS` (didokumentasikan di `.env.example`). Sisa: 5 baris `login_logs` hasil pengujian dienkripsi dengan kunci sementara yang sudah hilang dan tidak bisa dibuka; tidak ada catatan transaksi yang terdampak (0 baris terenkripsi saat diperiksa). |
| 7 | **Selesai** | `serde_json` 1.0.157 dan `serde` 1.0.230 (versi yanked diganti). `cargo audit` bersih untuk 405 crate. |
| 8 | **Selesai** | CORS `api/*` dibatasi ke metode GET; channel broadcast contoh yang selalu `true` dihapus; `group_event_id` kini diverifikasi milik pengguna yang login (404 bila bukan). RBAC sekarang benar-benar dipakai: `/admin/audit` dijaga izin `audit.view` dari tabel `permissions`/`permission_role` (test baru mencabut izin dari peran admin dan akses tetap ditolak). Versi framework tidak lagi tampil publik: `/api/version` hanya `{"app":"FinTrack","status":"ok"}`, footer login dan pengaturan tanpa nomor versi. RLS tidak lagi tanpa policy: migration `2026_12_11_000000_policy_tolak_akses_publik` memberi policy `tolak_akses_publik` (`USING (false)`) pada 24 tabel `public` (diverifikasi di Supabase: 24 RLS, 24 policy). `APP_DEBUG=true` hanya di `.env` lokal. Sisa: kode Google (`social.rs`, `auth/register.html`) masih ada tetapi tidak dirutekan. |

Regresi dijalankan ulang setelah perubahan: `cargo test` lulus seluruh suite (unit + integrasi) terhadap PostgreSQL lokal; `cargo build` bersih.

---

## 1. TINGGI — Rate limit login bisa dilewati sepenuhnya

**Dua akar masalah, keduanya terverifikasi.**

### 1a. `trust_proxies(["*"])` membuat `X-Forwarded-For` dipercaya dari siapa pun

`src/app.rs:26`
```rust
middleware.trust_proxies(["*"]);
```

Handler login memakai IP klien sebagai kunci rate limit:

`src/http/handlers/auth.rs:33-36`
```rust
let limit = Limit::per_minute(5);
let kunci = format!("login:{}", masuk.request().ip());
rate_limit::check(&kunci, limit).await??;
```

Karena semua proxy dipercaya (`TrustProxies::All` di `laravel-rust-http-0.2.0/src/http/middleware/proxies.rs`), nilai `X-Forwarded-For` yang dikirim klien dipakai apa adanya sebagai `request.ip()`. Setiap nilai XFF baru = kuota baru.

**Bukti (dua pengujian terpisah):**
```
Kontrol — 8x password salah, tanpa XFF, dari 127.0.0.1:
  [200, 200, 200, 200, 200, 429, 429, 429]

Uji — 9x password salah, X-Forwarded-For berputar 203.0.113.1..9:
  [200, 200, 200, 200, 200, 200, 200, 200, 200]     <- tidak pernah 429
```

### 1b. Rate limit tidak atomik (check-then-hit)

`rate_limit::check` hanya membaca, `hit` menambah — dua langkah terpisah. Request paralel semuanya lolos pemeriksaan sebelum ada yang menambah hitungan.

**Bukti:** 12 request login paralel dari satu IP (kuota 5/menit) → **12/12 lolos (200), 0 kena 429**.

### Dampak

- Tidak ada lockout akun, tidak ada MFA pada login password → penebakan kata sandi tanpa batas terhadap akun admin tunggal (`Albani`).
- Bcrypt 12 rounds membatasi laju (~3-4 tebakan/detik/worker pada build release), tapi tanpa batas waktu itu berubah dari "5 per menit" menjadi puluhan ribu per jam.
- Efek samping: kolom IP di `login_logs` (dienkripsi) bisa dipalsukan → integritas jejak audit.
- `X-Forwarded-Host` juga dipercaya karena alasan yang sama → lihat temuan #2.

### Perbaikan

1. Ganti `trust_proxies(["*"])` dengan rentang IP edge yang nyata (Railway) atau baca dari env, mis. `middleware.trust_proxies(env_var("TRUSTED_PROXIES").split(','))`.
2. Rate limit jangan hanya per IP: kunci gabungan `login:{ip}:{nama}` + hitung kegagalan per akun, dan pakai operasi atomik (mis. `rate_limit::attempt` yang menambah dalam satu operasi, bukan `check` lalu `hit`).
3. Tambahkan lockout bertahap per akun (mis. 10 gagal → tunggu 15 menit) dan pertimbangkan MFA/TOTP.
4. Idealnya verifikasi password tetap dijalankan walau user tidak ada (dummy hash) agar waktu respons seragam — sekaligus menutup temuan #3.

---

## 2. SEDANG — Open redirect setelah login lewat Host / X-Forwarded-Host

Redirect dibangun sebagai URL absolut dari header Host request (dan XFH dipercaya karena `trust_proxies(["*"])`).

**Bukti:**
```
GET /dashboard  (X-Forwarded-Host: evil.example)  -> 302 Location: http://evil.example/login
POST /login     (kredensial benar, XFH sama)      -> 302 Location: http://evil.example/dashboard
GET /dashboard  (Host: evil.example)              -> 302 Location: http://evil.example/login
```

**Prasyarat:** penyerang harus bisa membuat request korban tiba dengan `Host`/`X-Forwarded-Host` yang dikendalikan (akses langsung via IP:port, atau proxy hulu yang meneruskan XFH kiriman klien). Browser biasa mengirim Host asli, jadi dampak nyatanya terbatas pada skenario itu atau cache poisoning bila ada cache bersama.

**Perbaikan:** validasi Host terhadap allowlist (`APP_URL` + domain resmi) di middleware, atau hasilkan redirect relatif; batasi `trust_proxies`.

---

## 3. RENDAH — Enumerasi nama akun lewat waktu respons

Login memverifikasi bcrypt hanya bila user ditemukan (`src/http/handlers/auth.rs:38-46`); nama yang tidak ada langsung dikembalikan.

**Bukti (n=10 per grup, XFF berputar agar tidak kena 429):**
```
nama ada    (Albani)          : median 6760 ms  (stdev 918)
nama tidak ada (zzz-...)      : median 1534 ms  (stdev 103)
selisih median               : 5226 ms  (≈ 4.4x, jauh di atas 2σ)
```
Nilai absolut besar karena build debug; di release selisihnya tetap ada (bcrypt vs tanpa bcrypt).

**Perbaikan:** jalankan verifikasi terhadap hash dummy saat user tidak ditemukan, atau pakai pesan/waktu konstan.

---

## 4. RENDAH — Formula/row injection pada ekspor CSV

`src/http/handlers/laporan.rs:258-266`
```rust
fn sel_aman(nilai: &str) -> String {
    let bersih = nilai.replace('"', "\"\"");
    if bersih.starts_with('=') || bersih.starts_with('+') || bersih.starts_with('-') || bersih.starts_with('@') {
        format!("'{bersih}")
    } else { bersih }
}
```
Hanya memeriksa karakter berbahaya di posisi pertama. Nilai seperti `" =1+1"` (spasi di depan), `"\t=1+1"`, `"\r=1+1"` lolos; newline di nama/kategori juga memecah baris CSV (baris palsu). Dampak terbatas karena data berasal dari pengguna sendiri, tapi file CSV bisa dibagikan/diunggah ke tool lain.

**Perbaikan:** trim/`\t\r\n` di depan sebelum cek, dan selalu bungkus nilai dalam kutip ganda dengan escape, plus tolak CR/LF atau ganti jadi spasi.

---

## 5. RENDAH — Header keamanan tidak ada

Terverifikasi pada `/login`, `/dashboard`, `/pemasukan`, `/laporan`, `/admin/audit`, `/laporan/ekspor`:

| Header | Status |
|---|---|
| `Content-Security-Policy` | tidak ada |
| `Strict-Transport-Security` | tidak ada |
| `Referrer-Policy` | tidak ada |
| `Permissions-Policy` | tidak ada |
| `Cache-Control: no-store` (halaman berisi data keuangan & CSV) | tidak ada |
| `X-Frame-Options` / `X-Content-Type-Options` | ada (`SAMEORIGIN` / `nosniff`) |

Tanpa `no-store`, halaman berisi saldo/transaksi dan CSV bisa tersimpan di cache browser atau cache perantara. Tanpa CSP tidak ada lapisan kedua bila suatu saat ada XSS.

**Perbaikan:** middleware header global: CSP dasar (`default-src 'self'`), HSTS (setelah HTTPS), `Referrer-Policy: same-origin`, `Permissions-Policy` minimal, dan `Cache-Control: no-store` untuk semua respons terautentikasi.

---

## 6. RENDAH — Enkripsi catatan fail-open + rotasi APP_KEY

`src/services/keamanan.rs:5-17` menyimpan **plaintext** bila `crypt::encrypt_string` gagal; `buka()` (baris 20-27) mengembalikan ciphertext apa adanya bila dekripsi gagal.

- Kegagalan enkripsi tidak terlihat (tidak ada log/error) → data sensitif bisa diam-diam tersimpan tanpa enkripsi.
- `.env` dan `.env.bak.20261210201753` punya APP_KEY berbeda (hash `5f55…` vs `0080…`). Catatan yang dienkripsi dengan kunci lama kini gagal didekripsi dan **ditampilkan sebagai ciphertext** di UI/CSV — jadi masalah integritas data, bukan kebocoran.

**Perbaikan:** fail-closed (kembalikan error, jangan simpan plaintext), catat kegagalan, dan sediakan migrasi re-enkripsi saat rotasi kunci.

---

## 7. RENDAH — Dependensi

`cargo audit` (repo bersih, tanpa perubahan):

```
serde_json 1.0.154 | RUSTSEC-2026-0649 | Deserializing RawValue from Map skips JSON validation
serde_json 1.0.154 | RUSTSEC-2026-0650 | Parsing Value from untrusted input can overflow stack
serde_json 1.0.154 | RUSTSEC-2026-0659 | Deserialization of bool in a map key can produce non-UTF-8 error message
serde 1.0.229 / serde_core 1.0.229 / serde_derive 1.0.229  -> yanked
```

Tersedia versi lebih baru: `serde_json 1.0.157`, `serde 1.0.230`.
Perbaikan: `cargo update -p serde_json -p serde && cargo audit`.

---

## 8. Informasi (bukan kerentanan langsung)

1. **CORS `Allowed::Any` untuk `api/*`** (`src/config/cors.rs:8-15`) — saat ini aman karena hanya `/api/version` dan `credentials: false`. Berbahaya bila kelak ada endpoint API ber-kredensial.
2. **Channel broadcast** (`src/routes/channels.rs:4`): `channel.private("example-channel", async || true)` — otorisasi selalu `true`. Tidak aktif karena `BROADCAST_CONNECTION=log`, tapi harus diperbaiki sebelum Reverb dinyalakan.
3. **Login Google belum terdaftar sebagai route** (`social.rs` ada, `src/routes/*.rs` tidak memanggilnya) — kode mati. Bila diaktifkan: alur Google `auth.login()` tanpa cek peran, sedangkan login password mensyaratkan peran `admin`; siapa pun dengan Gmail bisa membuat akun baru. Perlu keputusan desain (allowlist email).
4. **RBAC belum dipakai**: tabel `permissions`/`permission_role` tidak dibaca; satu-satunya cek adalah `role.name == "admin"` (`src/http/handlers/audit.rs:13-25`).
5. **`group_event_id` tanpa cek kepemilikan** (`src/http/handlers/pengeluaran.rs:207`, `GroupEvent::find_or_fail`) — transaksi pengguna bisa ditautkan ke ID kegiatan milik pengguna lain. Tidak ada kebocoran/kerusakan data korban karena semua agregasi tetap memfilter `user_id`.
6. **RLS Supabase**: `ENABLE ROW LEVEL SECURITY` tanpa policy pada semua tabel; aplikasi konek sebagai pemilik tabel sehingga RLS tidak melindungi aplikasi — hanya menutup PostgREST anon. Jangan menambah policy tanpa menguji ulang jalur aplikasi.
7. **Versi framework tampil publik**: `/api/version` → `{"laravel":"0.2.0"}` dan footer "Dibuat dengan Laravel Rust 0.2.0 (beta)". Berguna bagi penyerang untuk memetakan versi.
8. **`APP_DEBUG=true` di `.env` lokal** — pastikan instance publik memakai `APP_DEBUG=false` (sudah benar di `deploy/.env.production.example`). Pengujian input aneh (query non-numerik, tanggal tidak valid) tidak membocorkan stack trace.
9. **CI memuat APP_KEY contoh** (`.github/workflows/ci.yml:40`) — aman selama hanya untuk test; APP_KEY produksi sudah berbeda (hash berbeda), jangan pernah menyamakan keduanya.

---

## Catatan pengujian

- Pengujian dinamis memakai build debug di `127.0.0.1:8001` (salinan), menulis beberapa baris `login_logs` dari percobaan login gagal. Tidak ada data keuangan yang diubah.
- Server dev di `:8000` berhenti di tengah pengujian (tidak dapat direproduksi sebagai crash: 9 POST ber-XFF dan pemalsuan header lain tidak mematikan server). Sudah dinyalakan ulang sebagai proses latar.
- Tidak diuji: IDOR lintas pengguna secara langsung (hanya ada satu akun), serangan terautentikasi destruktif, dan pengujian beban.
