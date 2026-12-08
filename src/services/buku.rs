use std::collections::HashMap;

use laravel::db;
use laravel::model::create;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{
    Budget, Category, InvestmentTransaction, SavingsGoal, SavingsKind, SavingsTransaction,
    Transaction, TransactionKind, Wallet, WalletKind, label_grup,
};
use crate::services::waktu;

/// Saldo satu dompet, dihitung dari ledger (tidak disimpan di database).
#[derive(Serialize)]
pub struct SaldoDompet {
    pub wallet_id: u64,
    pub nama: String,
    pub kind: String,
    pub saldo: i64,
}

/// Satu baris status anggaran per kelompok.
#[derive(Serialize)]
pub struct BarisAnggaran {
    pub grup: String,
    pub label: String,
    pub anggaran: i64,
    pub realisasi: i64,
    pub sisa: i64,
    pub persen: i64,
    pub status: String,
}

#[derive(Serialize)]
pub struct RingkasanBulan {
    pub total_masuk: i64,
    pub total_keluar: i64,
    pub selisih: i64,
}

fn urutan_kind(kind: WalletKind) -> usize {
    WalletKind::SEMUA
        .iter()
        .position(|k| *k == kind)
        .unwrap_or(99)
}

/// Saldo keempat dompet pengguna, urut Uang Saku, Dana Kelompok, Tabungan, Investasi.
pub async fn saldo_dompet(user_id: u64) -> laravel::Result<Vec<SaldoDompet>> {
    let mut wallets = Wallet::query()
        .filter(Wallet::user_id.eq(user_id))
        .get()
        .await?;

    wallets.sort_by_key(|w| urutan_kind(w.kind));

    let transaksi = Transaction::query()
        .filter(Transaction::user_id.eq(user_id) & Transaction::active())
        .get()
        .await?;

    let mut saldo: HashMap<u64, i64> = wallets.iter().map(|w| (w.id, 0)).collect();

    for t in &transaksi {
        match t.kind {
            TransactionKind::Income => {
                if let Some(tujuan) = t.destination_wallet_id {
                    *saldo.entry(tujuan).or_insert(0) += t.amount;
                }
            }
            TransactionKind::Expense => {
                if let Some(sumber) = t.source_wallet_id {
                    *saldo.entry(sumber).or_insert(0) -= t.amount;
                }
            }
            TransactionKind::Transfer => {
                if let Some(sumber) = t.source_wallet_id {
                    *saldo.entry(sumber).or_insert(0) -= t.amount;
                }
                if let Some(tujuan) = t.destination_wallet_id {
                    *saldo.entry(tujuan).or_insert(0) += t.amount;
                }
            }
        }
    }

    Ok(wallets
        .into_iter()
        .map(|w| SaldoDompet {
            wallet_id: w.id,
            nama: w.name.clone(),
            kind: w.kind.kunci().to_owned(),
            saldo: *saldo.get(&w.id).unwrap_or(&0),
        })
        .collect())
}

/// Saldo satu jenis dompet (misalnya Tabungan) tanpa memuat semuanya.
pub async fn saldo_kind(user_id: u64, kind: WalletKind) -> laravel::Result<i64> {
    Ok(saldo_dompet(user_id)
        .await?
        .into_iter()
        .find(|d| d.kind == kind.kunci())
        .map(|d| d.saldo)
        .unwrap_or(0))
}

pub async fn transaksi_bulan(
    user_id: u64,
    tahun: i32,
    bulan: i32,
) -> laravel::Result<Vec<Transaction>> {
    let awal = waktu::awal_bulan(tahun, bulan);
    let akhir = waktu::akhir_bulan(tahun, bulan);

    Transaction::query()
        .filter(
            Transaction::user_id.eq(user_id)
                & Transaction::active()
                & Transaction::transaction_date.between(awal, akhir),
        )
        .with((
            Transaction::category,
            Transaction::source_wallet,
            Transaction::destination_wallet,
        ))
        .order_by(Transaction::transaction_date.desc())
        .order_by(Transaction::id.desc())
        .get()
        .await
}

pub fn ringkasan(transaksi: &[Transaction]) -> RingkasanBulan {
    let mut total_masuk = 0;
    let mut total_keluar = 0;

    for t in transaksi {
        match t.kind {
            TransactionKind::Income => total_masuk += t.amount,
            TransactionKind::Expense => total_keluar += t.amount,
            TransactionKind::Transfer => {}
        }
    }

    RingkasanBulan {
        total_masuk,
        total_keluar,
        selisih: total_masuk - total_keluar,
    }
}

/// Realisasi anggaran per kelompok pada satu bulan.
pub async fn anggaran_bulan(
    user_id: u64,
    tahun: i32,
    bulan: i32,
) -> laravel::Result<Vec<BarisAnggaran>> {
    let budgets = Budget::query()
        .filter(
            Budget::user_id.eq(user_id) & Budget::year.eq(tahun) & Budget::month.eq(bulan),
        )
        .order_by(Budget::id)
        .get()
        .await?;

    let transaksi = transaksi_bulan(user_id, tahun, bulan).await?;
    let mut realisasi: HashMap<String, i64> = HashMap::new();

    for t in &transaksi {
        if t.kind != TransactionKind::Expense {
            continue;
        }

        // Transaksi pengeluaran selalu punya kategori dan dompet sumber.
        if let Some(kategori) = t.category.as_ref() {
            if let Some(grup) = kategori.budget_group.as_ref() {
                *realisasi.entry(grup.clone()).or_insert(0) += t.amount;
            }
        }
    }

    Ok(budgets
        .iter()
        .map(|b| {
            let terpakai = *realisasi.get(&b.budget_group).unwrap_or(&0);
            let persen = if b.amount > 0 {
                (terpakai as f64 / b.amount as f64 * 100.0).round() as i64
            } else {
                0
            };
            let status = if terpakai > b.amount {
                "lewat"
            } else if persen >= 80 {
                "peringatan"
            } else {
                "aman"
            };

            BarisAnggaran {
                grup: b.budget_group.clone(),
                label: label_grup(&b.budget_group).to_owned(),
                anggaran: b.amount,
                realisasi: terpakai,
                sisa: b.amount - terpakai,
                persen,
                status: status.to_owned(),
            }
        })
        .collect())
}

/// Total pengeluaran per kategori pada satu bulan.
pub async fn pengeluaran_per_kategori(
    user_id: u64,
    tahun: i32,
    bulan: i32,
) -> laravel::Result<Vec<(String, i64)>> {
    let transaksi = transaksi_bulan(user_id, tahun, bulan).await?;
    let mut totals: HashMap<String, i64> = HashMap::new();

    for t in &transaksi {
        if t.kind != TransactionKind::Expense {
            continue;
        }

        let nama = t
            .category
            .as_ref()
            .map(|k| k.name.clone())
            .unwrap_or_else(|| "Tanpa kategori".to_owned());

        *totals.entry(nama).or_insert(0) += t.amount;
    }

    let mut hasil: Vec<(String, i64)> = totals.into_iter().collect();
    hasil.sort_by(|a, b| b.1.cmp(&a.1));
    Ok(hasil)
}

/// Pengeluaran dari dompet Dana Kelompok bulan ini, dirinci per kategori (netral).
pub async fn dana_kelompok_terpakai(
    user_id: u64,
    tahun: i32,
    bulan: i32,
) -> laravel::Result<Vec<(String, i64)>> {
    let dompet_dana: Option<u64> = Wallet::query()
        .filter(
            Wallet::user_id.eq(user_id) & Wallet::kind.eq(WalletKind::DanaKelompok),
        )
        .value(Wallet::id)
        .await?;

    let Some(dompet_id) = dompet_dana else {
        return Ok(Vec::new());
    };

    let transaksi = transaksi_bulan(user_id, tahun, bulan).await?;
    let mut totals: HashMap<String, i64> = HashMap::new();

    for t in &transaksi {
        if t.kind != TransactionKind::Expense || t.source_wallet_id != Some(dompet_id) {
            continue;
        }

        let nama = t
            .category
            .as_ref()
            .map(|k| k.name.clone())
            .unwrap_or_else(|| "Tanpa kategori".to_owned());

        *totals.entry(nama).or_insert(0) += t.amount;
    }

    let mut hasil: Vec<(String, i64)> = totals.into_iter().collect();
    hasil.sort_by(|a, b| b.1.cmp(&a.1));
    Ok(hasil)
}

/// Rata-rata pengeluaran rokok per bulan (untuk grafik perkembangan).
pub async fn rokok_per_bulan(user_id: u64, jumlah_bulan: i64) -> laravel::Result<Vec<(String, i64)>> {
    let mut hasil = Vec::new();
    let (tahun_ini, bulan_ini) = (waktu::tahun_ini(), waktu::bulan_ini());

    for mundur in (0..jumlah_bulan).rev() {
        let (tahun, bulan) = bulan_mundur(tahun_ini, bulan_ini, mundur as i32);
        let transaksi = transaksi_bulan(user_id, tahun, bulan).await?;
        let total: i64 = transaksi
            .iter()
            .filter(|t| t.kind == TransactionKind::Expense)
            .filter(|t| {
                t.category
                    .as_ref()
                    .map(|k| k.budget_group.as_deref() == Some(crate::models::GRUP_ROKOK))
                    .unwrap_or(false)
            })
            .map(|t| t.amount)
            .sum();

        hasil.push((format!("{} {}", waktu::label_bulan(bulan), tahun), total));
    }

    Ok(hasil)
}

/// Total modal investasi dari ledger (bukan nilai terkini).
pub async fn modal_investasi(user_id: u64) -> laravel::Result<i64> {
    let nilai: Option<i64> = InvestmentTransaction::query()
        .filter(InvestmentTransaction::user_id.eq(user_id))
        .sum(InvestmentTransaction::amount)
        .await?;

    Ok(nilai.unwrap_or(0))
}

#[derive(Serialize)]
pub struct ProgresTabungan {
    pub goal_id: u64,
    pub nama: String,
    pub target: i64,
    pub terkumpul: i64,
    pub persen: i64,
    pub setoran_rata_rata: i64,
    pub estimasi_bulan: i64,
}

/// Progres tabungan untuk target aktif pertama.
pub async fn progres_tabungan(user_id: u64) -> laravel::Result<Option<ProgresTabungan>> {
    let goal: Option<SavingsGoal> = SavingsGoal::query()
        .filter(SavingsGoal::user_id.eq(user_id) & SavingsGoal::is_archived.eq(false))
        .order_by(SavingsGoal::id)
        .first()
        .await?;

    let Some(goal) = goal else {
        return Ok(None);
    };

    let catatan = SavingsTransaction::query()
        .filter(
            SavingsTransaction::user_id.eq(user_id)
                & SavingsTransaction::savings_goal_id.eq(goal.id),
        )
        .order_by(SavingsTransaction::transaction_date)
        .get()
        .await?;

    let mut terkumpul = 0_i64;
    for c in &catatan {
        match c.kind {
            SavingsKind::Deposit => terkumpul += c.amount,
            SavingsKind::Withdrawal => terkumpul -= c.amount,
        }
    }

    let persen = if goal.target_amount > 0 {
        (terkumpul as f64 / goal.target_amount as f64 * 100.0).round() as i64
    } else {
        0
    };

    let total_setoran: i64 = catatan
        .iter()
        .filter(|c| c.kind == SavingsKind::Deposit)
        .map(|c| c.amount)
        .sum();

    let jumlah_bulan_berjalan = catatan
        .first()
        .map(|c| {
            (waktu::tahun_ini() - i32::from(c.transaction_date.year())) * 12
                + (waktu::bulan_ini() - i32::from(c.transaction_date.month()))
                + 1
        })
        .unwrap_or(0)
        .max(1);

    let rata_rata = total_setoran / i64::from(jumlah_bulan_berjalan);

    let sisa = (goal.target_amount - terkumpul).max(0);
    let estimasi = if rata_rata > 0 {
        (sisa + rata_rata - 1) / rata_rata
    } else {
        0
    };

    Ok(Some(ProgresTabungan {
        goal_id: goal.id,
        nama: goal.name,
        target: goal.target_amount,
        terkumpul,
        persen,
        setoran_rata_rata: rata_rata,
        estimasi_bulan: estimasi,
    }))
}

/// Anggaran adalah rencana bulanan. Saat bulan baru pertama kali dibuka,
/// salin anggaran bulan terakhir yang punya data (maksimal 12 bulan ke belakang).
pub async fn pastikan_anggaran_bulan(user_id: u64, tahun: i32, bulan: i32) -> laravel::Result<()> {
    let jumlah = Budget::query()
        .filter(Budget::user_id.eq(user_id) & Budget::year.eq(tahun) & Budget::month.eq(bulan))
        .count()
        .await?;

    if jumlah > 0 {
        return Ok(());
    }

    let mut sumber = Vec::new();

    for mundur in 1..=12 {
        let (t, b) = bulan_mundur(tahun, bulan, mundur);
        let baris = Budget::query()
            .filter(Budget::user_id.eq(user_id) & Budget::year.eq(t) & Budget::month.eq(b))
            .get()
            .await?;

        if !baris.is_empty() {
            sumber = baris;
            break;
        }
    }

    if sumber.is_empty() {
        return Ok(());
    }

    db::transaction(async |_| {
        for baris in sumber {
            create!(Budget {
                user_id,
                budget_group: baris.budget_group.clone(),
                year: tahun,
                month: bulan,
                amount: baris.amount,
            })
            .await?;
        }

        Ok(())
    })
    .await
}

/// True bila uang saku bulan ini belum pernah dicatat.
pub async fn uang_saku_belum_dicatat(
    user_id: u64,
    tahun: i32,
    bulan: i32,
) -> laravel::Result<bool> {
    let kategori = Category::query()
        .filter(
            Category::user_id.eq(user_id)
                & Category::kind.eq(crate::models::CategoryKind::Income)
                & Category::name.eq("Uang saku bulanan"),
        )
        .value(Category::id)
        .await?;

    let Some(kategori_id) = kategori else {
        return Ok(false);
    };

    let awal = waktu::awal_bulan(tahun, bulan);
    let akhir = waktu::akhir_bulan(tahun, bulan);

    let ada = Transaction::query()
        .filter(
            Transaction::user_id.eq(user_id)
                & Transaction::active()
                & Transaction::category_id.eq(kategori_id)
                & Transaction::transaction_date.between(awal, akhir),
        )
        .exists()
        .await?;

    Ok(!ada)
}

/// Menolak perubahan yang membuat saldo dompet mana pun negatif.
pub async fn pastikan_saldo_aman(user_id: u64) -> laravel::Result<()> {
    let saldo = saldo_dompet(user_id).await?;

    if let Some(negatif) = saldo.iter().find(|d| d.saldo < 0) {
        invalid!("amount" => format!(
            "Saldo {} tidak boleh negatif ({}). Periksa kembali nominal atau dompetnya.",
            negatif.nama,
            crate::services::format::rupiah(negatif.saldo)
        ));
    }

    Ok(())
}

/// Bulan yang sudah lewat `mundur` bulan dari (tahun, bulan).
pub fn bulan_mundur(tahun: i32, bulan: i32, mundur: i32) -> (i32, i32) {
    let total = (tahun * 12 + (bulan - 1)) - mundur;
    (total.div_euclid(12), total.rem_euclid(12) + 1)
}

/// Label singkat dompet untuk daftar transaksi.
pub fn label_dompet(wallet: Option<&Wallet>) -> String {
    wallet
        .map(|w| w.kind.label().to_owned())
        .unwrap_or_else(|| "-".to_owned())
}

/// Nama kategori aman untuk ditampilkan.
pub fn nama_kategori(category: Option<&Category>) -> String {
    category
        .map(|k| k.name.clone())
        .unwrap_or_else(|| "-".to_owned())
}
