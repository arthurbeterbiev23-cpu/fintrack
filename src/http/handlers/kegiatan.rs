use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::view::View;

use crate::http::handlers::dukungan;
use crate::models::{
    Category, CategoryKind, GroupEvent, GroupEventStatus, Transaction, TransactionKind, User,
    WalletKind,
};
use crate::services::{buku, kegiatan, waktu};

#[laravel::input]
#[validate(authenticated, form = "kegiatan")]
pub struct SimpanKegiatan {
    #[validate(
        required.message("Nama kegiatan wajib diisi."),
        max_length(255).message("Nama paling panjang 255 karakter.")
    )]
    name: String,
    #[validate(required.message("Tanggal kegiatan wajib diisi."))]
    event_date: Date,
    #[validate(
        required.message("Anggaran kegiatan wajib diisi."),
        min_value(0).message("Anggaran tidak boleh negatif.")
    )]
    budget_amount: i64,
    /// Uang tambahan yang diterima saat kumpul; dicatat sebagai pemasukan.
    #[validate(min_value(0).message("Uang diterima tidak boleh negatif."))]
    uang_diterima: Option<i64>,
    #[validate(max_length(500).message("Catatan paling panjang 500 karakter."))]
    notes: Option<String>,
}

#[laravel::input]
#[validate(authenticated, form = "pindah")]
pub struct PindahSisa {
    #[validate(required.message("Nominal wajib diisi."), min_value(1).message("Nominal harus lebih dari nol."))]
    amount: i64,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<View> {
    let daftar = kegiatan::daftar(user.id).await?;

    Ok(view(
        "kegiatan.index",
        data! {
            halaman => "kegiatan",
            pengguna => &*user,
            daftar,
            hari_ini => waktu::hari_ini(),
        },
    ))
}

pub async fn store(
    user: Authenticated<User>,
    Valid(form): Valid<SimpanKegiatan>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let event = create!(GroupEvent {
            user_id: user.id,
            name: &form.name,
            event_date: form.event_date,
            budget_amount: form.budget_amount,
            notes: crate::services::keamanan::enkripsi_catatan(form.notes.clone())?,
            status: GroupEventStatus::Planned,
        })
        .await?;

        if let Some(diterima) = form.uang_diterima.filter(|n| *n > 0) {
            let kategori = Category::query()
                .filter(
                    Category::user_id.eq(user.id)
                        & Category::kind.eq(CategoryKind::Income)
                        & Category::name.eq("Uang tambahan kelompok"),
                )
                .first()
                .await?;

            let dompet = dukungan::dompet_kind(user.id, WalletKind::DanaKelompok).await?;

            create!(Transaction {
                user_id: user.id,
                kind: TransactionKind::Income,
                name: format!("Uang tambahan: {}", form.name),
                amount: diterima,
                transaction_date: form.event_date,
                category_id: kategori.map(|k| k.id),
                source_wallet_id: None,
                destination_wallet_id: Some(dompet.id),
                group_event_id: Some(event.id),
                note: Some("Uang tambahan kelompok".to_owned()),
                deleted_at: Option::<laravel::time::Timestamp>::None,
            })
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(redirect!(index).with("status", "Kegiatan dibuat."))
}

pub async fn show(
    user: Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<View> {
    let event = event_milik(user.id, id).await?;
    let diterima = kegiatan::uang_diterima(user.id, id).await?;
    let terpakai = kegiatan::terpakai_dana(user.id, id).await?;

    let transaksi = Transaction::query()
        .filter(
            Transaction::user_id.eq(user.id)
                & Transaction::active()
                & Transaction::group_event_id.eq(id),
        )
        .with((Transaction::category, Transaction::source_wallet))
        .order_by(Transaction::transaction_date)
        .get()
        .await?;

    let kategori = dukungan::semua_kategori(user.id, CategoryKind::Expense).await?;
    let dompet = dukungan::semua_dompet(user.id).await?;

    Ok(view(
        "kegiatan.show",
        data! {
            halaman => "kegiatan",
            pengguna => &*user,
            event,
            diterima,
            terpakai,
            sisa => diterima - terpakai,
            transaksi,
            kategori,
            dompet,
            hari_ini => waktu::hari_ini(),
        },
    ))
}

pub async fn selesai(
    user: Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Redirect> {
    let mut event = event_milik(user.id, id).await?;
    laravel::model::update!(event { status: GroupEventStatus::Completed }).await?;

    Ok(redirect!(show, id).with("status", "Kegiatan ditandai selesai."))
}

/// Pindahkan sisa dana kegiatan ke Uang Saku sebagai transfer (bukan pengeluaran).
pub async fn pindah_sisa(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<PindahSisa>,
) -> laravel::Result<Redirect> {
    let _event = event_milik(user.id, id).await?;
    let sisa = kegiatan::sisa(user.id, id).await?.max(0);
    let saldo_dana = buku::saldo_kind(user.id, WalletKind::DanaKelompok).await?;
    let batas = sisa.min(saldo_dana.max(0));

    if form.amount > batas {
        let mut errors = laravel::validation::InvalidInput::new();
        errors.add(
            "amount",
            format!(
                "Maksimal yang bisa dipindah {}.",
                crate::services::format::rupiah(batas)
            ),
        );
        return Err(errors.into());
    }

    let dana = dukungan::dompet_kind(user.id, WalletKind::DanaKelompok).await?;
    let saku = dukungan::dompet_kind(user.id, WalletKind::UangSaku).await?;

    db::transaction(async |_| {
        create!(Transaction {
            user_id: user.id,
            kind: TransactionKind::Transfer,
            name: "Pindah sisa dana kegiatan ke Uang Saku",
            amount: form.amount,
            transaction_date: waktu::hari_ini(),
            category_id: None,
            source_wallet_id: Some(dana.id),
            destination_wallet_id: Some(saku.id),
            group_event_id: Some(id),
            note: Some("Sisa dana kegiatan".to_owned()),
            deleted_at: Option::<laravel::time::Timestamp>::None,
        })
        .await?;

        buku::pastikan_saldo_aman(user.id).await
    })
    .await?;

    Ok(redirect!(show, id).with("status", "Sisa dana kegiatan dipindahkan ke Uang Saku."))
}

async fn event_milik(user_id: u64, id: u64) -> laravel::Result<GroupEvent> {
    let event = GroupEvent::query()
        .filter(GroupEvent::id.eq(id) & GroupEvent::user_id.eq(user_id))
        .first()
        .await?;

    match event {
        Some(event) => Ok(event),
        None => Err(laravel::abort(404)),
    }
}
