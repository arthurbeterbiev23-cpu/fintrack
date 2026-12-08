use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::config::Section;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};

use crate::config::services::Admin;
use crate::http::handlers::dashboard;
use crate::models::{LoginLog, Role, User};
use crate::services::{keamanan, onboarding};

/// Satu-satunya provider yang diizinkan.
const PROVIDER: Provider = Provider::GOOGLE;

/// Batas percobaan memulai login Google per menit per IP.
async fn batasi(request: &Request) -> laravel::Result<()> {
    let limit = Limit::per_minute(20);
    let kunci = format!("google-login:{}", request.ip());
    rate_limit::check(&kunci, limit).await??;
    rate_limit::hit(&kunci, limit).await?;
    Ok(())
}

/// Kirim pengguna ke halaman pemilihan akun Google.
pub async fn redirect(request: Request) -> laravel::Result<Redirect> {
    batasi(&request).await?;

    // prompt=select_account selalu menampilkan pemilih akun Google.
    social::provider(PROVIDER)
        .with([("prompt", "select_account")])
        .redirect()
}

/// Terima callback Google, verifikasi email, lalu buat/tautkan akun di database.
pub async fn callback(
    auth: Auth<User>,
    admin: Section<Admin>,
    request: Request,
) -> laravel::Result<Redirect> {
    let profile = match social::user(PROVIDER).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => {
            catat_login(&request, None, None, "denied").await?;
            return Ok(Redirect::to("/login").with("status", "Login Google dibatalkan."));
        }
        Err(error) => return Err(error.into()),
    };

    // Ketat: hanya email yang benar-benar diverifikasi Google.
    let Some(email) = profile.verified_email() else {
        catat_login(&request, None, profile.email.as_ref().map(|e| e.address.clone()), "unverified").await?;
        return Ok(Redirect::to("/login")
            .with("status", "Email Google belum terverifikasi. Login ditolak."));
    };

    let email = email.trim().to_lowercase();

    // Ketat: hanya akun Gmail, bukan alamat email lain yang dipakai di Google.
    if !email.ends_with("@gmail.com") {
        catat_login(&request, None, Some(email.clone()), "not_gmail").await?;
        return Ok(Redirect::to("/login")
            .with("status", "Hanya akun Gmail (@gmail.com) yang boleh login."));
    }

    let is_admin = admin
        .emails
        .iter()
        .any(|daftar| daftar.trim().eq_ignore_ascii_case(&email));

    let Some(user) = temukan_atau_buat(&profile, &email, is_admin).await? else {
        catat_login(&request, None, Some(email.clone()), "gagal").await?;
        return Ok(Redirect::to("/login").with("status", "Akun Google tidak bisa dipakai."));
    };

    catat_login(&request, Some(user.id), Some(email.clone()), "sukses").await?;

    auth.login(&user).remember(true).await?;

    Ok(Redirect::intended(dashboard::index, ()))
}

async fn catat_login(
    request: &Request,
    user_id: Option<u64>,
    email: Option<String>,
    status: &str,
) -> laravel::Result<()> {
    create!(LoginLog {
        user_id,
        email: keamanan::enkripsi_pii(email),
        provider: Some("google".to_owned()),
        status: status.to_owned(),
        ip: keamanan::enkripsi_pii(Some(request.ip().to_string())),
        user_agent: keamanan::enkripsi_pii(request.header("user-agent").map(str::to_owned)),
    })
    .await?;

    Ok(())
}

async fn temukan_atau_buat(
    profile: &social::User,
    email: &str,
    is_admin: bool,
) -> laravel::Result<Option<User>> {
    let peran = if is_admin { "admin" } else { "user" };
    let role_id = Role::query().filter(Role::name.eq(peran)).value(Role::id).await?;
    // Cari berdasarkan identitas Google yang stabil, bukan email.
    let tertaut = User::first_where(
        User::provider.eq(Provider::GOOGLE) & User::provider_id.eq(profile.id.as_str()),
    )
    .await?;

    if let Some(mut user) = tertaut {
        update!(user {
            last_login_at: laravel::now(),
            email_verified_at: laravel::now(),
            password: None,
            role_id: role_id,
        })
        .await?;

        return Ok(Some(user));
    }

    // Tautkan akun lama dengan email Gmail yang sama (misalnya akun hasil migrasi).
    if let Some(mut user) = User::first_where(User::email.eq(email)).await? {
        update!(user {
            provider: Provider::GOOGLE,
            provider_id: profile.id.clone(),
            email_verified_at: laravel::now(),
            last_login_at: laravel::now(),
            password: None,
            role_id: role_id,
        })
        .await?;

        return Ok(Some(user));
    }

    let user = create!(User {
        name: profile.name.as_deref().unwrap_or(email),
        email,
        email_verified_at: laravel::now(),
        password: None,
        provider: Provider::GOOGLE,
        provider_id: profile.id.clone(),
        last_login_at: laravel::now(),
        role_id: role_id,
    })
    .await?;

    // Akun baru mendapat 4 dompet, kategori, anggaran, dan target Dana darurat.
    onboarding::setup_akun_baru(&user).await?;

    Ok(Some(user))
}
