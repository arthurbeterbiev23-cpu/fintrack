use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// Target tabungan. Progres dihitung dari transaksi ledger, bukan saldo kedua.
#[model]
pub struct SavingsGoal {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub target_amount: i64,
    #[default]
    pub is_archived: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
