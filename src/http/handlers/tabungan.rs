use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::view::View;

use crate::http::handlers::dukungan;
use crate::models::{
    SavingsGoal, SavingsKind, SavingsTransaction, Transaction, TransactionKind, User, WalletKind,
};
use crate::services::{buku, waktu};

#[laravel::input]
#[validate(authenticated, form = "target")]
pub struct TargetBaru {
    #[validate(
        required.message("Nama target wajib diisi."),
        max_length(255).message("Nama paling panjang 255 karakter.")
    )]
    name: String,
    #[validate(
        required.message("Nominal target wajib diisi."),
        min_value(1).message("Target harus lebih dari nol.")
    )]
    target_amount: i64,
}

#[laravel::input]
#[validate(authenticated, form = "setoran")]
pub struct SimpanSetoran {
    #[validate(required.message("Target wajib dipilih."))]
    savings_goal_id: u64,
    #[validate(
        required.message("Nominal wajib diisi."),
        min_value(1).message("Nominal harus lebih dari nol.")
    )]
    amount: i64,
    #[validate(required.message("Tanggal wajib diisi."))]
    transaction_date: Date,
    #[validate(max_length(255).message("Catatan paling panjang 255 karakter."))]
    note: Option<String>,
}

#[laravel::input]
#[validate(authenticated, form = "ubah-setoran")]
pub struct UbahSetoran {
    #[validate(
        required.message("Nominal wajib diisi."),
        min_value(1).message("Nominal harus lebih dari nol.")
    )]
    amount: i64,
    #[validate(required.message("Tanggal wajib diisi."))]
    transaction_date: Date,
}

#[laravel::query]
pub struct Filter {
    pub sumber: Option<String>,
}

pub async fn index(
    user: Authenticated<User>,
    Query(filter): Query<Filter>,
) -> laravel::Result<View> {
    let goals = SavingsGoal::query()
        .filter(SavingsGoal::user_id.eq(user.id) & SavingsGoal::is_archived.eq(false))
        .order_by(SavingsGoal::id)
        .get()
        .await?;

    let progres = buku::progres_tabungan(user.id).await?;

    let mut riwayat = SavingsTransaction::query()
        .filter(SavingsTransaction::user_id.eq(user.id))
        .with((SavingsTransaction::savings_goal, SavingsTransaction::transaction))
        .order_by(SavingsTransaction::transaction_date.desc())
        .order_by(SavingsTransaction::id.desc())
        .get()
        .await?;

    if let Some(sumber) = filter.sumber.as_deref() {
        if sumber == "deposit" {
            riwayat.retain(|r| r.kind == SavingsKind::Deposit);
        } else if sumber == "withdrawal" {
            riwayat.retain(|r| r.kind == SavingsKind::Withdrawal);
        }
    }

    let saldo_tabungan = buku::saldo_kind(user.id, WalletKind::Tabungan).await?;

    Ok(view(
        "tabungan.index",
        data! {
            halaman => "tabungan",
            pengguna => &*user,
            goals,
            progres,
            riwayat,
            saldo_tabungan,
            hari_ini => waktu::hari_ini(),
            sumber => filter.sumber.unwrap_or_default(),
        },
    ))
}

pub async fn store_target(
    user: Authenticated<User>,
    Valid(form): Valid<TargetBaru>,
) -> laravel::Result<Redirect> {
    create!(SavingsGoal {
        user_id: user.id,
        name: &form.name,
        target_amount: form.target_amount,
    })
    .await?;

    Ok(redirect!(index).with("status", "Target tabungan dibuat."))
}

/// Setoran = transfer Uang Saku → Tabungan + catatan setoran, dalam satu transaction.
pub async fn deposit(
    user: Authenticated<User>,
    Valid(form): Valid<SimpanSetoran>,
) -> laravel::Result<Redirect> {
    let goal = target_milik(user.id, form.savings_goal_id).await?;
    let saku = dukungan::dompet_kind(user.id, WalletKind::UangSaku).await?;
    let tabungan = dukungan::dompet_kind(user.id, WalletKind::Tabungan).await?;

    db::transaction(async |_| {
        let transfer = create!(Transaction {
            user_id: user.id,
            kind: TransactionKind::Transfer,
            name: format!("Setoran tabungan: {}", goal.name),
            amount: form.amount,
            transaction_date: form.transaction_date,
            category_id: None,
            source_wallet_id: Some(saku.id),
            destination_wallet_id: Some(tabungan.id),
            group_event_id: None,
            note: form.note.clone(),
            deleted_at: Option::<laravel::time::Timestamp>::None,
        })
        .await?;

        create!(SavingsTransaction {
            user_id: user.id,
            savings_goal_id: goal.id,
            transaction_id: transfer.id,
            kind: SavingsKind::Deposit,
            amount: form.amount,
            transaction_date: form.transaction_date,
        })
        .await?;

        buku::pastikan_saldo_aman(user.id).await
    })
    .await?;

    Ok(redirect!(index).with("status", "Setoran tabungan tersimpan."))
}

/// Penarikan = transfer Tabungan → Uang Saku + catatan penarikan.
pub async fn withdraw(
    user: Authenticated<User>,
    Valid(form): Valid<SimpanSetoran>,
) -> laravel::Result<Redirect> {
    let goal = target_milik(user.id, form.savings_goal_id).await?;
    let saku = dukungan::dompet_kind(user.id, WalletKind::UangSaku).await?;
    let tabungan = dukungan::dompet_kind(user.id, WalletKind::Tabungan).await?;

    db::transaction(async |_| {
        let transfer = create!(Transaction {
            user_id: user.id,
            kind: TransactionKind::Transfer,
            name: format!("Penarikan tabungan: {}", goal.name),
            amount: form.amount,
            transaction_date: form.transaction_date,
            category_id: None,
            source_wallet_id: Some(tabungan.id),
            destination_wallet_id: Some(saku.id),
            group_event_id: None,
            note: form.note.clone(),
            deleted_at: Option::<laravel::time::Timestamp>::None,
        })
        .await?;

        create!(SavingsTransaction {
            user_id: user.id,
            savings_goal_id: goal.id,
            transaction_id: transfer.id,
            kind: SavingsKind::Withdrawal,
            amount: form.amount,
            transaction_date: form.transaction_date,
        })
        .await?;

        buku::pastikan_saldo_aman(user.id).await
    })
    .await?;

    Ok(redirect!(index).with("status", "Penarikan tabungan tersimpan."))
}

pub async fn update_setoran(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<UbahSetoran>,
) -> laravel::Result<Redirect> {
    let mut catatan = catatan_milik(user.id, id).await?;
    let mut transfer = Transaction::find_or_fail(catatan.transaction_id).await?;

    if transfer.user_id != user.id {
        return Err(laravel::abort(404));
    }

    db::transaction(async |_| {
        laravel::model::update!(transfer {
            amount: form.amount,
            transaction_date: form.transaction_date,
        })
        .await?;

        laravel::model::update!(catatan {
            amount: form.amount,
            transaction_date: form.transaction_date,
        })
        .await?;

        buku::pastikan_saldo_aman(user.id).await
    })
    .await?;

    Ok(redirect!(index).with("status", "Catatan tabungan diperbarui."))
}

pub async fn destroy_setoran(
    user: Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Redirect> {
    let catatan = catatan_milik(user.id, id).await?;
    let mut transfer = Transaction::find_or_fail(catatan.transaction_id).await?;

    if transfer.user_id != user.id {
        return Err(laravel::abort(404));
    }

    db::transaction(async |_| {
        laravel::model::update!(transfer {
            deleted_at: Some(laravel::now().timestamp()),
        })
        .await?;

        catatan.delete().await?;

        buku::pastikan_saldo_aman(user.id).await
    })
    .await?;

    Ok(redirect!(index).with("status", "Catatan tabungan dihapus."))
}

async fn target_milik(user_id: u64, id: u64) -> laravel::Result<SavingsGoal> {
    let goal = SavingsGoal::query()
        .filter(SavingsGoal::id.eq(id) & SavingsGoal::user_id.eq(user_id))
        .first()
        .await?;

    match goal {
        Some(goal) => Ok(goal),
        None => Err(laravel::abort(404)),
    }
}

async fn catatan_milik(user_id: u64, id: u64) -> laravel::Result<SavingsTransaction> {
    let catatan = SavingsTransaction::query()
        .filter(SavingsTransaction::id.eq(id) & SavingsTransaction::user_id.eq(user_id))
        .first()
        .await?;

    match catatan {
        Some(catatan) => Ok(catatan),
        None => Err(laravel::abort(404)),
    }
}
