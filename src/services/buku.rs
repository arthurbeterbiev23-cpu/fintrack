use std::collections::HashMap;

use laravel::db;
use laravel::model::create;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{
    Budget, Category, InvestmentTransaction, Transaction, TransactionKind, Wallet, WalletKind,
    label_grup,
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

/// Kategori ringkas untuk daftar transaksi di view.
#[derive(Serialize, Clone)]
pub struct KategoriRingkas {
    pub name: String,
}

/// Dompet ringkas untuk daftar transaksi di view.
#[derive(Serialize, Clone)]
pub struct DompetRingkas {
    pub kind: String,
}

/// Satu transaksi beserta kategori dan dompetnya, hasil satu query JOIN.
/// Dipakai untuk semua perhitungan dashboard/laporan tanpa query ulang.
#[derive(Serialize, Clone)]
pub struct TransaksiRingkas {
    pub id: u64,
    pub kind: String,
    pub name: String,
    pub amount: i64,
    pub transaction_date: Date,
    pub category: Option<KategoriRingkas>,
    pub source_wallet: Option<DompetRingkas>,
    pub destination_wallet: Option<DompetRingkas>,
    #[serde(skip)]
    pub budget_group: Option<String>,
}

#[derive(db::FromRow)]
struct BarisTransaksi {
    id: i64,
    kind: String,
    name: String,
    amount: i64,
    transaction_date: Date,
    category_name: Option<String>,
    budget_group: Option<String>,
    source_kind: Option<String>,
    destination_kind: Option<String>,
}

fn urutan_kunci(kind: &str) -> usize {
    WalletKind::SEMUA
        .iter()
        .position(|k| k.kunci() == kind)
        .unwrap_or(99)
}

fn tahun_bulan(tanggal: Date) -> (i32, i32) {
    (i32::from(tanggal.year()), i32::from(tanggal.month()))
}

/// Satu query JOIN untuk semua transaksi aktif dalam rentang tanggal.
/// Kategori dan kedua dompet dibaca lewat LEFT JOIN, jadi tidak ada N+1.
pub async fn snapshot_transaksi(
    user_id: u64,
    awal: Date,
    akhir: Date,
) -> laravel::Result<Vec<TransaksiRingkas>> {
    let uid = user_id as i64;

    let baris = db::query!(
        "SELECT t.id, t.type AS kind, t.name, t.amount, t.transaction_date, \
                c.name AS category_name, c.budget_group, \
                sw.kind AS source_kind, dw.kind AS destination_kind \
         FROM transactions t \
         LEFT JOIN categories c ON c.id = t.category_id \
         LEFT JOIN wallets sw ON sw.id = t.source_wallet_id \
         LEFT JOIN wallets dw ON dw.id = t.destination_wallet_id \
         WHERE t.user_id = {uid} AND t.deleted_at IS NULL \
           AND t.transaction_date BETWEEN {awal} AND {akhir} \
         ORDER BY t.transaction_date DESC, t.id DESC"
    )
    .select_as::<BarisTransaksi>()
    .await?;

    Ok(baris
        .into_iter()
        .map(|b| TransaksiRingkas {
            id: b.id as u64,
            kind: b.kind,
            name: b.name,
            amount: b.amount,
            transaction_date: b.transaction_date,
            category: b.category_name.map(|name| KategoriRingkas { name }),
            source_wallet: b.source_kind.map(|kind| DompetRingkas { kind }),
            destination_wallet: b.destination_kind.map(|kind| DompetRingkas { kind }),
            budget_group: b.budget_group,
        })
        .collect())
}

/// Transaksi milik satu bulan dari snapshot yang sudah dimuat.
pub fn bulan_dari<'a>(
    transaksi: &'a [TransaksiRingkas],
    tahun: i32,
    bulan: i32,
) -> impl Iterator<Item = &'a TransaksiRingkas> {
    transaksi
        .iter()
        .filter(move |t| tahun_bulan(t.transaction_date) == (tahun, bulan))
}

/// Saldo keempat dompet pengguna dalam satu query agregasi.
pub async fn saldo_dompet(user_id: u64) -> laravel::Result<Vec<SaldoDompet>> {
    let uid = user_id as i64;

    #[derive(db::FromRow)]
    struct BarisSaldo {
        wallet_id: i64,
        name: String,
        kind: String,
        saldo: i64,
    }

    let baris = db::query!(
        "SELECT w.id AS wallet_id, w.name, w.kind, \
                (COALESCE(SUM(CASE WHEN t.type = 'income' AND t.destination_wallet_id = w.id THEN t.amount ELSE 0 END), 0) \
               + COALESCE(SUM(CASE WHEN t.type = 'expense' AND t.source_wallet_id = w.id THEN -t.amount ELSE 0 END), 0) \
               + COALESCE(SUM(CASE WHEN t.type = 'transfer' AND t.destination_wallet_id = w.id THEN t.amount ELSE 0 END), 0) \
               + COALESCE(SUM(CASE WHEN t.type = 'transfer' AND t.source_wallet_id = w.id THEN -t.amount ELSE 0 END), 0))::bigint AS saldo \
         FROM wallets w \
         LEFT JOIN transactions t ON t.user_id = w.user_id AND t.deleted_at IS NULL \
              AND (t.source_wallet_id = w.id OR t.destination_wallet_id = w.id) \
         WHERE w.user_id = {uid} \
         GROUP BY w.id, w.name, w.kind"
    )
    .select_as::<BarisSaldo>()
    .await?;

    let mut hasil: Vec<SaldoDompet> = baris
        .into_iter()
        .map(|b| SaldoDompet {
            wallet_id: b.wallet_id as u64,
            nama: b.name,
            kind: b.kind,
            saldo: b.saldo,
        })
        .collect();

    hasil.sort_by_key(|d| urutan_kunci(&d.kind));
    Ok(hasil)
}

/// Saldo satu jenis dompet tanpa memuat dompet lain.
pub async fn saldo_kind(user_id: u64, kind: WalletKind) -> laravel::Result<i64> {
    let uid = user_id as i64;
    let kunci = kind.kunci();

    let saldo: Option<i64> = db::query!(
        "SELECT (COALESCE(SUM(CASE WHEN t.type = 'income' AND t.destination_wallet_id = w.id THEN t.amount ELSE 0 END), 0) \
               + COALESCE(SUM(CASE WHEN t.type = 'expense' AND t.source_wallet_id = w.id THEN -t.amount ELSE 0 END), 0) \
               + COALESCE(SUM(CASE WHEN t.type = 'transfer' AND t.destination_wallet_id = w.id THEN t.amount ELSE 0 END), 0) \
               + COALESCE(SUM(CASE WHEN t.type = 'transfer' AND t.source_wallet_id = w.id THEN -t.amount ELSE 0 END), 0))::bigint AS saldo \
         FROM wallets w \
         LEFT JOIN transactions t ON t.user_id = w.user_id AND t.deleted_at IS NULL \
              AND (t.source_wallet_id = w.id OR t.destination_wallet_id = w.id) \
         WHERE w.user_id = {uid} AND w.kind = {kunci}"
    )
    .scalar()
    .await?;

    Ok(saldo.unwrap_or(0))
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

/// Ringkasan pemasukan/pengeluaran satu bulan dari snapshot di memori.
pub fn ringkasan_bulan(transaksi: &[TransaksiRingkas], tahun: i32, bulan: i32) -> RingkasanBulan {
    let mut total_masuk = 0;
    let mut total_keluar = 0;

    for t in bulan_dari(transaksi, tahun, bulan) {
        match t.kind.as_str() {
            "income" => total_masuk += t.amount,
            "expense" => total_keluar += t.amount,
            _ => {}
        }
    }

    RingkasanBulan {
        total_masuk,
        total_keluar,
        selisih: total_masuk - total_keluar,
    }
}

/// Ringkasan seluruh rentang snapshot (dipakai laporan).
pub fn ringkasan_rentang(transaksi: &[TransaksiRingkas]) -> RingkasanBulan {
    let mut total_masuk = 0;
    let mut total_keluar = 0;

    for t in transaksi {
        match t.kind.as_str() {
            "income" => total_masuk += t.amount,
            "expense" => total_keluar += t.amount,
            _ => {}
        }
    }

    RingkasanBulan {
        total_masuk,
        total_keluar,
        selisih: total_masuk - total_keluar,
    }
}

/// Realisasi anggaran satu bulan dari snapshot dan baris anggaran di memori.
/// `budgets` berisi pasangan (kelompok anggaran, nominal).
pub fn anggaran_dari(
    transaksi: &[TransaksiRingkas],
    budgets: &[(String, i64)],
    tahun: i32,
    bulan: i32,
) -> Vec<BarisAnggaran> {
    let mut realisasi: HashMap<&str, i64> = HashMap::new();

    for t in bulan_dari(transaksi, tahun, bulan) {
        if t.kind != "expense" {
            continue;
        }

        if let Some(grup) = t.budget_group.as_deref() {
            *realisasi.entry(grup).or_insert(0) += t.amount;
        }
    }

    budgets
        .iter()
        .map(|(grup, anggaran)| {
            let terpakai = *realisasi.get(grup.as_str()).unwrap_or(&0);
            let persen = if *anggaran > 0 {
                (terpakai as f64 / *anggaran as f64 * 100.0).round() as i64
            } else {
                0
            };
            let status = if terpakai > *anggaran {
                "lewat"
            } else if persen >= 80 {
                "peringatan"
            } else {
                "aman"
            };

            BarisAnggaran {
                grup: grup.clone(),
                label: label_grup(grup).to_owned(),
                anggaran: *anggaran,
                realisasi: terpakai,
                sisa: *anggaran - terpakai,
                persen,
                status: status.to_owned(),
            }
        })
        .collect()
}

fn kelompok_pengeluaran<'a>(
    transaksi: &'a [TransaksiRingkas],
    tahun: i32,
    bulan: i32,
    saring: impl Fn(&TransaksiRingkas) -> bool,
) -> Vec<(String, i64)> {
    let mut totals: HashMap<String, i64> = HashMap::new();

    for t in bulan_dari(transaksi, tahun, bulan) {
        if t.kind != "expense" || !saring(t) {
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
    hasil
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

    let transaksi = snapshot_transaksi(
        user_id,
        waktu::awal_bulan(tahun, bulan),
        waktu::akhir_bulan(tahun, bulan),
    )
    .await?;

    let daftar: Vec<(String, i64)> = budgets
        .into_iter()
        .map(|b| (b.budget_group, b.amount))
        .collect();

    Ok(anggaran_dari(&transaksi, &daftar, tahun, bulan))
}

/// Total pengeluaran per kategori pada satu bulan.
pub async fn pengeluaran_per_kategori(
    user_id: u64,
    tahun: i32,
    bulan: i32,
) -> laravel::Result<Vec<(String, i64)>> {
    let transaksi = snapshot_transaksi(
        user_id,
        waktu::awal_bulan(tahun, bulan),
        waktu::akhir_bulan(tahun, bulan),
    )
    .await?;

    Ok(per_kategori_bulan(&transaksi, tahun, bulan))
}

/// Pengeluaran per kategori satu bulan, dari snapshot di memori.
pub fn per_kategori_bulan(
    transaksi: &[TransaksiRingkas],
    tahun: i32,
    bulan: i32,
) -> Vec<(String, i64)> {
    kelompok_pengeluaran(transaksi, tahun, bulan, |_| true)
}

/// Pengeluaran per kategori untuk seluruh snapshot (laporan rentang).
pub fn per_kategori_rentang(transaksi: &[TransaksiRingkas]) -> Vec<(String, i64)> {
    let mut totals: HashMap<String, i64> = HashMap::new();

    for t in transaksi {
        if t.kind != "expense" {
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
    hasil
}

/// Pengeluaran dari dompet Dana Kelompok bulan ini, dirinci per kategori (netral).
pub async fn dana_kelompok_terpakai(
    user_id: u64,
    tahun: i32,
    bulan: i32,
) -> laravel::Result<Vec<(String, i64)>> {
    let transaksi = snapshot_transaksi(
        user_id,
        waktu::awal_bulan(tahun, bulan),
        waktu::akhir_bulan(tahun, bulan),
    )
    .await?;

    Ok(dana_kelompok_dari(&transaksi, tahun, bulan))
}

/// Pengeluaran Dana Kelompok satu bulan, dari snapshot di memori.
pub fn dana_kelompok_dari(
    transaksi: &[TransaksiRingkas],
    tahun: i32,
    bulan: i32,
) -> Vec<(String, i64)> {
    kelompok_pengeluaran(transaksi, tahun, bulan, |t| {
        t.source_wallet.as_ref().map(|w| w.kind.as_str()) == Some(WalletKind::DanaKelompok.kunci())
    })
}

/// Seri pemasukan/pengeluaran `jumlah_bulan` bulan terakhir dari snapshot.
pub fn seri_bulanan_dari(
    transaksi: &[TransaksiRingkas],
    tahun: i32,
    bulan: i32,
    jumlah_bulan: i32,
) -> (Vec<String>, Vec<i64>, Vec<i64>) {
    let mut peta: HashMap<(i32, i32), (i64, i64)> = HashMap::new();

    for t in transaksi {
        let entri = peta.entry(tahun_bulan(t.transaction_date)).or_insert((0, 0));
        match t.kind.as_str() {
            "income" => entri.0 += t.amount,
            "expense" => entri.1 += t.amount,
            _ => {}
        }
    }

    let mut label = Vec::new();
    let mut masuk = Vec::new();
    let mut keluar = Vec::new();

    for mundur in (0..jumlah_bulan.max(1)).rev() {
        let (t, b) = bulan_mundur(tahun, bulan, mundur);
        let (total_masuk, total_keluar) = *peta.get(&(t, b)).unwrap_or(&(0, 0));
        label.push(format!("{} {}", waktu::label_bulan(b), t));
        masuk.push(total_masuk);
        keluar.push(total_keluar);
    }

    (label, masuk, keluar)
}

/// Total pengeluaran rokok per bulan, satu query GROUP BY.
pub async fn rokok_per_bulan(user_id: u64, jumlah_bulan: i64) -> laravel::Result<Vec<(String, i64)>> {
    let uid = user_id as i64;
    let grup = crate::models::GRUP_ROKOK;
    let (tahun_ini, bulan_ini) = (waktu::tahun_ini(), waktu::bulan_ini());
    let (tahun_awal, bulan_awal) = bulan_mundur(
        tahun_ini,
        bulan_ini,
        (jumlah_bulan.max(1) - 1) as i32,
    );
    let awal = waktu::awal_bulan(tahun_awal, bulan_awal);
    let akhir = waktu::akhir_bulan(tahun_ini, bulan_ini);

    #[derive(db::FromRow)]
    struct BarisRokok {
        bulan: Date,
        total: i64,
    }

    let baris = db::query!(
        "SELECT date_trunc('month', t.transaction_date)::date AS bulan, SUM(t.amount)::bigint AS total \
         FROM transactions t \
         JOIN categories c ON c.id = t.category_id \
         WHERE t.user_id = {uid} AND t.deleted_at IS NULL AND t.type = 'expense' \
           AND c.budget_group = {grup} \
           AND t.transaction_date BETWEEN {awal} AND {akhir} \
         GROUP BY 1 ORDER BY 1"
    )
    .select_as::<BarisRokok>()
    .await?;

    let peta: HashMap<(i32, i32), i64> = baris
        .into_iter()
        .map(|b| (tahun_bulan(b.bulan), b.total))
        .collect();

    let mut hasil = Vec::new();
    for mundur in (0..jumlah_bulan.max(1)).rev() {
        let (tahun, bulan) = bulan_mundur(tahun_ini, bulan_ini, mundur as i32);
        let total = *peta.get(&(tahun, bulan)).unwrap_or(&0);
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

/// Progres tabungan untuk target aktif pertama, satu query agregasi.
pub async fn progres_tabungan(user_id: u64) -> laravel::Result<Option<ProgresTabungan>> {
    let uid = user_id as i64;

    #[derive(db::FromRow)]
    struct BarisGoal {
        goal_id: i64,
        name: String,
        target_amount: i64,
        total_setoran: i64,
        total_penarikan: i64,
        pertama: Option<Date>,
    }

    let baris = db::query!(
        "SELECT g.id AS goal_id, g.name, g.target_amount, \
                COALESCE(SUM(CASE WHEN s.kind = 'deposit' THEN s.amount ELSE 0 END), 0)::bigint AS total_setoran, \
                COALESCE(SUM(CASE WHEN s.kind = 'withdrawal' THEN s.amount ELSE 0 END), 0)::bigint AS total_penarikan, \
                MIN(s.transaction_date) AS pertama \
         FROM savings_goals g \
         LEFT JOIN savings_transactions s ON s.savings_goal_id = g.id AND s.user_id = g.user_id \
         WHERE g.user_id = {uid} AND g.is_archived = false \
         GROUP BY g.id, g.name, g.target_amount \
         ORDER BY g.id LIMIT 1"
    )
    .select_one_as::<BarisGoal>()
    .await?;

    let Some(goal) = baris else {
        return Ok(None);
    };

    let terkumpul = goal.total_setoran - goal.total_penarikan;

    let persen = if goal.target_amount > 0 {
        (terkumpul as f64 / goal.target_amount as f64 * 100.0).round() as i64
    } else {
        0
    };

    let jumlah_bulan_berjalan = goal
        .pertama
        .map(|tanggal| {
            (waktu::tahun_ini() - i32::from(tanggal.year())) * 12
                + (waktu::bulan_ini() - i32::from(tanggal.month()))
                + 1
        })
        .unwrap_or(0)
        .max(1);

    let rata_rata = goal.total_setoran / i64::from(jumlah_bulan_berjalan);

    let sisa = (goal.target_amount - terkumpul).max(0);
    let estimasi = if rata_rata > 0 {
        (sisa + rata_rata - 1) / rata_rata
    } else {
        0
    };

    Ok(Some(ProgresTabungan {
        goal_id: goal.goal_id as u64,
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

/// True bila uang saku bulan ini belum pernah dicatat, satu query EXISTS.
pub async fn uang_saku_belum_dicatat(
    user_id: u64,
    tahun: i32,
    bulan: i32,
) -> laravel::Result<bool> {
    let uid = user_id as i64;
    let awal = waktu::awal_bulan(tahun, bulan);
    let akhir = waktu::akhir_bulan(tahun, bulan);

    let ada: Option<bool> = db::query!(
        "SELECT EXISTS( \
            SELECT 1 FROM transactions t \
            JOIN categories c ON c.id = t.category_id \
            WHERE t.user_id = {uid} AND t.deleted_at IS NULL AND t.type = 'income' \
              AND c.name = 'Uang saku bulanan' AND c.kind = 'income' \
              AND t.transaction_date BETWEEN {awal} AND {akhir} \
         ) AS ada"
    )
    .scalar()
    .await?;

    Ok(!ada.unwrap_or(false))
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

/// Satu baris seri waktu lintas tabel (transaksi, tabungan, investasi).
#[derive(db::FromRow)]
pub struct BarisSeri {
    pub seri: String,
    pub bulan: Date,
    pub nilai1: i64,
    pub nilai2: i64,
}

/// Seri grafik laporan dari satu query: pemasukan/pengeluaran per bulan dalam
/// periode, setoran/penarikan tabungan, dan modal investasi per bulan.
pub async fn seri_waktu(user_id: u64, awal: Date, akhir: Date) -> laravel::Result<Vec<BarisSeri>> {
    let uid = user_id as i64;

    db::query!(
        "SELECT 'arus' AS seri, \
                date_trunc('month', t.transaction_date)::date AS bulan, \
                SUM(CASE WHEN t.type = 'income' THEN t.amount ELSE 0 END)::bigint AS nilai1, \
                SUM(CASE WHEN t.type = 'expense' THEN t.amount ELSE 0 END)::bigint AS nilai2 \
         FROM transactions t \
         WHERE t.user_id = {uid} AND t.deleted_at IS NULL \
           AND t.transaction_date BETWEEN {awal} AND {akhir} \
         GROUP BY 2 \
         UNION ALL \
         SELECT 'tabungan', \
                date_trunc('month', s.transaction_date)::date, \
                SUM(CASE WHEN s.kind = 'deposit' THEN s.amount ELSE 0 END)::bigint, \
                SUM(CASE WHEN s.kind = 'withdrawal' THEN s.amount ELSE 0 END)::bigint \
         FROM savings_transactions s \
         WHERE s.user_id = {uid} \
         GROUP BY 2 \
         UNION ALL \
         SELECT 'investasi', \
                date_trunc('month', i.purchase_date)::date, \
                SUM(i.amount)::bigint, \
                0::bigint \
         FROM investment_transactions i \
         WHERE i.user_id = {uid} \
         GROUP BY 2 \
         ORDER BY 1, 2"
    )
    .select_as::<BarisSeri>()
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use laravel::time::civil::date;

    fn trx(
        kind: &str,
        amount: i64,
        tanggal: Date,
        grup: Option<&str>,
        dompet: Option<&str>,
    ) -> TransaksiRingkas {
        TransaksiRingkas {
            id: 1,
            kind: kind.to_owned(),
            name: "contoh".to_owned(),
            amount,
            transaction_date: tanggal,
            category: Some(KategoriRingkas {
                name: "Jajan".to_owned(),
            }),
            source_wallet: dompet.map(|kind| DompetRingkas {
                kind: kind.to_owned(),
            }),
            destination_wallet: None,
            budget_group: grup.map(str::to_owned),
        }
    }

    #[test]
    fn ringkasan_bulan_menghitung_pemasukan_dan_pengeluaran() {
        let data = vec![
            trx("income", 400_000, date(2026, 12, 1), None, None),
            trx("expense", 30_000, date(2026, 12, 2), Some("jajan"), Some("uang_saku")),
            trx("transfer", 50_000, date(2026, 12, 3), None, Some("uang_saku")),
            trx("expense", 99_000, date(2026, 11, 30), Some("jajan"), Some("uang_saku")),
        ];

        let r = ringkasan_bulan(&data, 2026, 12);
        assert_eq!(r.total_masuk, 400_000);
        assert_eq!(r.total_keluar, 30_000);
        assert_eq!(r.selisih, 370_000);
    }

    #[test]
    fn anggaran_dari_menghitung_realisasi_per_kelompok() {
        let data = vec![
            trx("expense", 30_000, date(2026, 12, 2), Some("jajan"), Some("uang_saku")),
            trx("expense", 15_000, date(2026, 12, 4), Some("jajan"), Some("dana_kelompok")),
            trx("expense", 25_000, date(2026, 12, 5), Some("rokok"), Some("uang_saku")),
            trx("transfer", 50_000, date(2026, 12, 6), None, Some("uang_saku")),
        ];
        let budgets = vec![
            ("jajan".to_owned(), 100_000),
            ("rokok".to_owned(), 20_000),
        ];

        let hasil = anggaran_dari(&data, &budgets, 2026, 12);

        assert_eq!(hasil.len(), 2);
        assert_eq!(hasil[0].realisasi, 45_000);
        assert_eq!(hasil[0].sisa, 55_000);
        assert_eq!(hasil[1].status, "lewat");
    }

    #[test]
    fn dana_kelompok_hanya_menghitung_pengeluaran_dari_dompet_tersebut() {
        let data = vec![
            trx("expense", 15_000, date(2026, 12, 4), Some("jajan"), Some("dana_kelompok")),
            trx("expense", 20_000, date(2026, 12, 5), Some("rokok"), Some("uang_saku")),
        ];

        let hasil = kelompok_pengeluaran(&data, 2026, 12, |t| {
            t.source_wallet.as_ref().map(|w| w.kind.as_str()) == Some("dana_kelompok")
        });

        assert_eq!(hasil, vec![("Jajan".to_owned(), 15_000)]);
    }

    #[test]
    fn bulan_mundur_menyeberangi_tahun() {
        assert_eq!(bulan_mundur(2026, 2, 3), (2025, 11));
        assert_eq!(bulan_mundur(2026, 1, 0), (2026, 1));
    }
}
