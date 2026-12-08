use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    anggaran, audit, auth, dashboard, investasi, kegiatan, laporan, pemasukan, pengaturan, pengeluaran,
    social, tabungan, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        // Login hanya lewat Google. Callback harus terdaftar di Google Cloud Console.
        route.get("/auth/google/redirect", social::redirect);
        route.get("/auth/google/callback", social::callback);
    });

    route.post("/logout", auth::logout).middleware(Authenticate);

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::index);

        route.get("/pemasukan", pemasukan::index);
        route.get("/pemasukan/create", pemasukan::create);
        route.post("/pemasukan", pemasukan::store);
        route.get("/pemasukan/{id}/edit", pemasukan::edit);
        route.put("/pemasukan/{id}", pemasukan::update);
        route.delete("/pemasukan/{id}", pemasukan::destroy);

        route.get("/pengeluaran", pengeluaran::index);
        route.get("/pengeluaran/create", pengeluaran::create);
        route.post("/pengeluaran", pengeluaran::store);
        route.get("/pengeluaran/{id}/edit", pengeluaran::edit);
        route.put("/pengeluaran/{id}", pengeluaran::update);
        route.delete("/pengeluaran/{id}", pengeluaran::destroy);

        route.get("/anggaran", anggaran::index);
        route.put("/anggaran", anggaran::update);
        route.post("/anggaran/kategori", anggaran::store_kategori);
        route.post("/anggaran/kategori/{id}/arsip", anggaran::arsip_kategori);

        route.get("/kegiatan-kelompok", kegiatan::index);
        route.post("/kegiatan-kelompok", kegiatan::store);
        route.get("/kegiatan-kelompok/{id}", kegiatan::show);
        route.post("/kegiatan-kelompok/{id}/selesai", kegiatan::selesai);
        route.post("/kegiatan-kelompok/{id}/pindah-sisa", kegiatan::pindah_sisa);

        route.get("/tabungan", tabungan::index);
        route.post("/tabungan/target", tabungan::store_target);
        route.post("/tabungan/setoran", tabungan::deposit);
        route.post("/tabungan/penarikan", tabungan::withdraw);
        route.put("/tabungan/{id}", tabungan::update_setoran);
        route.delete("/tabungan/{id}", tabungan::destroy_setoran);

        route.get("/investasi", investasi::index);
        route.post("/investasi/produk", investasi::store_produk);
        route.put("/investasi/{id}/nilai", investasi::update_nilai);
        route.post("/investasi/beli", investasi::beli);

        route.get("/laporan", laporan::index);
        route.get("/laporan/ekspor", laporan::ekspor);

        route.get("/pengaturan", pengaturan::index);
        route.put("/pengaturan", pengaturan::update);

        // RBAC: hanya peran admin yang lolos; handler memeriksa peran (403).
        route.get("/admin/audit", audit::index);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
