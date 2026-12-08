use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};

use crate::http::handlers::dashboard;
use crate::models::User;
use crate::services::onboarding;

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
pub async fn callback(auth: Auth<User>) -> laravel::Result<Redirect> {
    let profile = match social::user(PROVIDER).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => {
            return Ok(Redirect::to("/login").with("status", "Login Google dibatalkan."));
        }
        Err(error) => return Err(error.into()),
    };

    // Ketat: hanya email yang benar-benar diverifikasi Google.
    let Some(email) = profile.verified_email() else {
        return Ok(Redirect::to("/login")
            .with("status", "Email Google belum terverifikasi. Login ditolak."));
    };

    let email = email.trim().to_lowercase();

    // Ketat: hanya akun Gmail, bukan alamat email lain yang dipakai di Google.
    if !email.ends_with("@gmail.com") {
        return Ok(Redirect::to("/login")
            .with("status", "Hanya akun Gmail (@gmail.com) yang boleh login."));
    }

    let Some(user) = temukan_atau_buat(&profile, &email).await? else {
        return Ok(Redirect::to("/login").with("status", "Akun Google tidak bisa dipakai."));
    };

    auth.login(&user).remember(true).await?;

    Ok(Redirect::intended(dashboard::index, ()))
}

async fn temukan_atau_buat(
    profile: &social::User,
    email: &str,
) -> laravel::Result<Option<User>> {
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
    })
    .await?;

    // Akun baru mendapat 4 dompet, kategori, anggaran, dan target Dana darurat.
    onboarding::setup_akun_baru(&user).await?;

    Ok(Some(user))
}
