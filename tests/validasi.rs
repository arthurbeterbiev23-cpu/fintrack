use app::models::{
    Category, Transaction, TransactionKind, User, Wallet, WalletKind,
};
use app::services::onboarding::setup_akun_baru;
use app::services::waktu;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::Date;

fn tanggal() -> Date {
    laravel::time::civil::date(waktu::tahun_ini() as i16, waktu::bulan_ini() as i8, 1)
}

async fn dompet(user: &User, kind: WalletKind) -> Wallet {
    Wallet::query()
        .filter(Wallet::user_id.eq(user.id) & Wallet::kind.eq(kind))
        .first()
        .await
        .unwrap()
        .unwrap()
}

async fn kategori(user: &User, nama: &str) -> Category {
    Category::query()
        .filter(Category::user_id.eq(user.id) & Category::name.eq(nama))
        .first()
        .await
        .unwrap()
        .unwrap()
}

#[laravel::test]
async fn edit_pengeluaran_yang_membuat_saldo_negatif_ditolak(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    setup_akun_baru(&user).await?;

    let saku = dompet(&user, WalletKind::UangSaku).await;
    let jajan = kategori(&user, "Jajan").await;

    create!(Transaction {
        user_id: user.id,
        kind: TransactionKind::Income,
        name: "Uang saku",
        amount: 100_000,
        transaction_date: tanggal(),
        category_id: None,
        source_wallet_id: None,
        destination_wallet_id: Some(saku.id),
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    let pengeluaran = create!(Transaction {
        user_id: user.id,
        kind: TransactionKind::Expense,
        name: "Jajan",
        amount: 100_000,
        transaction_date: tanggal(),
        category_id: Some(jajan.id),
        source_wallet_id: Some(saku.id),
        destination_wallet_id: None,
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    // Menaikkan nominal sampai melebihi saldo harus ditolak dan tidak tersimpan.
    app.put(&format!("/pengeluaran/{}", pengeluaran.id))
        .acting_as(&user)
        .form([
            ("name", "Jajan"),
            ("category_id", &jajan.id.to_string()),
            ("amount", "150000"),
            ("transaction_date", "2026-12-01"),
            ("source_wallet_id", &saku.id.to_string()),
        ])
        .await
        .assert_redirect();

    let tersimpan = Transaction::find_or_fail(pengeluaran.id).await?;
    assert_eq!(tersimpan.amount, 100_000);

    Ok(())
}

#[laravel::test]
async fn hapus_pemasukan_yang_membuat_saldo_negatif_ditolak(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    setup_akun_baru(&user).await?;

    let saku = dompet(&user, WalletKind::UangSaku).await;
    let jajan = kategori(&user, "Jajan").await;

    let pemasukan = create!(Transaction {
        user_id: user.id,
        kind: TransactionKind::Income,
        name: "Uang saku",
        amount: 100_000,
        transaction_date: tanggal(),
        category_id: None,
        source_wallet_id: None,
        destination_wallet_id: Some(saku.id),
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    create!(Transaction {
        user_id: user.id,
        kind: TransactionKind::Expense,
        name: "Jajan",
        amount: 100_000,
        transaction_date: tanggal(),
        category_id: Some(jajan.id),
        source_wallet_id: Some(saku.id),
        destination_wallet_id: None,
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    app.delete(&format!("/pemasukan/{}", pemasukan.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    // Baris tidak ikut ter-soft-delete karena saldo akan negatif.
    let masih_ada = Transaction::find_or_fail(pemasukan.id).await?;
    assert!(masih_ada.deleted_at.is_none());

    Ok(())
}

#[laravel::test]
async fn field_wajib_pengeluaran_ditolak_validasi(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    setup_akun_baru(&user).await?;

    let saku = dompet(&user, WalletKind::UangSaku).await;
    let jajan = kategori(&user, "Jajan").await;

    let sebelum = Transaction::query()
        .filter(Transaction::user_id.eq(user.id))
        .count()
        .await?;

    // Nama kosong dan nominal kosong: harus redirect, bukan menyimpan.
    app.post("/pengeluaran")
        .acting_as(&user)
        .form([
            ("name", ""),
            ("category_id", &jajan.id.to_string()),
            ("amount", ""),
            ("transaction_date", "2026-12-01"),
            ("source_wallet_id", &saku.id.to_string()),
        ])
        .await
        .assert_redirect();

    let sesudah = Transaction::query()
        .filter(Transaction::user_id.eq(user.id))
        .count()
        .await?;

    assert_eq!(sebelum, sesudah);

    Ok(())
}
