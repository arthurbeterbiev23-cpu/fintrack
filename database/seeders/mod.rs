use laravel::db::seeder;

/// Seeder bawaan starter sengaja tidak membuat akun "Test User" lagi.
/// Data awal akun dibuat lewat service onboarding saat pengguna mendaftar.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    Ok(())
}
