use app::models::{
    AuditLog, LoginLog, Permission, Role, Transaction, TransactionKind, User, Wallet, WalletKind,
};
use app::services::keamanan;
use app::services::onboarding::setup_akun_baru;
use app::services::waktu;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::civil::Date;

async fn pengguna_dengan_peran(peran: &str) -> laravel::Result<User> {
    let role = Role::first_where(Role::name.eq(peran)).await?.unwrap();
    let mut user = User::factory().create().await?;
    update!(user { role_id: role.id }).await?;
    Ok(user)
}

fn tanggal() -> Date {
    laravel::time::civil::date(waktu::tahun_ini() as i16, waktu::bulan_ini() as i8, 1)
}

#[laravel::test]
async fn halaman_audit_menampilkan_trigger_dan_log_login(app: Application) -> laravel::Result<()> {
    let admin = pengguna_dengan_peran("admin").await?;
    setup_akun_baru(&admin).await?;

    let saku = Wallet::query()
        .filter(Wallet::user_id.eq(admin.id) & Wallet::kind.eq(WalletKind::UangSaku))
        .first()
        .await?
        .unwrap();

    let _ = create!(Transaction {
        user_id: admin.id,
        kind: TransactionKind::Income,
        name: "Uang saku admin",
        amount: 400_000,
        transaction_date: tanggal(),
        category_id: None,
        source_wallet_id: None,
        destination_wallet_id: Some(saku.id),
        group_event_id: None,
        note: keamanan::enkripsi_catatan(Some("catatan admin".to_owned()))?,
        deleted_at: None,
    })
    .await?;

    app.get("/admin/audit")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("transactions")
        .assert_see("Audit log database");

    Ok(())
}

#[laravel::test]
async fn command_akun_password_mengganti_hash(app: Application) -> laravel::Result<()> {
    let _user = create!(User::factory() {
        name: "Ganti",
        email: "ganti@test.local",
        password: "Lama12345#",
    })
    .await?;

    app.command("akun:password Ganti --password Baru12345#")
        .await
        .assert_successful()
        .assert_error_output_contains("diperbarui");

    let user = User::first_where(User::name.eq("Ganti")).await?.unwrap();
    let hash = user.password.as_ref().expect("hash tersimpan");
    assert!(laravel::hash::check("Baru12345#", hash).await);

    Ok(())
}

#[laravel::test]
async fn rbac_hanya_admin_boleh_melihat_audit(app: Application) -> laravel::Result<()> {
    let admin = pengguna_dengan_peran("admin").await?;
    let biasa = pengguna_dengan_peran("user").await?;

    app.get("/admin/audit").acting_as(&admin).await.assert_ok();
    app.get("/admin/audit").acting_as(&biasa).await.assert_forbidden();
    app.get("/admin/audit").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn rbac_membaca_tabel_izin_bukan_nama_peran(app: Application) -> laravel::Result<()> {
    let admin = pengguna_dengan_peran("admin").await?;
    let role_id = admin.role_id.unwrap();

    let izin_id: u64 = Permission::query()
        .filter(Permission::name.eq("audit.view"))
        .value(Permission::id)
        .await?
        .unwrap();

    // Cabut izin dari peran admin. Nama perannya tetap "admin", tetapi halaman
    // audit harus menolak karena keputusan akses memakai tabel permission_role.
    laravel::db::table("permission_role")
        .filter(laravel::db::col("role_id").eq(role_id))
        .filter(laravel::db::col("permission_id").eq(izin_id))
        .delete()
        .await?;

    app.get("/admin/audit").acting_as(&admin).await.assert_forbidden();

    // Kembalikan izin supaya keadaan database tetap sama bila salinan dipakai ulang.
    laravel::db::table("permission_role")
        .insert(laravel::db::values! {
            role_id: role_id,
            permission_id: izin_id,
        })
        .await?;

    Ok(())
}

#[laravel::test]
async fn halaman_pengaturan_menyebut_postgresql_bukan_phpmyadmin(
    app: Application,
) -> laravel::Result<()> {
    let admin = pengguna_dengan_peran("admin").await?;
    setup_akun_baru(&admin).await?;

    app.get("/pengaturan")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("PostgreSQL")
        .assert_see("Login memakai nama dan kata sandi");

    Ok(())
}

#[laravel::test]
async fn trigger_mencatat_insert_dan_update_ke_audit_log(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    setup_akun_baru(&user).await?;

    let saku = Wallet::query()
        .filter(Wallet::user_id.eq(user.id) & Wallet::kind.eq(WalletKind::UangSaku))
        .first()
        .await?
        .unwrap();

    let transaksi = create!(Transaction {
        user_id: user.id,
        kind: TransactionKind::Income,
        name: "Uang saku",
        amount: 400_000,
        transaction_date: tanggal(),
        category_id: None,
        source_wallet_id: None,
        destination_wallet_id: Some(saku.id),
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    let insert = AuditLog::query()
        .filter(
            AuditLog::table_name.eq("transactions")
                & AuditLog::action.eq("INSERT")
                & AuditLog::row_id.eq(transaksi.id as i64),
        )
        .count()
        .await?;
    assert_eq!(insert, 1);

    let mut transaksi = transaksi;
    update!(transaksi { amount: 350_000 }).await?;

    let update_log = AuditLog::query()
        .filter(
            AuditLog::table_name.eq("transactions")
                & AuditLog::action.eq("UPDATE")
                & AuditLog::row_id.eq(transaksi.id as i64),
        )
        .first()
        .await?;

    let update_log = update_log.expect("trigger UPDATE harus menulis audit");
    let lama = update_log.old_data.expect("old_data terisi");
    assert_eq!(lama["amount"], 400_000);

    Ok(())
}

#[laravel::test]
async fn catatan_transaksi_tersimpan_terenkripsi(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    setup_akun_baru(&user).await?;

    let saku = Wallet::query()
        .filter(Wallet::user_id.eq(user.id) & Wallet::kind.eq(WalletKind::UangSaku))
        .first()
        .await?
        .unwrap();

    let transaksi = create!(Transaction {
        user_id: user.id,
        kind: TransactionKind::Income,
        name: "Uang saku",
        amount: 400_000,
        transaction_date: tanggal(),
        category_id: None,
        source_wallet_id: None,
        destination_wallet_id: Some(saku.id),
        group_event_id: None,
        note: keamanan::enkripsi_catatan(Some("catatan rahasia".to_owned()))?,
        deleted_at: None,
    })
    .await?;

    // Model memuat ciphertext apa adanya (kolom String).
    let tersimpan = transaksi.note.clone().expect("catatan tersimpan");
    assert_ne!(tersimpan, "catatan rahasia");
    assert!(tersimpan.len() > 20);
    assert_eq!(
        keamanan::buka(Some(tersimpan)).as_deref(),
        Some("catatan rahasia")
    );

    // View mendekripsi lewat filter `buka`, dan form ubah tetap menampilkan teks asli.
    app.get("/pemasukan")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("catatan rahasia");

    app.get(&format!("/pemasukan/{}/edit", transaksi.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("catatan rahasia");

    Ok(())
}

#[laravel::test]
async fn log_login_menyimpan_nama_ip_dan_user_agent_terenkripsi(
    app: Application,
) -> laravel::Result<()> {
    let mut user = create!(User::factory() {
        name: "Siti",
        email: "siti@test.local",
        password: "Rahasia123#",
    })
    .await?;

    let role = Role::first_where(Role::name.eq("admin")).await?.unwrap();
    update!(user { role_id: role.id }).await?;

    app.post("/login")
        .form([("name", "Siti"), ("password", "Rahasia123#")])
        .await
        .assert_redirect_to("/dashboard");

    let log = LoginLog::query()
        .filter(LoginLog::status.eq("sukses"))
        .first()
        .await?
        .expect("log login dibuat");

    let nama = log.email.clone().expect("nama tercatat");
    assert_ne!(nama, "Siti");
    assert_eq!(keamanan::buka(Some(nama)).as_deref(), Some("Siti"));

    let ip = log.ip.clone().expect("ip tercatat");
    assert!(keamanan::buka(Some(ip)).is_some());

    Ok(())
}
