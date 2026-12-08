use laravel::db;
use laravel::model::create;

use crate::models::{
    Budget, Category, CategoryKind, GRUP_DANA_CADANGAN, GRUP_JAJAN, GRUP_KUMPUL, GRUP_ROKOK,
    SavingsGoal, User, UserSetting, Wallet, WalletKind,
};
use crate::services::waktu;

/// Membuat seluruh data awal satu akun baru dalam satu database transaction:
/// 4 dompet, 10 kategori, 4 anggaran bulan berjalan, target Dana darurat,
/// dan pengaturan pengguna. Tidak membuat transaksi palsu.
pub async fn setup_akun_baru(user: &User) -> laravel::Result<()> {
    db::transaction(async |_| {
        for (kind, nama) in [
            (WalletKind::UangSaku, "Uang Saku"),
            (WalletKind::DanaKelompok, "Dana Kelompok"),
            (WalletKind::Tabungan, "Tabungan"),
            (WalletKind::Investasi, "Investasi"),
        ] {
            create!(Wallet {
                user_id: user.id,
                name: nama,
                kind,
            })
            .await?;
        }

        // Tiga kategori pemasukan.
        for nama in [
            "Uang saku bulanan",
            "Uang tambahan kelompok",
            "Pemasukan lainnya",
        ] {
            create!(Category {
                user_id: user.id,
                name: nama,
                kind: CategoryKind::Income,
                budget_group: None,
            })
            .await?;
        }

        // Tujuh kategori pengeluaran beserta kelompok anggarannya.
        for (nama, grup) in [
            ("Rokok", GRUP_ROKOK),
            ("Jajan", GRUP_JAJAN),
            ("Kumpul kelompok", GRUP_KUMPUL),
            ("Transportasi", GRUP_DANA_CADANGAN),
            ("Kebutuhan kuliah", GRUP_DANA_CADANGAN),
            ("Kebutuhan pribadi", GRUP_DANA_CADANGAN),
            ("Lain-lain", GRUP_DANA_CADANGAN),
        ] {
            create!(Category {
                user_id: user.id,
                name: nama,
                kind: CategoryKind::Expense,
                budget_group: Some(grup.to_owned()),
            })
            .await?;
        }

        // Anggaran bulan berjalan sesuai kondisi awal pengguna (A3).
        let tahun = waktu::tahun_ini();
        let bulan = waktu::bulan_ini();

        for (grup, nominal) in [
            (GRUP_ROKOK, 160_000_i64),
            (GRUP_JAJAN, 175_000),
            (GRUP_KUMPUL, 150_000),
            (GRUP_DANA_CADANGAN, 15_000),
        ] {
            create!(Budget {
                user_id: user.id,
                budget_group: grup.to_owned(),
                year: tahun,
                month: bulan,
                amount: nominal,
            })
            .await?;
        }

        create!(SavingsGoal {
            user_id: user.id,
            name: "Dana darurat",
            target_amount: 400_000_i64,
        })
        .await?;

        create!(UserSetting {
            user_id: user.id,
            allowance_day: 1,
            default_cigarette_price: 36_000_i64,
        })
        .await?;

        Ok(())
    })
    .await
}
