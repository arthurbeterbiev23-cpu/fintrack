use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::view::View;

use crate::http::handlers::dukungan;
use crate::models::{
    Category, CategoryKind, GroupEvent, Transaction, TransactionKind, User, UserSetting, WalletKind,
};
use crate::services::{buku, kegiatan, waktu};

#[laravel::query]
pub struct Filter {
    pub bulan: Option<i32>,
    pub tahun: Option<i32>,
    pub q: Option<String>,
    pub kategori: Option<u64>,
}

#[laravel::input]
#[validate(authenticated, form = "pengeluaran")]
pub struct SimpanPengeluaran {
    #[validate(
        required.message("Nama pengeluaran wajib diisi."),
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
    #[validate(required.message("Dompet sumber wajib dipilih."))]
    source_wallet_id: u64,
    #[validate(max_length(500).message("Catatan paling panjang 500 karakter."))]
    note: Option<String>,
    /// Kegiatan kelompok: bila diisi, pengeluaran dibayar dari Dana Kelompok
    /// dan dipecah otomatis ke Uang Saku saat dana kegiatan tidak cukup.
    group_event_id: Option<u64>,
    /// Khusus kategori Rokok: jumlah bungkus dan harga per bungkus.
    bungkus: Option<i64>,
    harga_bungkus: Option<i64>,
}

pub async fn index(
    user: Authenticated<User>,
    Query(filter): Query<Filter>,
) -> laravel::Result<View> {
    let tahun = filter.tahun.unwrap_or_else(waktu::tahun_ini).clamp(2000, 2100);
    let bulan = filter.bulan.unwrap_or_else(waktu::bulan_ini).clamp(1, 12);
    let awal = waktu::awal_bulan(tahun, bulan);
    let akhir = waktu::akhir_bulan(tahun, bulan);

    let mut query = Transaction::query().filter(
        Transaction::user_id.eq(user.id)
            & Transaction::active()
            & Transaction::kind.eq(TransactionKind::Expense)
            & Transaction::transaction_date.between(awal, akhir),
    );

    if let Some(q) = filter.q.as_ref().filter(|q| !q.trim().is_empty()) {
        query = query.filter(Transaction::name.contains(q.trim()));
    }

    if let Some(kategori) = filter.kategori {
        query = query.filter(Transaction::category_id.eq(kategori));
    }

    // Paginasi, daftar kategori, rata-rata jajan, dan grafik rokok berjalan bersamaan.
    let (transaksi, kategori, per_kategori, rokok) = tokio::join!(
        query
            .with((
                Transaction::category,
                Transaction::source_wallet,
                Transaction::group_event,
            ))
            .order_by(Transaction::transaction_date.desc())
            .order_by(Transaction::id.desc())
            .paginate(20),
        dukungan::semua_kategori(user.id, CategoryKind::Expense),
        buku::pengeluaran_per_kategori(user.id, tahun, bulan),
        buku::rokok_per_bulan(user.id, 6),
    );

    let transaksi = transaksi?;
    let kategori = kategori?;
    let per_kategori = per_kategori?;
    let rokok = rokok?;

    // Rata-rata jajan per hari bulan ini dibanding target Rp10.000.
    let jajan = per_kategori
        .into_iter()
        .find(|(nama, _)| nama == "Jajan")
        .map(|(_, nilai)| nilai)
        .unwrap_or(0);
    let hari_berjalan = i64::from(waktu::hari_ini().day()).max(1);
    let rata_jajan = jajan / hari_berjalan;

    Ok(view(
        "pengeluaran.index",
        data! {
            halaman => "pengeluaran",
            pengguna => &*user,
            tahun,
            bulan,
            bulan_label => waktu::label_bulan(bulan),
            transaksi,
            kategori,
            q => filter.q.clone().unwrap_or_default(),
            kategori_terpilih => filter.kategori,
            rata_jajan,
            target_jajan => 10_000_i64,
            rokok,
        },
    ))
}

pub async fn create(
    user: Authenticated<User>,
    Query(filter): Query<Filter>,
) -> laravel::Result<View> {
    let dompet = dukungan::semua_dompet(user.id).await?;
    let kategori = dukungan::semua_kategori(user.id, CategoryKind::Expense).await?;
    let events = kegiatan::daftar(user.id).await?;

    let pengaturan = harga_rokok_default(user.id).await?;

    Ok(view(
        "pengeluaran.form",
        data! {
            halaman => "pengeluaran",
            pengguna => &*user,
            dompet,
            kategori,
            events,
            hari_ini => dukungan::hari_ini(),
            harga_rokok => pengaturan,
            transaksi => Option::<Transaction>::None,
            event_terpilih => filter.kategori,
            bulan => filter.bulan.unwrap_or_else(waktu::bulan_ini),
            tahun => filter.tahun.unwrap_or_else(waktu::tahun_ini),
        },
    ))
}

pub async fn store(
    user: Authenticated<User>,
    form: Valid<SimpanPengeluaran>,
) -> laravel::Result<Redirect> {
    let kategori =
        dukungan::kategori(user.id, form.category_id, CategoryKind::Expense).await?;
    let dompet = dukungan::dompet(user.id, form.source_wallet_id).await?;

    // Rokok: total dihitung dari jumlah bungkus × harga per bungkus.
    let mut nominal = form.amount;
    if kategori.name == "Rokok" {
        if let (Some(bungkus), Some(harga)) = (form.bungkus, form.harga_bungkus) {
            if bungkus > 0 && harga > 0 {
                nominal = bungkus * harga;
            }
        }
    }

    db::transaction(async |_| {
        if let Some(event_id) = form.group_event_id {
            simpan_pengeluaran_kegiatan(user.id, event_id, &kategori, &form, nominal).await?;
        } else {
            create!(Transaction {
                user_id: user.id,
                kind: TransactionKind::Expense,
                name: &form.name,
                amount: nominal,
                transaction_date: form.transaction_date,
                category_id: Some(kategori.id),
                source_wallet_id: Some(dompet.id),
                destination_wallet_id: None,
                group_event_id: None,
                note: crate::services::keamanan::enkripsi_catatan(form.note.clone())?,
                deleted_at: Option::<laravel::time::Timestamp>::None,
            })
            .await?;
        }

        buku::pastikan_saldo_aman(user.id).await
    })
    .await?;

    Ok(redirect!(index).with("status", "Pengeluaran tersimpan."))
}

/// Saat pengeluaran melebihi dana kegiatan, pecah menjadi dua transaksi:
/// sebesar sisa dana dari Dana Kelompok, sisanya dari Uang Saku.
async fn simpan_pengeluaran_kegiatan(
    user_id: u64,
    event_id: u64,
    kategori: &Category,
    form: &SimpanPengeluaran,
    nominal: i64,
) -> laravel::Result<()> {
    let sisa = kegiatan::sisa(user_id, event_id).await?.max(0);
    let dana = dukungan::dompet_kind(user_id, WalletKind::DanaKelompok).await?;
    let saku = dukungan::dompet_kind(user_id, WalletKind::UangSaku).await?;

    // Kegiatan harus milik pengguna ini; kalau tidak, jangan tautkan transaksi ke ID itu.
    let _event = GroupEvent::query()
        .filter(GroupEvent::id.eq(event_id) & GroupEvent::user_id.eq(user_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    if sisa >= nominal {
        create!(Transaction {
            user_id,
            kind: TransactionKind::Expense,
            name: &form.name,
            amount: nominal,
            transaction_date: form.transaction_date,
            category_id: Some(kategori.id),
            source_wallet_id: Some(dana.id),
            destination_wallet_id: None,
            group_event_id: Some(event_id),
            note: crate::services::keamanan::enkripsi_catatan(form.note.clone())?,
            deleted_at: Option::<laravel::time::Timestamp>::None,
        })
        .await?;
    } else {
        if sisa > 0 {
            create!(Transaction {
                user_id,
                kind: TransactionKind::Expense,
                name: format!("{} (dana kegiatan)", form.name),
                amount: sisa,
                transaction_date: form.transaction_date,
                category_id: Some(kategori.id),
                source_wallet_id: Some(dana.id),
                destination_wallet_id: None,
                group_event_id: Some(event_id),
                note: crate::services::keamanan::enkripsi_catatan(form.note.clone())?,
                deleted_at: Option::<laravel::time::Timestamp>::None,
            })
            .await?;
        }

        create!(Transaction {
            user_id,
            kind: TransactionKind::Expense,
            name: format!("{} (dari Uang Saku)", form.name),
            amount: nominal - sisa,
            transaction_date: form.transaction_date,
            category_id: Some(kategori.id),
            source_wallet_id: Some(saku.id),
            destination_wallet_id: None,
            group_event_id: Some(event_id),
            note: crate::services::keamanan::enkripsi_catatan(form.note.clone())?,
            deleted_at: Option::<laravel::time::Timestamp>::None,
        })
        .await?;
    }

    Ok(())
}

pub async fn edit(
    user: Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<View> {
    let transaksi =
        dukungan::transaksi_milik(user.id, id, TransactionKind::Expense).await?;
    let dompet = dukungan::semua_dompet(user.id).await?;
    let kategori = dukungan::semua_kategori(user.id, CategoryKind::Expense).await?;
    let events = kegiatan::daftar(user.id).await?;

    Ok(view(
        "pengeluaran.form",
        data! {
            halaman => "pengeluaran",
            pengguna => &*user,
            dompet,
            kategori,
            events,
            hari_ini => transaksi.transaction_date,
            harga_rokok => harga_rokok_default(user.id).await?,
            transaksi => Some(transaksi),
            event_terpilih => Option::<u64>::None,
            bulan => waktu::bulan_ini(),
            tahun => waktu::tahun_ini(),
        },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    form: Valid<SimpanPengeluaran>,
) -> laravel::Result<Redirect> {
    let mut transaksi =
        dukungan::transaksi_milik(user.id, id, TransactionKind::Expense).await?;

    // Pengeluaran yang tertaut kegiatan dipecah otomatis menjadi dua baris.
    // Mengubah satu baris saja akan merusak pembagian, jadi arahkan ke hapus+catat ulang.
    if transaksi.group_event_id.is_some() {
        let mut errors = laravel::validation::InvalidInput::new();
        errors.add(
            "name",
            "Pengeluaran kegiatan tidak bisa diubah langsung. Hapus lalu catat ulang agar pemecahan Dana Kelompok dan Uang Saku dihitung ulang.",
        );
        return Err(errors.into());
    }

    let kategori =
        dukungan::kategori(user.id, form.category_id, CategoryKind::Expense).await?;
    let dompet = dukungan::dompet(user.id, form.source_wallet_id).await?;

    let mut nominal = form.amount;
    if kategori.name == "Rokok" {
        if let (Some(bungkus), Some(harga)) = (form.bungkus, form.harga_bungkus) {
            if bungkus > 0 && harga > 0 {
                nominal = bungkus * harga;
            }
        }
    }

    db::transaction(async |_| {
        laravel::model::update!(transaksi {
            name: &form.name,
            amount: nominal,
            transaction_date: form.transaction_date,
            category: &kategori,
            source_wallet: &dompet,
            group_event_id: form.group_event_id,
            note: crate::services::keamanan::enkripsi_catatan(form.note.clone())?,
        })
        .await?;

        buku::pastikan_saldo_aman(user.id).await
    })
    .await?;

    Ok(redirect!(index).with("status", "Pengeluaran diperbarui."))
}

pub async fn destroy(
    user: Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Redirect> {
    let mut transaksi =
        dukungan::transaksi_milik(user.id, id, TransactionKind::Expense).await?;

    db::transaction(async |_| {
        laravel::model::update!(transaksi {
            deleted_at: Some(laravel::now().timestamp()),
        })
        .await?;
        buku::pastikan_saldo_aman(user.id).await
    })
    .await?;

    Ok(redirect!(index).with("status", "Pengeluaran dihapus."))
}

/// Harga rokok default dari pengaturan pengguna, jatuh ke Rp36.000 bila belum ada.
async fn harga_rokok_default(user_id: u64) -> laravel::Result<i64> {
    let pengaturan = UserSetting::query()
        .filter(UserSetting::user_id.eq(user_id))
        .first()
        .await?;

    Ok(pengaturan
        .map(|p| p.default_cigarette_price)
        .unwrap_or(36_000))
}

/// Pilihan kategori untuk halaman lain (dipakai form kegiatan).
pub async fn kategori_pengeluaran(user_id: u64) -> laravel::Result<Vec<Category>> {
    dukungan::semua_kategori(user_id, CategoryKind::Expense).await
}
