use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Transaction, User};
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

    let transaksi = buku::transaksi_bulan(user.id, tahun, bulan).await?;
    let ringkasan = buku::ringkasan(&transaksi);
    let saldo = buku::saldo_dompet(user.id).await?;
    let anggaran = buku::anggaran_bulan(user.id, tahun, bulan).await?;
    let per_kategori = buku::pengeluaran_per_kategori(user.id, tahun, bulan).await?;
    let dana_kelompok = buku::dana_kelompok_terpakai(user.id, tahun, bulan).await?;
    let progres = buku::progres_tabungan(user.id).await?;
    let modal = buku::modal_investasi(user.id).await?;

    let sisa_anggaran: i64 = anggaran.iter().map(|b| b.sisa.max(0)).sum();
    let sisa_dana_cadangan = anggaran
        .iter()
        .find(|b| b.grup == crate::models::GRUP_DANA_CADANGAN)
        .map(|b| b.sisa.max(0))
        .unwrap_or(0);
    let perlu_uang_saku = tahun == waktu::tahun_ini()
        && bulan == waktu::bulan_ini()
        && buku::uang_saku_belum_dicatat(user.id, tahun, bulan).await?;
    let dekat_akhir_bulan = tahun == waktu::tahun_ini()
        && bulan == waktu::bulan_ini()
        && i32::from(waktu::hari_ini().day()) >= 25;

    let mut seri = SeriGrafik {
        label: Vec::new(),
        masuk: Vec::new(),
        keluar: Vec::new(),
    };

    for mundur in (0..6).rev() {
        let (t, b) = buku::bulan_mundur(tahun, bulan, mundur);
        let trx = buku::transaksi_bulan(user.id, t, b).await?;
        let r = buku::ringkasan(&trx);

        seri.label.push(format!("{} {}", waktu::label_bulan(b), t));
        seri.masuk.push(r.total_masuk);
        seri.keluar.push(r.total_keluar);
    }

    let kategori = KategoriGrafik {
        label: per_kategori.iter().map(|(nama, _)| nama.clone()).collect(),
        nilai: per_kategori.iter().map(|(_, nilai)| *nilai).collect(),
    };

    let terakhir: Vec<Transaction> = transaksi.into_iter().take(8).collect();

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
