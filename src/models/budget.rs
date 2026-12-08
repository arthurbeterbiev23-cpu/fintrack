use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// Anggaran bulanan per kelompok anggaran (bukan transaksi).
#[model]
pub struct Budget {
    pub id: u64,
    pub user_id: u64,
    pub budget_group: String,
    pub year: i32,
    pub month: i32,
    pub amount: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
