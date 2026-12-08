use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::models::{
    Category, CategoryKind, Transaction, TransactionKind, User, Wallet, WalletKind,
};

/// Dompet milik pengguna, atau pesan validasi bila tidak ada.
pub async fn dompet(user_id: u64, wallet_id: u64) -> laravel::Result<Wallet> {
    let dompet = Wallet::query()
        .filter(Wallet::id.eq(wallet_id) & Wallet::user_id.eq(user_id))
        .first()
        .await?;

    match dompet {
        Some(dompet) => Ok(dompet),
        None => invalid!("wallet_id" => "Dompet tidak ditemukan."),
    }
}

/// Dompet berdasarkan jenisnya.
pub async fn dompet_kind(user_id: u64, kind: WalletKind) -> laravel::Result<Wallet> {
    let dompet = Wallet::query()
        .filter(Wallet::user_id.eq(user_id) & Wallet::kind.eq(kind))
        .first()
        .await?;

    match dompet {
        Some(dompet) => Ok(dompet),
        None => invalid!("wallet_id" => "Dompet bawaan tidak ditemukan. Coba login ulang."),
    }
}

/// Kategori milik pengguna dengan jenis yang diharapkan.
pub async fn kategori(
    user_id: u64,
    category_id: u64,
    kind: CategoryKind,
) -> laravel::Result<Category> {
    let kategori = Category::query()
        .filter(Category::id.eq(category_id) & Category::user_id.eq(user_id))
        .first()
        .await?;

    match kategori {
        Some(kategori) if kategori.kind == kind => Ok(kategori),
        Some(_) => invalid!("category_id" => "Kategori tidak sesuai dengan jenis transaksi."),
        None => invalid!("category_id" => "Kategori tidak ditemukan."),
    }
}

/// Transaksi milik pengguna. Data pengguna lain menghasilkan 404.
pub async fn transaksi_milik(
    user_id: u64,
    transaction_id: u64,
    kind: TransactionKind,
) -> laravel::Result<Transaction> {
    let transaksi = Transaction::query()
        .filter(Transaction::id.eq(transaction_id) & Transaction::user_id.eq(user_id))
        .first()
        .await?;

    match transaksi {
        Some(t) if t.kind == kind && t.deleted_at.is_none() => Ok(t),
        _ => Err(laravel::abort(404)),
    }
}

pub fn hari_ini() -> Date {
    crate::services::waktu::hari_ini()
}

/// Daftar dompet untuk pilihan form.
pub async fn semua_dompet(user_id: u64) -> laravel::Result<Vec<Wallet>> {
    let mut dompet = Wallet::query()
        .filter(Wallet::user_id.eq(user_id))
        .get()
        .await?;

    dompet.sort_by_key(|w| match w.kind {
        WalletKind::UangSaku => 0,
        WalletKind::DanaKelompok => 1,
        WalletKind::Tabungan => 2,
        WalletKind::Investasi => 3,
    });

    Ok(dompet)
}

/// Kategori aktif untuk pilihan form.
pub async fn semua_kategori(user_id: u64, kind: CategoryKind) -> laravel::Result<Vec<Category>> {
    Category::query()
        .filter(
            Category::user_id.eq(user_id)
                & Category::kind.eq(kind)
                & Category::is_archived.eq(false),
        )
        .order_by(Category::name)
        .get()
        .await
}

/// Nama pengguna untuk halaman yang hanya butuh sapaan.
pub fn nama_pengguna(user: &User) -> String {
    user.name.clone()
}
