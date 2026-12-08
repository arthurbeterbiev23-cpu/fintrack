use laravel::prelude::*;
use laravel::db::Condition;
use laravel::model::{BelongsTo, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Category, GroupEvent, User, Wallet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TransactionKind {
    Income,
    Expense,
    Transfer,
}

impl TransactionKind {
    pub fn label(self) -> &'static str {
        match self {
            TransactionKind::Income => "Pemasukan",
            TransactionKind::Expense => "Pengeluaran",
            TransactionKind::Transfer => "Transfer",
        }
    }

    pub fn kunci(self) -> &'static str {
        match self {
            TransactionKind::Income => "income",
            TransactionKind::Expense => "expense",
            TransactionKind::Transfer => "transfer",
        }
    }
}

/// Satu buku besar untuk semua pergerakan uang.
#[model]
pub struct Transaction {
    pub id: u64,
    pub user_id: u64,
    #[column("type")]
    pub kind: TransactionKind,
    pub name: String,
    pub amount: i64,
    pub transaction_date: Date,
    pub category_id: Option<u64>,
    pub source_wallet_id: Option<u64>,
    pub destination_wallet_id: Option<u64>,
    pub group_event_id: Option<u64>,
    pub note: Option<String>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
    #[belongs_to]
    pub source_wallet: BelongsTo<Option<Wallet>>,
    #[belongs_to]
    pub destination_wallet: BelongsTo<Option<Wallet>>,
    #[belongs_to]
    pub group_event: BelongsTo<Option<GroupEvent>>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Transaction {
    /// Hanya transaksi yang belum di-soft-delete.
    pub fn active() -> Condition {
        Transaction::deleted_at.is_null()
    }
}
