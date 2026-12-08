use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// Preferensi pengguna: tanggal uang saku masuk dan harga rokok default.
#[model]
pub struct UserSetting {
    pub id: u64,
    pub user_id: u64,
    #[default]
    pub allowance_day: i32,
    #[default]
    pub default_cigarette_price: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
