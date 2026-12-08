use crate::models::{GroupEvent, Transaction, TransactionKind, WalletKind};

/// Uang tambahan yang diterima untuk satu kegiatan (pemasukan ke Dana Kelompok).
pub async fn uang_diterima(user_id: u64, event_id: u64) -> laravel::Result<i64> {
    let nilai: Option<i64> = Transaction::query()
        .filter(
            Transaction::user_id.eq(user_id)
                & Transaction::active()
                & Transaction::kind.eq(TransactionKind::Income)
                & Transaction::group_event_id.eq(event_id),
        )
        .sum(Transaction::amount)
        .await?;

    Ok(nilai.unwrap_or(0))
}

/// Pengeluaran kegiatan yang dibayar dari Dana Kelompok.
pub async fn terpakai_dana(user_id: u64, event_id: u64) -> laravel::Result<i64> {
    let dompet = crate::models::Wallet::query()
        .filter(
            crate::models::Wallet::user_id.eq(user_id)
                & crate::models::Wallet::kind.eq(WalletKind::DanaKelompok),
        )
        .value(crate::models::Wallet::id)
        .await?;

    let Some(dompet_id) = dompet else {
        return Ok(0);
    };

    let nilai: Option<i64> = Transaction::query()
        .filter(
            Transaction::user_id.eq(user_id)
                & Transaction::active()
                & Transaction::kind.eq(TransactionKind::Expense)
                & Transaction::group_event_id.eq(event_id)
                & Transaction::source_wallet_id.eq(dompet_id),
        )
        .sum(Transaction::amount)
        .await?;

    Ok(nilai.unwrap_or(0))
}

pub async fn sisa(user_id: u64, event_id: u64) -> laravel::Result<i64> {
    Ok(uang_diterima(user_id, event_id).await? - terpakai_dana(user_id, event_id).await?)
}

/// Baris kegiatan untuk halaman daftar.
#[derive(serde::Serialize)]
pub struct BarisKegiatan {
    pub id: u64,
    pub nama: String,
    pub tanggal: laravel::time::civil::Date,
    pub status: String,
    pub diterima: i64,
    pub terpakai: i64,
    pub sisa: i64,
    pub anggaran: i64,
    pub catatan: Option<String>,
}

pub async fn daftar(user_id: u64) -> laravel::Result<Vec<BarisKegiatan>> {
    let events = GroupEvent::query()
        .filter(GroupEvent::user_id.eq(user_id))
        .order_by(GroupEvent::event_date.desc())
        .get()
        .await?;

    let mut hasil = Vec::new();

    for event in events {
        let diterima = uang_diterima(user_id, event.id).await?;
        let terpakai = terpakai_dana(user_id, event.id).await?;

        hasil.push(BarisKegiatan {
            id: event.id,
            nama: event.name.clone(),
            tanggal: event.event_date,
            status: match event.status {
                crate::models::GroupEventStatus::Planned => "planned".to_owned(),
                crate::models::GroupEventStatus::Completed => "completed".to_owned(),
            },
            diterima,
            terpakai,
            sisa: diterima - terpakai,
            anggaran: event.budget_amount,
            catatan: crate::services::keamanan::buka(event.notes.clone()),
        });
    }

    Ok(hasil)
}
