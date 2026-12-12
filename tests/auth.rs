use app::models::{Category, Role, User, Wallet, WalletKind};
use app::services::onboarding::setup_akun_baru;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn jadikan_admin(user: &mut User) -> laravel::Result<()> {
    let role = Role::first_where(Role::name.eq("admin")).await?.unwrap();
    update!(user { role_id: role.id }).await?;
    Ok(())
}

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
async fn login_nama_dan_kata_sandi_berhasil(app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() {
        name: "Albani",
        email: "albani@test.local",
        password: "Albani010825#",
    })
    .await?;
    jadikan_admin(&mut user).await?;

    app.post("/login")
        .form([("name", "Albani"), ("password", "Albani010825#")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();

    app.assert_database_has(
        "login_logs",
        json!({ "status": "sukses", "provider": "password" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn login_kata_sandi_salah_ditolak(app: Application) -> laravel::Result<()> {
    let _user = create!(User::factory() {
        name: "Albani",
        email: "albani@test.local",
        password: "Albani010825#",
    })
    .await?;

    app.post("/login")
        .form([("name", "Albani"), ("password", "salah-total")])
        .await
        .assert_redirect()
        .assert_guest();

    app.assert_database_has("login_logs", json!({ "status": "gagal" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn login_gagal_menampilkan_pesan_di_halaman_login(app: Application) -> laravel::Result<()> {
    let _user = create!(User::factory() {
        name: "Albani",
        email: "albani@test.local",
        password: "Albani010825#",
    })
    .await?;

    app.post("/login")
        .form([("name", "Albani"), ("password", "salah-total")])
        .from("/login")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see("Nama atau kata sandi salah.");

    Ok(())
}

#[laravel::test]
async fn login_nama_tidak_dikenal_ditolak(app: Application) -> laravel::Result<()> {
    app.post("/login")
        .form([("name", "Tidak Ada"), ("password", "apa-saja")])
        .await
        .assert_redirect()
        .assert_guest();

    app.assert_database_count("users", 0).await;

    Ok(())
}

#[laravel::test]
async fn halaman_login_tampil_dan_google_register_mati(app: Application) -> laravel::Result<()> {
    app.get("/login")
        .await
        .assert_ok()
        .assert_see("Masuk ke FinTrack");

    // Login Google dan register sudah diganti login nama + kata sandi.
    app.get("/auth/google/redirect").await.assert_not_found();
    app.get("/register").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn akun_biasa_tidak_bisa_login(app: Application) -> laravel::Result<()> {
    let _user = create!(User::factory() {
        name: "Budi",
        email: "budi@test.local",
        password: "Rahasia123#",
    })
    .await?;

    // Peran user (bukan admin) ditolak walau kata sandinya benar.
    app.post("/login")
        .form([("name", "Budi"), ("password", "Rahasia123#")])
        .await
        .assert_redirect()
        .assert_guest();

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

#[laravel::test]
async fn rate_limit_login_tidak_bisa_dilewati_lewat_x_forwarded_for(
    app: Application,
) -> laravel::Result<()> {
    let mut user = create!(User::factory() {
        name: "Albani",
        email: "albani@test.local",
        password: "Albani010825#",
    })
    .await?;
    jadikan_admin(&mut user).await?;

    // X-Forwarded-For berputar: kalau header itu dipercaya, setiap nilai menjadi kunci
    // rate limit baru dan tidak akan pernah muncul 429.
    let mut diproses = 0;
    let mut diblokir = 0;

    for i in 0..14u32 {
        let respons = app
            .post("/login")
            .header("X-Forwarded-For", format!("203.0.113.{i}"))
            .form([
                ("name", "Albani".to_owned()),
                ("password", format!("salah-{i}")),
            ])
            .await;

        match respons.status().as_u16() {
            302 => diproses += 1,
            429 => diblokir += 1,
            kode => panic!("status tak terduga: {kode}"),
        }
    }

    assert!(
        diblokir > 0,
        "harus ada percobaan yang diblokir 429 setelah kuota habis"
    );
    assert!(
        diproses <= 10,
        "paling banyak 10 percobaan per menit per IP, dapat {diproses}"
    );

    Ok(())
}
