use app::models::{
    Category, Investment, InvestmentTransaction, SavingsKind, SavingsTransaction, Transaction,
    TransactionKind, User, Wallet, WalletKind,
};
use app::services::buku;
use app::services::onboarding::setup_akun_baru;
use app::services::waktu;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::Date;

fn tanggal(hari: u32) -> Date {
    laravel::time::civil::date(waktu::tahun_ini() as i16, waktu::bulan_ini() as i8, hari as i8)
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

async fn buat_pengguna(app: &Application) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    setup_akun_baru(&user).await?;
    let _ = app;
    Ok(user)
}

#[laravel::test]
async fn saldo_dompet_benar_dan_transfer_bukan_pengeluaran(app: Application) -> laravel::Result<()> {
    let user = buat_pengguna(&app).await?;
    let saku = dompet(&user, WalletKind::UangSaku).await;
    let tabungan = dompet(&user, WalletKind::Tabungan).await;
    let rokok = kategori(&user, "Rokok").await;

    create!(Transaction {
        user_id: user.id,
        kind: TransactionKind::Income,
        name: "Uang saku",
        amount: 400_000,
        transaction_date: tanggal(1),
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
        name: "Rokok",
        amount: 36_000,
        transaction_date: tanggal(2),
        category_id: Some(rokok.id),
        source_wallet_id: Some(saku.id),
        destination_wallet_id: None,
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    create!(Transaction {
        user_id: user.id,
        kind: TransactionKind::Transfer,
        name: "Setoran tabungan",
        amount: 50_000,
        transaction_date: tanggal(3),
        category_id: None,
        source_wallet_id: Some(saku.id),
        destination_wallet_id: Some(tabungan.id),
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    let saku_saldo = buku::saldo_kind(user.id, WalletKind::UangSaku).await?;
    let tabungan_saldo = buku::saldo_kind(user.id, WalletKind::Tabungan).await?;

    assert_eq!(saku_saldo, 314_000);
    assert_eq!(tabungan_saldo, 50_000);

    let transaksi = buku::transaksi_bulan(user.id, waktu::tahun_ini(), waktu::bulan_ini()).await?;
    let ringkasan = buku::ringkasan(&transaksi);
    assert_eq!(ringkasan.total_masuk, 400_000);
    // Transfer tabungan tidak masuk total pengeluaran.
    assert_eq!(ringkasan.total_keluar, 36_000);

    Ok(())
}

#[laravel::test]
async fn anggaran_menghitung_pengeluaran_dari_dompet_mana_pun(app: Application) -> laravel::Result<()> {
    let user = buat_pengguna(&app).await?;
    let dana = dompet(&user, WalletKind::DanaKelompok).await;
    let rokok = kategori(&user, "Rokok").await;

    // Rokok dibayar dari Dana Kelompok tetap masuk realisasi anggaran Rokok.
    create!(Transaction {
        user_id: user.id,
        kind: TransactionKind::Income,
        name: "Uang kelompok",
        amount: 50_000,
        transaction_date: tanggal(1),
        category_id: None,
        source_wallet_id: None,
        destination_wallet_id: Some(dana.id),
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    create!(Transaction {
        user_id: user.id,
        kind: TransactionKind::Expense,
        name: "Rokok dari dana kelompok",
        amount: 36_000,
        transaction_date: tanggal(2),
        category_id: Some(rokok.id),
        source_wallet_id: Some(dana.id),
        destination_wallet_id: None,
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    let baris = buku::anggaran_bulan(user.id, waktu::tahun_ini(), waktu::bulan_ini()).await?;
    let rokok_baris = baris.iter().find(|b| b.label == "Rokok").unwrap();

    assert_eq!(rokok_baris.realisasi, 36_000);
    assert_eq!(rokok_baris.sisa, 124_000);
    assert_eq!(rokok_baris.persen, 23);

    Ok(())
}

#[laravel::test]
async fn progres_tabungan_dan_estimasi_benar(app: Application) -> laravel::Result<()> {
    let user = buat_pengguna(&app).await?;
    let saku = dompet(&user, WalletKind::UangSaku).await;
    let tabungan = dompet(&user, WalletKind::Tabungan).await;
    let goal = app::models::SavingsGoal::query()
        .filter(app::models::SavingsGoal::user_id.eq(user.id))
        .first()
        .await?
        .unwrap();

    create!(Transaction {
        user_id: user.id,
        kind: TransactionKind::Income,
        name: "Uang saku",
        amount: 100_000,
        transaction_date: tanggal(1),
        category_id: None,
        source_wallet_id: None,
        destination_wallet_id: Some(saku.id),
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    let transfer = create!(Transaction {
        user_id: user.id,
        kind: TransactionKind::Transfer,
        name: "Setoran",
        amount: 50_000,
        transaction_date: tanggal(2),
        category_id: None,
        source_wallet_id: Some(saku.id),
        destination_wallet_id: Some(tabungan.id),
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    create!(SavingsTransaction {
        user_id: user.id,
        savings_goal_id: goal.id,
        transaction_id: transfer.id,
        kind: SavingsKind::Deposit,
        amount: 50_000,
        transaction_date: tanggal(2),
    })
    .await?;

    let progres = buku::progres_tabungan(user.id).await?.unwrap();
    assert_eq!(progres.terkumpul, 50_000);
    assert_eq!(progres.persen, 13); // 12,5% dibulatkan
    assert_eq!(progres.estimasi_bulan, 7); // (400.000 - 50.000) / 50.000

    Ok(())
}

#[laravel::test]
async fn modal_dan_untung_rugi_investasi_tidak_dihitung_dua_kali(
    app: Application,
) -> laravel::Result<()> {
    let user = buat_pengguna(&app).await?;
    let saku = dompet(&user, WalletKind::UangSaku).await;
    let dompet_investasi = dompet(&user, WalletKind::Investasi).await;

    create!(Transaction {
        user_id: user.id,
        kind: TransactionKind::Income,
        name: "Uang saku",
        amount: 100_000,
        transaction_date: tanggal(1),
        category_id: None,
        source_wallet_id: None,
        destination_wallet_id: Some(saku.id),
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    let investment = create!(Investment {
        user_id: user.id,
        name: "Dana Kas",
        manager: "Dana Indonesia",
        investment_type: "RDPU",
        current_value: Some(26_000),
    })
    .await?;

    let transfer = create!(Transaction {
        user_id: user.id,
        kind: TransactionKind::Transfer,
        name: "Pembelian",
        amount: 25_000,
        transaction_date: tanggal(2),
        category_id: None,
        source_wallet_id: Some(saku.id),
        destination_wallet_id: Some(dompet_investasi.id),
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    create!(InvestmentTransaction {
        user_id: user.id,
        investment_id: investment.id,
        transaction_id: transfer.id,
        amount: 25_000,
        purchase_date: tanggal(2),
    })
    .await?;

    assert_eq!(buku::modal_investasi(user.id).await?, 25_000);

    let modal = buku::modal_investasi(user.id).await?;
    let nilai = investment.current_value.unwrap();
    let untung = nilai - modal;
    let persen = (untung as f64 / modal as f64 * 100.0).round() as i64;

    assert_eq!(untung, 1_000);
    assert_eq!(persen, 4);

    // Pembelian investasi bukan pengeluaran konsumtif.
    let transaksi = buku::transaksi_bulan(user.id, waktu::tahun_ini(), waktu::bulan_ini()).await?;
    assert_eq!(buku::ringkasan(&transaksi).total_keluar, 0);

    Ok(())
}

#[laravel::test]
async fn data_pengguna_lain_tidak_tercampur(app: Application) -> laravel::Result<()> {
    let a = buat_pengguna(&app).await?;
    let b = buat_pengguna(&app).await?;

    let saku_a = dompet(&a, WalletKind::UangSaku).await;
    let kategori_a = kategori(&a, "Jajan").await;

    create!(Transaction {
        user_id: a.id,
        kind: TransactionKind::Income,
        name: "Milik A",
        amount: 400_000,
        transaction_date: tanggal(1),
        category_id: None,
        source_wallet_id: None,
        destination_wallet_id: Some(saku_a.id),
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    create!(Transaction {
        user_id: a.id,
        kind: TransactionKind::Expense,
        name: "Jajan A",
        amount: 20_000,
        transaction_date: tanggal(2),
        category_id: Some(kategori_a.id),
        source_wallet_id: Some(saku_a.id),
        destination_wallet_id: None,
        group_event_id: None,
        note: None,
        deleted_at: None,
    })
    .await?;

    assert_eq!(buku::saldo_kind(a.id, WalletKind::UangSaku).await?, 380_000);
    assert_eq!(buku::saldo_kind(b.id, WalletKind::UangSaku).await?, 0);

    let transaksi_b = buku::transaksi_bulan(b.id, waktu::tahun_ini(), waktu::bulan_ini()).await?;
    assert!(transaksi_b.is_empty());

    Ok(())
}
