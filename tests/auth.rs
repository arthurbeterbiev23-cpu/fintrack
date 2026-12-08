use app::models::{Category, User, Wallet, WalletKind};
use app::services::onboarding::setup_akun_baru;
use laravel::auth::social::{self, Provider};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn dompet_id(user: &User, kind: WalletKind) -> u64 {
    Wallet::query()
        .filter(Wallet::user_id.eq(user.id) & Wallet::kind.eq(kind))
        .value(Wallet::id)
        .await
        .unwrap()
        .unwrap()
}

async fn kategori_id(user: &User, nama: &str) -> u64 {
    Category::query()
        .filter(Category::user_id.eq(user.id) & Category::name.eq(nama))
        .value(Category::id)
        .await
        .unwrap()
        .unwrap()
}

#[laravel::test]
async fn login_google_membuat_akun_dan_data_awal(app: Application) -> laravel::Result<()> {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123")
            .name("Siti")
            .verified_email("siti@gmail.com"),
    );

    app.get("/auth/google/redirect").await.assert_redirect();

    let response = app.get("/auth/google/callback").await;

    response.assert_redirect_to("/dashboard").assert_authenticated();

    app.assert_database_has(
        "users",
        json!({
            "email": "siti@gmail.com",
            "provider": "google",
            "provider_id": "google-123",
        }),
    )
    .await;

    app.assert_database_count("wallets", 4).await;
    app.assert_database_count("categories", 10).await;
    app.assert_database_count("budgets", 4).await;
    app.assert_database_count("savings_goals", 1).await;

    Ok(())
}

#[laravel::test]
async fn login_google_menolak_email_selain_gmail(app: Application) -> laravel::Result<()> {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-456").verified_email("siti@example.com"),
    );

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login");

    app.assert_database_count("users", 0).await;

    Ok(())
}

#[laravel::test]
async fn login_google_menolak_email_belum_terverifikasi(app: Application) -> laravel::Result<()> {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-789").unverified_email("siti@gmail.com"),
    );

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login");

    app.assert_database_count("users", 0).await;

    Ok(())
}

#[laravel::test]
async fn login_google_yang_dibatalkan_kembali_ke_login(app: Application) -> laravel::Result<()> {
    let _social = social::fake().denied(Provider::GOOGLE);

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn login_kata_sandi_dan_register_dinonaktifkan(app: Application) -> laravel::Result<()> {
    // Login hanya lewat Google: POST /login tidak punya handler (405), /register tidak ada (404).
    app.post("/login").await.assert_status(405);
    app.get("/register").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn logout_menghapus_sesi(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn halaman_finansial_butuh_login(app: Application) -> laravel::Result<()> {
    app.get("/dashboard").await.assert_redirect_to("/login");
    app.get("/pengeluaran").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn pengguna_tidak_bisa_membuka_data_pengguna_lain(app: Application) -> laravel::Result<()> {
    use app::models::{Transaction, TransactionKind};
    use laravel::time::civil::Date;
    let a = User::factory().create().await?;
    let b = User::factory().create().await?;
    setup_akun_baru(&a).await?;
    setup_akun_baru(&b).await?;

    let saku = dompet_id(&a, WalletKind::UangSaku).await;
    let kategori = kategori_id(&a, "Jajan").await;

    let transaksi = create!(Transaction {
        user_id: a.id,
        kind: TransactionKind::Expense,
        name: "Jajan rahasia A",
        amount: 10_000,
        transaction_date: laravel::time::civil::date(2026, 12, 8),
        category_id: Some(kategori),
        source_wallet_id: Some(saku),
        destination_wallet_id: None,
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    // Pengguna B tidak boleh membuka halaman ubah milik A.
    app.get(&format!("/pengeluaran/{}/edit", transaksi.id))
        .acting_as(&b)
        .await
        .assert_not_found();

    // Pengguna B juga tidak bisa mengubahnya lewat request PUT.
    app.put(&format!("/pengeluaran/{}", transaksi.id))
        .acting_as(&b)
        .form([
            ("name", "Diubah B"),
            ("category_id", &kategori.to_string()),
            ("amount", "10000"),
            ("transaction_date", "2026-12-08"),
            ("source_wallet_id", &saku.to_string()),
        ])
        .await
        .assert_not_found();

    Ok(())
}
