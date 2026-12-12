use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Budget, Transaction, TransactionKind, User};
use crate::services::{buku, format, waktu};

#[laravel::query]
pub struct Filter {
    pub mode: Option<String>,
    pub bulan: Option<i32>,
    pub tahun: Option<i32>,
    pub dari: Option<Date>,
    pub sampai: Option<Date>,
}

pub struct Periode {
    pub awal: Date,
    pub akhir: Date,
    pub label: String,
    pub mode: String,
}

pub fn periode(filter: &Filter) -> Periode {
    let mode = filter.mode.clone().unwrap_or_else(|| "bulan".to_owned());
    let tahun = filter.tahun.unwrap_or_else(waktu::tahun_ini).clamp(2000, 2100);
    let bulan = filter.bulan.unwrap_or_else(waktu::bulan_ini).clamp(1, 12);

    match mode.as_str() {
        "tahun" => Periode {
            awal: laravel::time::civil::date(tahun as i16, 1, 1),
            akhir: laravel::time::civil::date(tahun as i16, 12, 31),
            label: format!("Tahun {tahun}"),
            mode,
        },
        "rentang" => {
            let awal = filter.dari.unwrap_or_else(|| waktu::awal_bulan(tahun, bulan));
            let akhir = filter.sampai.unwrap_or_else(waktu::hari_ini);
            let (awal, akhir) = if awal <= akhir { (awal, akhir) } else { (akhir, awal) };

            Periode {
                awal,
                akhir,
                label: format!(
                    "{} – {}",
                    waktu::tanggal_singkat(awal),
                    waktu::tanggal_singkat(akhir)
                ),
                mode,
            }
        }
        _ => Periode {
            awal: waktu::awal_bulan(tahun, bulan),
            akhir: waktu::akhir_bulan(tahun, bulan),
            label: format!("{} {}", waktu::label_bulan(bulan), tahun),
            mode: "bulan".to_owned(),
        },
    }
}

async fn transaksi_periode(user_id: u64, periode: &Periode) -> laravel::Result<Vec<Transaction>> {
    Transaction::query()
        .filter(
            Transaction::user_id.eq(user_id)
                & Transaction::active()
                & Transaction::transaction_date.between(periode.awal, periode.akhir),
        )
        .with((
            Transaction::category,
            Transaction::source_wallet,
            Transaction::destination_wallet,
        ))
        .order_by(Transaction::transaction_date)
        .order_by(Transaction::id)
        .get()
        .await
}

#[derive(Serialize)]
pub struct SeriBulanan {
    pub label: Vec<String>,
    pub masuk: Vec<i64>,
    pub keluar: Vec<i64>,
}

#[derive(Serialize)]
pub struct KategoriSeri {
    pub label: Vec<String>,
    pub nilai: Vec<i64>,
}

pub async fn index(
    user: Authenticated<User>,
    Query(filter): Query<Filter>,
) -> laravel::Result<View> {
    let periode = periode(&filter);

    let (tahun_akhir, bulan_akhir) = (
        i32::from(periode.akhir.year()),
        i32::from(periode.akhir.month()),
    );
    let (tahun_awal, bulan_awal) = (
        i32::from(periode.awal.year()),
        i32::from(periode.awal.month()),
    );
    let total_bulan = (tahun_akhir - tahun_awal) * 12 + (bulan_akhir - bulan_awal) + 1;

    // Satu snapshot transaksi, anggaran bulan terakhir, dan semua seri grafik
    // dijalankan bersamaan; grafik memakai GROUP BY, bukan loop per bulan.
    let (transaksi, budgets, seri_rows) = tokio::join!(
        buku::snapshot_transaksi(user.id, periode.awal, periode.akhir),
        Budget::query()
            .filter(
                Budget::user_id.eq(user.id)
                    & Budget::year.eq(tahun_akhir)
                    & Budget::month.eq(bulan_akhir),
            )
            .order_by(Budget::id)
            .get(),
        buku::seri_waktu(user.id, periode.awal, periode.akhir),
    );

    let transaksi = transaksi?;
    let budgets = budgets?;
    let seri_rows = seri_rows?;

    let ringkasan = buku::ringkasan_rentang(&transaksi);
    let total_masuk = ringkasan.total_masuk;
    let total_keluar = ringkasan.total_keluar;
    let per_kategori = buku::per_kategori_rentang(&transaksi);

    let mut seri = SeriBulanan {
        label: Vec::new(),
        masuk: Vec::new(),
        keluar: Vec::new(),
    };

    if total_bulan <= 24 {
        let peta: std::collections::HashMap<(i32, i32), (i64, i64)> = seri_rows
            .iter()
            .filter(|b| b.seri == "arus")
            .map(|b| {
                (
                    (i32::from(b.bulan.year()), i32::from(b.bulan.month())),
                    (b.nilai1, b.nilai2),
                )
            })
            .collect();

        for i in 0..total_bulan {
            let (t, b) = buku::bulan_mundur(tahun_akhir, bulan_akhir, total_bulan - 1 - i);
            let (masuk, keluar) = *peta.get(&(t, b)).unwrap_or(&(0, 0));
            seri.label.push(format!("{} {}", waktu::label_bulan(b), t));
            seri.masuk.push(masuk);
            seri.keluar.push(keluar);
        }
    } else {
        seri.label.push(waktu::tanggal_singkat(periode.awal));
        seri.masuk.push(total_masuk);
        seri.keluar.push(total_keluar);
    }

    let aplikasi = Kurva {
        label: seri.label.clone(),
        nilai: {
            let mut kumulatif = 0;
            seri.masuk
                .iter()
                .zip(seri.keluar.iter())
                .map(|(masuk, keluar)| {
                    kumulatif += masuk - keluar;
                    kumulatif
                })
                .collect()
        },
    };

    let kategori_seri = KategoriSeri {
        label: per_kategori.iter().map(|(nama, _)| nama.clone()).collect(),
        nilai: per_kategori.iter().map(|(_, nilai)| *nilai).collect(),
    };

    let daftar_anggaran: Vec<(String, i64)> = budgets
        .into_iter()
        .map(|b| (b.budget_group, b.amount))
        .collect();
    let anggaran = buku::anggaran_dari(&transaksi, &daftar_anggaran, tahun_akhir, bulan_akhir);

    // Tabungan dan modal investasi kumulatif, enam bulan terakhir.
    let tabungan_seri = seri_kumulatif(&seri_rows, "tabungan", tahun_akhir, bulan_akhir, true);
    let investasi_seri = seri_kumulatif(&seri_rows, "investasi", tahun_akhir, bulan_akhir, false);

    Ok(view(
        "laporan.index",
        data! {
            halaman => "laporan",
            pengguna => &*user,
            periode_label => periode.label,
            mode => periode.mode,
            bulan => filter.bulan.unwrap_or_else(waktu::bulan_ini),
            tahun => filter.tahun.unwrap_or_else(waktu::tahun_ini),
            dari => filter.dari.map(waktu::tanggal_iso).unwrap_or_default(),
            sampai => filter.sampai.map(waktu::tanggal_iso).unwrap_or_default(),
            total_masuk,
            total_keluar,
            selisih => total_masuk - total_keluar,
            jumlah_transaksi => transaksi.len(),
            per_kategori,
            seri,
            kategori_seri,
            aplikasi,
            anggaran,
            tabungan_seri,
            investasi_seri,
        },
    ))
}

/// Nilai kumulatif satu seri pada enam bulan terakhir. `kurangi` menentukan
/// apakah nilai1 dikurangi nilai2 (tabungan) atau hanya nilai1 (investasi).
fn seri_kumulatif(
    rows: &[buku::BarisSeri],
    nama: &str,
    tahun: i32,
    bulan: i32,
    kurangi: bool,
) -> Kurva {
    let mut kumulatif = 0;
    let mut per_bulan: Vec<((i32, i32), i64)> = Vec::new();

    for b in rows.iter().filter(|b| b.seri == nama) {
        kumulatif += if kurangi {
            b.nilai1 - b.nilai2
        } else {
            b.nilai1
        };
        per_bulan.push(((i32::from(b.bulan.year()), i32::from(b.bulan.month())), kumulatif));
    }

    let mut kurva = Kurva {
        label: Vec::new(),
        nilai: Vec::new(),
    };

    for mundur in (0..6).rev() {
        let (t, b) = buku::bulan_mundur(tahun, bulan, mundur);
        let nilai = per_bulan
            .iter()
            .rev()
            .find(|(bulan_data, _)| *bulan_data <= (t, b))
            .map(|(_, nilai)| *nilai)
            .unwrap_or(0);

        kurva.label.push(format!("{} {}", waktu::label_bulan(b), t));
        kurva.nilai.push(nilai);
    }

    kurva
}

#[derive(Serialize)]
pub struct Kurva {
    pub label: Vec<String>,
    pub nilai: Vec<i64>,
}

fn sel_aman(nilai: &str) -> String {
    // 1. Buang karakter kontrol yang bisa memecah baris/kolom CSV (CR, LF, TAB).
    let tanpa_kontrol: String = nilai
        .chars()
        .map(|c| if c == '\r' || c == '\n' || c == '\t' { ' ' } else { c })
        .collect();

    // 2. Netralkan formula Excel. Pemeriksaan dilakukan setelah spasi di depan dibuang,
    //    sehingga " =1+1" dan "\t=1+1" ikut tertangkap.
    let berbahaya = ['=', '+', '-', '@', '\'']
        .iter()
        .any(|awalan| tanpa_kontrol.trim_start().starts_with(*awalan));

    let isi = if berbahaya {
        format!("'{tanpa_kontrol}")
    } else {
        tanpa_kontrol
    };

    // 3. Selalu dalam kutip ganda; kutip di dalam nilai di-escape menjadi dua kutip.
    format!("\"{}\"", isi.replace('"', "\"\""))
}

pub async fn ekspor(
    user: Authenticated<User>,
    Query(filter): Query<Filter>,
) -> laravel::Result<Response> {
    let periode = periode(&filter);
    let transaksi = transaksi_periode(user.id, &periode).await?;

    let mut csv = String::from("\u{feff}Tanggal,Jenis,Nama,Kategori,Dompet Asal,Dompet Tujuan,Nominal,Catatan\n");

    for t in &transaksi {
        let jenis = match t.kind {
            TransactionKind::Income => "Pemasukan",
            TransactionKind::Expense => "Pengeluaran",
            TransactionKind::Transfer => "Transfer",
        };
        let kategori = t.category.as_ref().map(|k| k.name.clone()).unwrap_or_default();
        let asal = t.source_wallet.as_ref().map(|w| w.name.clone()).unwrap_or_default();
        let tujuan = t.destination_wallet.as_ref().map(|w| w.name.clone()).unwrap_or_default();
        let catatan = crate::services::keamanan::buka(t.note.clone()).unwrap_or_default();

        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{}\n",
            t.transaction_date,
            jenis,
            sel_aman(&t.name),
            sel_aman(&kategori),
            sel_aman(&asal),
            sel_aman(&tujuan),
            t.amount,
            sel_aman(&catatan)
        ));
    }

    let nama_file = format!("fintrack-{}.csv", periode.awal);

    Ok(Response::new(csv)
        .with_header("content-type", "text/csv; charset=utf-8")
        .with_header(
            "content-disposition",
            format!("attachment; filename=\"{nama_file}\""),
        ))
}

/// Ringkasan untuk teks pratinjau (dipakai test/dukungan).
pub fn ringkas(nilai: i64) -> String {
    format::rupiah(nilai)
}

#[cfg(test)]
mod tests {
    use super::sel_aman;

    #[test]
    fn sel_aman_membungkus_nilai_biasa_dengan_kutip() {
        assert_eq!(sel_aman("Jajan kantin"), "\"Jajan kantin\"");
        assert_eq!(sel_aman("0898"), "\"0898\"");
    }

    #[test]
    fn sel_aman_menetralkan_formula_di_posisi_pertama() {
        assert_eq!(sel_aman("=1+1"), "\"'=1+1\"");
        assert_eq!(sel_aman("+SUM(A1)"), "\"'+SUM(A1)\"");
        assert_eq!(sel_aman("-2+3"), "\"'-2+3\"");
        assert_eq!(sel_aman("@cmd"), "\"'@cmd\"");
        assert_eq!(sel_aman("'awalan"), "\"''awalan\"");
    }

    #[test]
    fn sel_aman_menetralkan_formula_setelah_spasi_di_depan() {
        assert_eq!(sel_aman(" =1+1"), "\"' =1+1\"");
        assert_eq!(sel_aman("\t=1+1"), "\"' =1+1\"");
    }

    #[test]
    fn sel_aman_mengganti_baris_dan_tab_dengan_spasi() {
        assert_eq!(sel_aman("a\nb"), "\"a b\"");
        assert_eq!(sel_aman("a\r\nb"), "\"a  b\"");
        assert_eq!(sel_aman("a\tb"), "\"a b\"");
    }

    #[test]
    fn sel_aman_menggandakan_kutip_di_dalam_nilai() {
        assert_eq!(sel_aman("kata \"kutip\""), "\"kata \"\"kutip\"\"\"");
    }
}
