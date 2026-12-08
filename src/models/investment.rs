use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// Produk reksadana yang dicatat manual. Nilai terkini juga diisi manual.
#[model]
pub struct Investment {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub manager: String,
    pub investment_type: String,
    pub current_value: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
