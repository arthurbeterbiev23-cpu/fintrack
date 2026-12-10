use laravel::config::app::Environment;
use laravel::db::AnyTransaction;
use laravel::model::{create, update};

use crate::models::{Role, User};
use crate::services::onboarding;

/// Percobaan ulang pembuatan akun login utama.
///
/// Migration aslinya (`2026_12_08_140000_create_albani_account`) sudah
/// tercatat "ran" di Supabase padahal akun dilewati karena `ALBANI_PASSWORD`
/// masih kosong saat itu. File ini menjalankan logika yang sama supaya akun
/// Albani benar-benar terbuat. Aman dijalankan berkali-kali: jika akun sudah
/// ada, hanya sandi dan perannya yang disegarkan.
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
