use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Budget, User};
use crate::services::{buku, waktu};

#[laravel::query]
pub struct FilterBulan {
    pub bulan: Option<i32>,
    pub tahun: Option<i32>,
}

#[derive(Serialize)]
pub struct SeriGrafik {
    pub label: Vec<String>,
    pub masuk: Vec<i64>,
    pub keluar: Vec<i64>,
}

#[derive(Serialize)]
pub struct KategoriGrafik {
    pub label: Vec<String>,
    pub nilai: Vec<i64>,
}

#[laravel::auth::page(home)]
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filter): Query<FilterBulan>,
) -> laravel::Result<View> {
    let tahun = filter.tahun.unwrap_or_else(waktu::tahun_ini).clamp(2000, 2100);
    let bulan = filter.bulan.unwrap_or_else(waktu::bulan_ini).clamp(1, 12);

    // Bulan baru otomatis menyalin anggaran bulan sebelumnya saat pertama dibuka.
    buku::pastikan_anggaran_bulan(user.id, tahun, bulan).await?;

    let (tahun_awal_grafik, bulan_awal_grafik) = buku::bulan_mundur(tahun, bulan, 5);
    let awal_grafik = waktu::awal_bulan(tahun_awal_grafik, bulan_awal_grafik);
    let akhir = waktu::akhir_bulan(tahun, bulan);
    let bulan_berjalan = tahun == waktu::tahun_ini() && bulan == waktu::bulan_ini();

    // Query yang tidak saling bergantung dijalankan bersamaan.
    let (transaksi, saldo, progres, modal, perlu_uang_saku) = tokio::join!(
        buku::snapshot_transaksi(user.id, awal_grafik, akhir),
        buku::saldo_dompet(user.id),
        buku::progres_tabungan(user.id),
        buku::modal_investasi(user.id),
        async {
            if bulan_berjalan {
                buku::uang_saku_belum_dicatat(user.id, tahun, bulan).await
            } else {
                Ok(false)
            }
        },
    );

    let transaksi = transaksi?;
    let saldo = saldo?;
    let progres = progres?;
    let modal = modal?;
    let perlu_uang_saku = perlu_uang_saku?;

    let budgets = Budget::query()
        .filter(Budget::user_id.eq(user.id) & Budget::year.eq(tahun) & Budget::month.eq(bulan))
        .order_by(Budget::id)
        .get()
        .await?;
    let daftar_anggaran: Vec<(String, i64)> = budgets
        .into_iter()
        .map(|b| (b.budget_group, b.amount))
        .collect();

    let ringkasan = buku::ringkasan_bulan(&transaksi, tahun, bulan);
    let anggaran = buku::anggaran_dari(&transaksi, &daftar_anggaran, tahun, bulan);
    let per_kategori = buku::per_kategori_bulan(&transaksi, tahun, bulan);
    let dana_kelompok = buku::dana_kelompok_dari(&transaksi, tahun, bulan);

    let sisa_anggaran: i64 = anggaran.iter().map(|b| b.sisa.max(0)).sum();
    let sisa_dana_cadangan = anggaran
        .iter()
        .find(|b| b.grup == crate::models::GRUP_DANA_CADANGAN)
        .map(|b| b.sisa.max(0))
        .unwrap_or(0);
    let dekat_akhir_bulan = bulan_berjalan && i32::from(waktu::hari_ini().day()) >= 25;

    let (label, masuk, keluar) = buku::seri_bulanan_dari(&transaksi, tahun, bulan, 6);
    let seri = SeriGrafik {
        label,
        masuk,
        keluar,
    };

    let kategori = KategoriGrafik {
        label: per_kategori.iter().map(|(nama, _)| nama.clone()).collect(),
        nilai: per_kategori.iter().map(|(_, nilai)| *nilai).collect(),
    };

    let terakhir: Vec<&buku::TransaksiRingkas> =
        buku::bulan_dari(&transaksi, tahun, bulan).take(8).collect();

    Ok(view(
        "dashboard",
        data! {
            halaman => "dashboard",
            pengguna => &user,
            tahun,
            bulan,
            bulan_label => waktu::label_bulan(bulan),
            ringkasan,
            saldo,
            anggaran,
            dana_kelompok,
            progres,
            modal,
            seri,
            kategori,
            transaksi => terakhir,
            perlu_uang_saku,
            dekat_akhir_bulan,
            sisa_anggaran,
            sisa_dana_cadangan,
        },
    ))
}
