use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::view::View;

use crate::http::handlers::dukungan;
use crate::models::{CategoryKind, Transaction, TransactionKind, User};
use crate::services::{buku, waktu};

#[laravel::query]
pub struct Filter {
    pub bulan: Option<i32>,
    pub tahun: Option<i32>,
    pub q: Option<String>,
}

pub struct Halaman {
    pub tahun: i32,
    pub bulan: i32,
    pub awal: Date,
    pub akhir: Date,
}

pub fn halaman(filter: &Filter) -> Halaman {
    let tahun = filter.tahun.unwrap_or_else(waktu::tahun_ini).clamp(2000, 2100);
    let bulan = filter.bulan.unwrap_or_else(waktu::bulan_ini).clamp(1, 12);

    Halaman {
        tahun,
        bulan,
        awal: waktu::awal_bulan(tahun, bulan),
        akhir: waktu::akhir_bulan(tahun, bulan),
    }
}

#[laravel::input]
#[validate(authenticated, form = "pemasukan")]
pub struct SimpanPemasukan {
    #[validate(
        required.message("Nama pemasukan wajib diisi."),
        max_length(255).message("Nama paling panjang 255 karakter.")
    )]
    name: String,
    #[validate(required.message("Kategori wajib dipilih."))]
    category_id: u64,
    #[validate(
        required.message("Nominal wajib diisi."),
        min_value(1).message("Nominal harus lebih dari nol.")
    )]
    amount: i64,
    #[validate(required.message("Tanggal wajib diisi."))]
    transaction_date: Date,
    #[validate(required.message("Dompet tujuan wajib dipilih."))]
    destination_wallet_id: u64,
    #[validate(max_length(500).message("Catatan paling panjang 500 karakter."))]
    note: Option<String>,
}

pub async fn index(
    user: Authenticated<User>,
    Query(filter): Query<Filter>,
) -> laravel::Result<View> {
    let h = halaman(&filter);
    let transaksi = buku::transaksi_bulan(user.id, h.tahun, h.bulan).await?;
    let masuk: Vec<Transaction> = transaksi
        .into_iter()
        .filter(|t| t.kind == TransactionKind::Income)
        .collect();
    let total: i64 = masuk.iter().map(|t| t.amount).sum();

    Ok(view(
        "pemasukan.index",
        data! {
            halaman => "pemasukan",
            pengguna => &*user,
            tahun => h.tahun,
            bulan => h.bulan,
            bulan_label => waktu::label_bulan(h.bulan),
            transaksi => masuk,
            total,
        },
    ))
}

pub async fn create(
    user: Authenticated<User>,
) -> laravel::Result<View> {
    let dompet = dukungan::semua_dompet(user.id).await?;
    let kategori = dukungan::semua_kategori(user.id, CategoryKind::Income).await?;

    Ok(view(
        "pemasukan.form",
        data! {
            halaman => "pemasukan",
            pengguna => &*user,
            dompet,
            kategori,
            hari_ini => dukungan::hari_ini(),
            transaksi => Option::<Transaction>::None,
        },
    ))
}

pub async fn store(
    user: Authenticated<User>,
    form: Valid<SimpanPemasukan>,
) -> laravel::Result<Redirect> {
    let kategori =
        dukungan::kategori(user.id, form.category_id, CategoryKind::Income).await?;
    let dompet = dukungan::dompet(user.id, form.destination_wallet_id).await?;

    db::transaction(async |_| {
        create!(Transaction {
            user_id: user.id,
            kind: TransactionKind::Income,
            name: &form.name,
            amount: form.amount,
            transaction_date: form.transaction_date,
            category_id: Some(kategori.id),
            source_wallet_id: None,
            destination_wallet_id: Some(dompet.id),
            group_event_id: None,
            note: crate::services::keamanan::enkripsi_catatan(form.note.clone()),
            deleted_at: Option::<laravel::time::Timestamp>::None,
        })
        .await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(index).with("status", "Pemasukan tersimpan."))
}

pub async fn edit(
    user: Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<View> {
    let mut transaksi =
        dukungan::transaksi_milik(user.id, id, TransactionKind::Income).await?;
    let dompet = dukungan::semua_dompet(user.id).await?;
    let kategori = dukungan::semua_kategori(user.id, CategoryKind::Income).await?;

    Ok(view(
        "pemasukan.form",
        data! {
            halaman => "pemasukan",
            pengguna => &*user,
            dompet,
            kategori,
            hari_ini => transaksi.transaction_date,
            transaksi => Some(transaksi),
        },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    form: Valid<SimpanPemasukan>,
) -> laravel::Result<Redirect> {
    let mut transaksi =
        dukungan::transaksi_milik(user.id, id, TransactionKind::Income).await?;
    let kategori =
        dukungan::kategori(user.id, form.category_id, CategoryKind::Income).await?;
    let dompet = dukungan::dompet(user.id, form.destination_wallet_id).await?;

    db::transaction(async |_| {
        laravel::model::update!(transaksi {
            name: &form.name,
            amount: form.amount,
            transaction_date: form.transaction_date,
            category: &kategori,
            destination_wallet: &dompet,
            note: crate::services::keamanan::enkripsi_catatan(form.note.clone()),
        })
        .await?;

        // Perubahan pemasukan bisa membuat saldo dompet lain negatif (misalnya
        // pemasukan dipindah dompet). Tolak bila ada saldo negatif.
        buku::pastikan_saldo_aman(user.id).await
    })
    .await?;

    Ok(redirect!(index).with("status", "Pemasukan diperbarui."))
}

pub async fn destroy(
    user: Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Redirect> {
    let mut transaksi =
        dukungan::transaksi_milik(user.id, id, TransactionKind::Income).await?;

    db::transaction(async |_| {
        laravel::model::update!(transaksi {
            deleted_at: Some(laravel::now().timestamp()),
        })
        .await?;
        buku::pastikan_saldo_aman(user.id).await
    })
    .await?;

    Ok(redirect!(index).with("status", "Pemasukan dihapus."))
}
