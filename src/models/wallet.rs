use laravel::prelude::*;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// Jenis dompet yang dimiliki setiap pengguna.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum WalletKind {
    UangSaku,
    DanaKelompok,
    Tabungan,
    Investasi,
}

impl WalletKind {
    /// Urutan tampilan dompet di dashboard.
    pub const SEMUA: [WalletKind; 4] = [
        WalletKind::UangSaku,
        WalletKind::DanaKelompok,
        WalletKind::Tabungan,
        WalletKind::Investasi,
    ];

    pub fn label(self) -> &'static str {
        match self {
            WalletKind::UangSaku => "Uang Saku",
            WalletKind::DanaKelompok => "Dana Kelompok",
            WalletKind::Tabungan => "Tabungan",
            WalletKind::Investasi => "Investasi",
        }
    }

    /// Kunci teks yang disimpan di kolom `kind`.
    pub fn kunci(self) -> &'static str {
        match self {
            WalletKind::UangSaku => "uang_saku",
            WalletKind::DanaKelompok => "dana_kelompok",
            WalletKind::Tabungan => "tabungan",
            WalletKind::Investasi => "investasi",
        }
    }
}

#[model]
pub struct Wallet {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub kind: WalletKind,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
