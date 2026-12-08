use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::User;

/// Ganti kata sandi akun berdasarkan nama.
#[command("akun:password")]
pub async fn ganti_password(
    /// Nama akun, contoh: Albani
    nama: String,
    /// Kata sandi baru (minimal 8 karakter)
    #[arg(long)]
    password: String,
    console: &mut Console,
) -> laravel::Result<()> {
    if password.chars().count() < 8 {
        console.error("Kata sandi minimal 8 karakter.");
        return Ok(());
    }

    let user = User::first_where(User::name.eq(&nama)).await?;

    match user {
        Some(mut user) => {
            update!(user { password: password.as_str() }).await?;
            console.success(format!("Kata sandi akun `{nama}` diperbarui."));
        }
        None => {
            console.error(format!("Akun `{nama}` tidak ditemukan."));
        }
    }

    Ok(())
}
