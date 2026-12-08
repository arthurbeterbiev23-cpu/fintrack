use laravel::model::{BelongsTo, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Investment, Transaction, User};

/// Pembelian reksadana: selalu berupa transfer ke dompet Investasi.
#[model]
pub struct InvestmentTransaction {
    pub id: u64,
    pub user_id: u64,
    pub investment_id: u64,
    pub transaction_id: u64,
    pub amount: i64,
    pub purchase_date: Date,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub investment: BelongsTo<Investment>,
    #[belongs_to]
    pub transaction: BelongsTo<Transaction>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}
