use laravel::auth::Auth;
use laravel::hash::Password;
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
    let limit = Limit::per_minute(5);
    let kunci = format!("login:{}", masuk.request().ip());

    rate_limit::check(&kunci, limit).await??;

    let user = User::first_where(User::name.eq(&masuk.name)).await?;

    let Some(user) = user else {
        catat(masuk.request(), None, &masuk.name, "gagal").await?;
        rate_limit::hit(&kunci, limit).await?;
        let mut errors = InvalidInput::new();
        errors.add("name", "Nama atau kata sandi salah.");
        return Err(errors.into());
    };

    // Hanya akun berperan admin yang boleh masuk (akun aplikasi ini satu pengguna).
    let role_admin = Role::query()
        .filter(Role::name.eq("admin"))
        .value(Role::id)
        .await?;

    if role_admin != user.role_id {
        catat(masuk.request(), Some(user.id), &masuk.name, "gagal").await?;
        rate_limit::hit(&kunci, limit).await?;
        let mut errors = InvalidInput::new();
        errors.add("name", "Nama atau kata sandi salah.");
        return Err(errors.into());
    }

    match auth
        .attempt(&user.email, &masuk.password)
        .remember(masuk.remember)
        .await
    {
        Ok(_) => {
            catat(masuk.request(), Some(user.id), &masuk.name, "sukses").await?;
            rate_limit::clear(&kunci).await?;
            Ok(Redirect::intended(dashboard::index, ()))
        }
        Err(_) => {
            catat(masuk.request(), Some(user.id), &masuk.name, "gagal").await?;
            rate_limit::hit(&kunci, limit).await?;
            let mut errors = InvalidInput::new();
            errors.add("name", "Nama atau kata sandi salah.");
            Err(errors.into())
        }
    }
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
