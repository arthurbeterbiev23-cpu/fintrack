use laravel::config::app::Environment;
use laravel::db::AnyTransaction;
use laravel::model::{create, update};

use crate::models::{Role, User};
use crate::services::onboarding;

/// Membuat akun login utama dari variabel `.env` (ALBANI_NAME / ALBANI_PASSWORD).
/// Password disimpan sebagai hash bcrypt di tabel users, bukan plaintext.
/// Dilewati saat test supaya test membuat akunnya sendiri.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let _ = tx;

    if matches!(laravel::config().app.env, Environment::Testing) {
        return Ok(());
    }

    let nama = std::env::var("ALBANI_NAME").unwrap_or_else(|_| "Albani".to_owned());
    let password = std::env::var("ALBANI_PASSWORD").unwrap_or_default();

    if password.trim().is_empty() {
        return Ok(());
    }

    let role_id = Role::query()
        .filter(Role::name.eq("admin"))
        .value(Role::id)
        .await?;

    let ada = User::first_where(User::name.eq(&nama)).await?;

    match ada {
        Some(mut user) => {
            update!(user {
                password: password.as_str(),
                role_id: role_id,
                email_verified_at: laravel::now(),
            })
            .await?;
        }
        None => {
            let user = create!(User {
                name: nama.as_str(),
                email: "albani@fintrack.local",
                email_verified_at: laravel::now(),
                password: password.as_str(),
                provider: None,
                provider_id: None,
                last_login_at: None,
                role_id: role_id,
            })
            .await?;

            onboarding::setup_akun_baru(&user).await?;
        }
    }

    Ok(())
}
