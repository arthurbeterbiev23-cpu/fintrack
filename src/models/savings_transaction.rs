use laravel::prelude::*;
use laravel::model::{BelongsTo, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::{SavingsGoal, Transaction, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SavingsKind {
    Deposit,
    Withdrawal,
}

/// Catatan setoran/penarikan yang selalu tertaut ke satu transaksi transfer.
#[model]
pub struct SavingsTransaction {
    pub id: u64,
    pub user_id: u64,
    pub savings_goal_id: u64,
    pub transaction_id: u64,
    pub kind: SavingsKind,
    pub amount: i64,
    pub transaction_date: Date,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub savings_goal: BelongsTo<SavingsGoal>,
    #[belongs_to]
    pub transaction: BelongsTo<Transaction>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}
