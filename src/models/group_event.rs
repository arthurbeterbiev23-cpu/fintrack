use laravel::prelude::*;
use laravel::model::{BelongsTo, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum GroupEventStatus {
    Planned,
    Completed,
}

impl GroupEventStatus {
    pub fn label(self) -> &'static str {
        match self {
            GroupEventStatus::Planned => "Direncanakan",
            GroupEventStatus::Completed => "Selesai",
        }
    }
}

/// Kegiatan kumpul kelompok. Uang diterima dan pengeluaran dihitung dari ledger.
#[model]
pub struct GroupEvent {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub event_date: Date,
    pub budget_amount: i64,
    pub notes: Option<String>,
    #[default]
    pub status: GroupEventStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
