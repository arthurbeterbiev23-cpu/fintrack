use app::models::User;
use app::services::onboarding::setup_akun_baru;
use laravel::testing::prelude::*;

#[laravel::test]
async fn setup_akun_baru_membuat_data_awal_satu_pengguna(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    setup_akun_baru(&user).await?;

    app.assert_database_count("wallets", 4).await;
    app.assert_database_count("categories", 10).await;
    app.assert_database_count("budgets", 4).await;
    app.assert_database_count("savings_goals", 1).await;
    app.assert_database_count("user_settings", 1).await;
    app.assert_database_has("savings_goals", json!({
        "user_id": user.id,
        "name": "Dana darurat",
        "target_amount": 400_000,
    })).await;

    Ok(())
}
