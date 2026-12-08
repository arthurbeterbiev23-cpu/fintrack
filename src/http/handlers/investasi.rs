use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::view::View;

use crate::http::handlers::dukungan;
use crate::models::{
    Investment, InvestmentTransaction, Transaction, TransactionKind, User, WalletKind,
};
use crate::services::{buku, waktu};

#[laravel::input]
#[validate(authenticated, form = "produk")]
pub struct ProdukBaru {
    #[validate(
        required.message("Nama produk wajib diisi."),
        max_length(255).message("Nama paling panjang 255 karakter.")
    )]
    name: String,
    #[validate(
        required.message("Nama manajer investasi wajib diisi."),
        max_length(255).message("Nama manajer paling panjang 255 karakter.")
    )]
    manager: String,
    #[validate(required.message("Jenis investasi wajib diisi."))]
    investment_type: String,
    #[validate(min_value(0).message("Nilai tidak boleh negatif."))]
    current_value: Option<i64>,
}

#[laravel::input]
#[validate(authenticated, form = "nilai")]
pub struct UbahNilai {
    #[validate(min_value(0).message("Nilai tidak boleh negatif."))]
    current_value: i64,
}

#[laravel::input]
#[validate(authenticated, form = "beli")]
pub struct Pembelian {
    #[validate(required.message("Produk wajib dipilih."))]
    investment_id: u64,
    #[validate(
        required.message("Nominal wajib diisi."),
        min_value(1).message("Nominal harus lebih dari nol.")
    )]
    amount: i64,
    #[validate(required.message("Tanggal wajib diisi."))]
    purchase_date: Date,
}

#[derive(serde::Serialize)]
pub struct BarisInvestasi {
    pub investment: Investment,
    pub modal: i64,
    pub nilai: Option<i64>,
    pub untung: Option<i64>,
    pub persen: Option<i64>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<View> {
    let produk = Investment::query()
        .filter(Investment::user_id.eq(user.id))
        .order_by(Investment::id)
        .get()
        .await?;

    let mut daftar = Vec::new();
    let mut total_modal = 0_i64;
    let mut total_nilai = 0_i64;

    for investment in produk {
        let modal: Option<i64> = InvestmentTransaction::query()
            .filter(
                InvestmentTransaction::user_id.eq(user.id)
                    & InvestmentTransaction::investment_id.eq(investment.id),
            )
            .sum(InvestmentTransaction::amount)
            .await?;
        let modal = modal.unwrap_or(0);
        let nilai = investment.current_value;
        let untung = nilai.map(|n| n - modal);
        let persen = nilai.and_then(|n| {
            if modal > 0 {
                Some(((n - modal) as f64 / modal as f64 * 100.0).round() as i64)
            } else {
                None
            }
        });

        total_modal += modal;
        total_nilai += nilai.unwrap_or(modal);

        daftar.push(BarisInvestasi {
            investment,
            modal,
            nilai,
            untung,
            persen,
        });
    }

    let riwayat = InvestmentTransaction::query()
        .filter(InvestmentTransaction::user_id.eq(user.id))
        .with((InvestmentTransaction::investment, InvestmentTransaction::transaction))
        .order_by(InvestmentTransaction::purchase_date.desc())
        .order_by(InvestmentTransaction::id.desc())
        .get()
        .await?;

    let saldo_investasi = buku::saldo_kind(user.id, WalletKind::Investasi).await?;
    let progres = buku::progres_tabungan(user.id).await?;
    let tahap_dua = progres
        .as_ref()
        .map(|p| p.target > 0 && p.persen >= 100)
        .unwrap_or(false);

    Ok(view(
        "investasi.index",
        data! {
            halaman => "investasi",
            pengguna => &*user,
            daftar,
            riwayat,
            total_modal,
            total_nilai,
            saldo_investasi,
            hari_ini => waktu::hari_ini(),
            tahap_dua,
        },
    ))
}

pub async fn store_produk(
    user: Authenticated<User>,
    Valid(form): Valid<ProdukBaru>,
) -> laravel::Result<Redirect> {
    create!(Investment {
        user_id: user.id,
        name: &form.name,
        manager: &form.manager,
        investment_type: &form.investment_type,
        current_value: form.current_value,
    })
    .await?;

    Ok(redirect!(index).with("status", "Produk investasi ditambahkan."))
}

pub async fn update_nilai(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<UbahNilai>,
) -> laravel::Result<Redirect> {
    let mut investment = produk_milik(user.id, id).await?;
    laravel::model::update!(investment { current_value: Some(form.current_value) }).await?;

    Ok(redirect!(index).with("status", "Nilai terkini diperbarui."))
}

/// Pembelian reksadana = transfer Uang Saku → dompet Investasi, bukan pengeluaran.
pub async fn beli(
    user: Authenticated<User>,
    Valid(form): Valid<Pembelian>,
) -> laravel::Result<Redirect> {
    let investment = produk_milik(user.id, form.investment_id).await?;
    let saku = dukungan::dompet_kind(user.id, WalletKind::UangSaku).await?;
    let dompet_investasi = dukungan::dompet_kind(user.id, WalletKind::Investasi).await?;

    db::transaction(async |_| {
        let transfer = create!(Transaction {
            user_id: user.id,
            kind: TransactionKind::Transfer,
            name: format!("Pembelian {}", investment.name),
            amount: form.amount,
            transaction_date: form.purchase_date,
            category_id: None,
            source_wallet_id: Some(saku.id),
            destination_wallet_id: Some(dompet_investasi.id),
            group_event_id: None,
            note: Some("Pembelian reksadana".to_owned()),
            deleted_at: Option::<laravel::time::Timestamp>::None,
        })
        .await?;

        create!(InvestmentTransaction {
            user_id: user.id,
            investment_id: investment.id,
            transaction_id: transfer.id,
            amount: form.amount,
            purchase_date: form.purchase_date,
        })
        .await?;

        buku::pastikan_saldo_aman(user.id).await
    })
    .await?;

    Ok(redirect!(index).with("status", "Pembelian reksadana tercatat."))
}

async fn produk_milik(user_id: u64, id: u64) -> laravel::Result<Investment> {
    let investment = Investment::query()
        .filter(Investment::id.eq(id) & Investment::user_id.eq(user_id))
        .first()
        .await?;

    match investment {
        Some(investment) => Ok(investment),
        None => Err(laravel::abort(404)),
    }
}
