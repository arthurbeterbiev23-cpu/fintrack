use laravel::auth::Auth;
use laravel::config::Section;
use laravel::prelude::*;
use laravel::view::View;

use crate::config::services::Google;
use crate::models::User;

#[laravel::auth::page(login)]
pub async fn show_login(google: Section<Google>) -> View {
    let terisi = |nilai: &Option<String>| nilai.as_deref().map(|v| !v.trim().is_empty()).unwrap_or(false);
    let siap = terisi(&google.client_id) && terisi(&google.client_secret);

    view(
        "auth.login",
        data! {
            google_siap => siap,
        },
    )
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/login").with("status", "Kamu sudah keluar."))
}
