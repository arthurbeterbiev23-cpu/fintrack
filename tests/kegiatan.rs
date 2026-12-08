use app::models::{
    Category, GroupEvent, Transaction, TransactionKind, User, Wallet, WalletKind,
};
use app::services::kegiatan;
use app::services::onboarding::setup_akun_baru;
use app::services::waktu;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::Date;

fn hari_ini() -> Date {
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
async fn pengeluaran_kegiatan_melebihi_dana_dipecah_ke_uang_saku(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    setup_akun_baru(&user).await?;

    let saku = dompet(&user, WalletKind::UangSaku).await;
    let kumpul = kategori(&user, "Kumpul kelompok").await;

    // Bekal Uang Saku supaya bagian 10.000 bisa dibayar.
    create!(Transaction {
        user_id: user.id,
        kind: TransactionKind::Income,
        name: "Uang saku",
        amount: 100_000,
        transaction_date: hari_ini(),
        category_id: None,
        source_wallet_id: None,
        destination_wallet_id: Some(saku.id),
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    app.post("/kegiatan-kelompok")
        .acting_as(&user)
        .form([
            ("name", "Kumpul Desember"),
            ("event_date", "2026-12-08"),
            ("budget_amount", "50000"),
            ("uang_diterima", "50000"),
        ])
        .await
        .assert_redirect_to("/kegiatan-kelompok");

    let event = GroupEvent::query()
        .filter(GroupEvent::user_id.eq(user.id))
        .first()
        .await?
        .expect("kegiatan dibuat");

    app.post("/pengeluaran")
        .acting_as(&user)
        .form([
            ("name", "Makan kumpul"),
            ("category_id", &kumpul.id.to_string()),
            ("amount", "60000"),
            ("transaction_date", "2026-12-08"),
            ("source_wallet_id", &dompet(&user, WalletKind::DanaKelompok).await.id.to_string()),
            ("group_event_id", &event.id.to_string()),
        ])
        .await
        .assert_redirect_to("/pengeluaran");

    let transaksi = Transaction::query()
        .filter(
            Transaction::user_id.eq(user.id)
                & Transaction::active()
                & Transaction::group_event_id.eq(event.id),
        )
        .get()
        .await?;

    let dana = dompet(&user, WalletKind::DanaKelompok).await;
    let pengeluaran_dana: i64 = transaksi
        .iter()
        .filter(|t| t.kind == TransactionKind::Expense && t.source_wallet_id == Some(dana.id))
        .map(|t| t.amount)
        .sum();
    let pengeluaran_saku: i64 = transaksi
        .iter()
        .filter(|t| t.kind == TransactionKind::Expense && t.source_wallet_id == Some(saku.id))
        .map(|t| t.amount)
        .sum();

    assert_eq!(pengeluaran_dana, 50_000);
    assert_eq!(pengeluaran_saku, 10_000);
    assert_eq!(kegiatan::sisa(user.id, event.id).await?, 0);

    // Saldo akhir: Saku 100.000 - 10.000, Dana 50.000 - 50.000.
    assert_eq!(
        app::services::buku::saldo_kind(user.id, WalletKind::UangSaku).await?,
        90_000
    );
    assert_eq!(
        app::services::buku::saldo_kind(user.id, WalletKind::DanaKelompok).await?,
        0
    );

    Ok(())
}
