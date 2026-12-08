use laravel::auth::Auth;
use laravel::config::Section;
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use laravel::view::View;

use crate::config::services::Fitur;
use crate::http::handlers::dashboard;
use crate::models::User;
use crate::services::onboarding;

#[laravel::input]
#[validate(anyone, form = "login")]
pub struct Masuk {
    #[transform(lowercase)]
    #[validate(
        required.message("Email wajib diisi."),
        email.message("Format email belum benar.")
    )]
    email: String,
    #[validate(required.message("Kata sandi wajib diisi."))]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::input]
#[validate(anyone, form = "register")]
pub struct Daftar {
    #[validate(
        required.message("Nama wajib diisi."),
        max_length(255).message("Nama paling panjang 255 karakter.")
    )]
    name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("Email wajib diisi."),
        email.message("Format email belum benar."),
        unique(User::email).message("Email ini sudah terdaftar.")
    )]
    email: String,
    #[validate(
        required.message("Kata sandi wajib diisi."),
        password.message("Kata sandi minimal 8 karakter."),
        confirmed.message("Ulangi kata sandi dengan sama.")
    )]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn show_login(fitur: Section<Fitur>) -> View {
    view(
        "auth.login",
        data! { registration_enabled => fitur.registration_enabled },
    )
}

pub async fn show_register(fitur: Section<Fitur>) -> laravel::Result<View> {
    if !fitur.registration_enabled {
        return Err(laravel::abort(404));
    }

    Ok(view("auth.register", ()))
}

pub async fn login(auth: Auth<User>, masuk: ValidRequest<Masuk>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let kunci = format!(
        "login:{}|{}",
        masuk.email.to_lowercase(),
        masuk.request().ip()
    );

    rate_limit::check(&kunci, limit).await??;

    if let Err(error) = auth
        .attempt(&masuk.email, &masuk.password)
        .remember(masuk.remember)
        .await
    {
        rate_limit::hit(&kunci, limit).await?;
        return Err(error);
    }

    rate_limit::clear(&kunci).await?;

    Ok(Redirect::intended(dashboard::index, ()))
}

pub async fn register(
    auth: Auth<User>,
    fitur: Section<Fitur>,
    Valid(form): Valid<Daftar>,
) -> laravel::Result<Redirect> {
    if !fitur.registration_enabled {
        return Err(laravel::abort(404));
    }

    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    // Satu transaction: 4 dompet, kategori, anggaran bulan ini, target Dana darurat.
    onboarding::setup_akun_baru(&user).await?;

    auth.login(&user).await?;

    Ok(redirect!(dashboard::index))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/login").with("status", "Kamu sudah keluar."))
}
