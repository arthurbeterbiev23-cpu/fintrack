use laravel::prelude::*;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CategoryKind {
    Income,
    Expense,
}

impl CategoryKind {
    pub fn label(self) -> &'static str {
        match self {
            CategoryKind::Income => "Pemasukan",
            CategoryKind::Expense => "Pengeluaran",
        }
    }
}

/// Kelompok anggaran bawaan. Dana cadangan menampung beberapa kategori sekaligus.
pub const GRUP_ROKOK: &str = "rokok";
pub const GRUP_JAJAN: &str = "jajan";
pub const GRUP_KUMPUL: &str = "kumpul_kelompok";
pub const GRUP_DANA_CADANGAN: &str = "dana_cadangan";

pub fn label_grup(grup: &str) -> &'static str {
    match grup {
        GRUP_ROKOK => "Rokok",
        GRUP_JAJAN => "Jajan",
        GRUP_KUMPUL => "Kumpul kelompok",
        GRUP_DANA_CADANGAN => "Dana cadangan",
        _ => "Lainnya",
    }
}

#[model]
pub struct Category {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub kind: CategoryKind,
    pub budget_group: Option<String>,
    #[default]
    pub is_archived: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
