use laravel::auth::Auth;
use laravel::hash::{self, Password};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, ValidRequest};
use laravel::view::View;

use crate::http::handlers::dashboard;
use crate::models::{LoginLog, Role, User};
use crate::services::keamanan;

#[laravel::input]
#[validate(anyone, form = "login")]
pub struct Masuk {
    #[validate(required.message("Nama wajib diisi."))]
    name: String,
    #[validate(required.message("Kata sandi wajib diisi."))]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> View {
    view("auth.login", ())
}

pub async fn login(
    auth: Auth<User>,
    masuk: ValidRequest<Masuk>,
) -> laravel::Result<Redirect> {
    // Dua kunci rate limit:
    // 1. Per IP — alamat diambil dari koneksi (bukan X-Forwarded-For kecuali proxy tepercaya),
    //    jadi penyerang tidak bisa mengganti kunci dengan header palsu.
    // 2. Per nama akun — menebak satu akun tetap dibatasi walau IP berganti-ganti.
    let ip = masuk.request().ip().to_string();
    let nama_kunci = masuk.name.trim().to_lowercase();
    let kunci_ip = format!("login-ip:{ip}");
    let kunci_akun = format!("login-akun:{nama_kunci}");

    // `attempt` menghitung dan memeriksa dalam satu operasi atomik, sehingga request paralel
    // tidak bisa semuanya lolos pemeriksaan sebelum ada yang menambah hitungan.
    rate_limit::attempt(&kunci_ip, Limit::per_minute(10)).await??;
    rate_limit::attempt(&kunci_akun, Limit::per_hour(20)).await??;

    let user = User::first_where(User::name.eq(&masuk.name)).await?;

    let Some(user) = user else {
        // Habiskan waktu setara verifikasi bcrypt supaya waktu respons tidak membocorkan
        // apakah nama akun ini ada (mencegah enumerasi akun).
        let _ = hash::make(masuk.password.as_str()).await;
        catat(masuk.request(), None, &masuk.name, "gagal").await?;
        return Err(salah());
    };

    // Hanya akun berperan admin yang boleh masuk (akun aplikasi ini satu pengguna).
    let role_admin = Role::query()
        .filter(Role::name.eq("admin"))
        .value(Role::id)
        .await?;

    if role_admin != user.role_id {
        let _ = hash::make(masuk.password.as_str()).await;
        catat(masuk.request(), Some(user.id), &masuk.name, "gagal").await?;
        return Err(salah());
    }

    match auth
        .attempt(&user.email, &masuk.password)
        .remember(masuk.remember)
        .await
    {
        Ok(_) => {
            catat(masuk.request(), Some(user.id), &masuk.name, "sukses").await?;
            // Login berhasil: kosongkan kuota supaya pengguna sah tidak terkunci.
            rate_limit::clear(&kunci_ip).await?;
            rate_limit::clear(&kunci_akun).await?;
            Ok(Redirect::intended(dashboard::index, ()))
        }
        Err(_) => {
            catat(masuk.request(), Some(user.id), &masuk.name, "gagal").await?;
            Err(salah())
        }
    }
}

/// Pesan gagal login — sama untuk nama tidak ada, akun non-admin, dan kata sandi salah,
/// supaya tidak membocorkan akun mana yang valid.
fn salah() -> laravel::Error {
    let mut errors = InvalidInput::new();
    errors.add("name", "Nama atau kata sandi salah.");
    errors.into()
}

async fn catat(
    request: &Request,
    user_id: Option<u64>,
    nama: &str,
    status: &str,
) -> laravel::Result<()> {
    create!(LoginLog {
        user_id,
        email: keamanan::enkripsi_pii(Some(nama.to_owned())),
        provider: Some("password".to_owned()),
        status: status.to_owned(),
        ip: keamanan::enkripsi_pii(Some(request.ip().to_string())),
        user_agent: keamanan::enkripsi_pii(request.header("user-agent").map(str::to_owned)),
    })
    .await?;

    Ok(())
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/login").with("status", "Kamu sudah keluar."))
}
