use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::{
    Budget, Category, CategoryKind, User, GRUP_DANA_CADANGAN, GRUP_JAJAN, GRUP_KUMPUL, GRUP_ROKOK,
    label_grup,
};
use crate::services::{buku, waktu};

#[laravel::query]
pub struct Filter {
    pub bulan: Option<i32>,
    pub tahun: Option<i32>,
}

#[laravel::input]
#[validate(authenticated, form = "anggaran")]
pub struct UbahAnggaran {
    #[validate(min_value(0).message("Anggaran tidak boleh negatif."))]
    rokok: i64,
    #[validate(min_value(0).message("Anggaran tidak boleh negatif."))]
    jajan: i64,
    #[validate(min_value(0).message("Anggaran tidak boleh negatif."))]
    kumpul_kelompok: i64,
    #[validate(min_value(0).message("Anggaran tidak boleh negatif."))]
    dana_cadangan: i64,
}

#[laravel::input]
#[validate(authenticated, form = "kategori")]
pub struct KategoriBaru {
    #[validate(
        required.message("Nama kategori wajib diisi."),
        max_length(100).message("Nama kategori paling panjang 100 karakter.")
    )]
    name: String,
    #[validate(required.message("Jenis kategori wajib dipilih."))]
    kind: String,
    budget_group: Option<String>,
}

pub async fn index(
    user: Authenticated<User>,
    Query(filter): Query<Filter>,
) -> laravel::Result<View> {
    let tahun = filter.tahun.unwrap_or_else(waktu::tahun_ini).clamp(2000, 2100);
    let bulan = filter.bulan.unwrap_or_else(waktu::bulan_ini).clamp(1, 12);

    buku::pastikan_anggaran_bulan(user.id, tahun, bulan).await?;

    let anggaran = buku::anggaran_bulan(user.id, tahun, bulan).await?;

    let kategori_pengeluaran = Category::query()
        .filter(
            Category::user_id.eq(user.id)
                & Category::kind.eq(CategoryKind::Expense)
                & Category::is_archived.eq(false),
        )
        .order_by(Category::name)
        .get()
        .await?;

    Ok(view(
        "anggaran.index",
        data! {
            halaman => "anggaran",
            pengguna => &*user,
            tahun,
            bulan,
            bulan_label => waktu::label_bulan(bulan),
            anggaran,
            kategori_pengeluaran,
            grup => [GRUP_ROKOK, GRUP_JAJAN, GRUP_KUMPUL, GRUP_DANA_CADANGAN],
            label_grup => [label_grup(GRUP_ROKOK), label_grup(GRUP_JAJAN), label_grup(GRUP_KUMPUL), label_grup(GRUP_DANA_CADANGAN)],
        },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Query(filter): Query<Filter>,
    form: Valid<UbahAnggaran>,
) -> laravel::Result<Redirect> {
    let tahun = filter.tahun.unwrap_or_else(waktu::tahun_ini).clamp(2000, 2100);
    let bulan = filter.bulan.unwrap_or_else(waktu::bulan_ini).clamp(1, 12);

    let daftar = [
        (GRUP_ROKOK, form.rokok),
        (GRUP_JAJAN, form.jajan),
        (GRUP_KUMPUL, form.kumpul_kelompok),
        (GRUP_DANA_CADANGAN, form.dana_cadangan),
    ];

    db::transaction(async |_| {
        for (grup, nominal) in daftar {
            let ada = Budget::query()
                .filter(
                    Budget::user_id.eq(user.id)
                        & Budget::budget_group.eq(grup)
                        & Budget::year.eq(tahun)
                        & Budget::month.eq(bulan),
                )
                .first()
                .await?;

            match ada {
                Some(mut budget) => {
                    laravel::model::update!(budget { amount: nominal }).await?;
                }
                None => {
                    create!(Budget {
                        user_id: user.id,
                        budget_group: grup.to_owned(),
                        year: tahun,
                        month: bulan,
                        amount: nominal,
                    })
                    .await?;
                }
            }
        }

        Ok(())
    })
    .await?;

    Ok(Redirect::to(format!("/anggaran?bulan={bulan}&tahun={tahun}")).with("status", "Anggaran disimpan."))
}

pub async fn store_kategori(
    user: Authenticated<User>,
    Query(filter): Query<Filter>,
    Valid(form): Valid<KategoriBaru>,
) -> laravel::Result<Redirect> {
    let kind = match form.kind.as_str() {
        "income" => CategoryKind::Income,
        "expense" => CategoryKind::Expense,
        _ => {
            let mut errors = laravel::validation::InvalidInput::new();
            errors.add("kind", "Jenis kategori tidak dikenal.");
            return Err(errors.into());
        }
    };

    let sudah = Category::query()
        .filter(
            Category::user_id.eq(user.id)
                & Category::kind.eq(kind)
                & Category::name.eq(&form.name),
        )
        .exists()
        .await?;

    if sudah {
        let mut errors = laravel::validation::InvalidInput::new();
        errors.add("name", "Kategori dengan nama ini sudah ada.");
        return Err(errors.into());
    }

    create!(Category {
        user_id: user.id,
        name: &form.name,
        kind,
        budget_group: form.budget_group.clone(),
    })
    .await?;

    Ok(Redirect::to(format!(
        "/anggaran?bulan={}&tahun={}",
        filter.bulan.unwrap_or_else(waktu::bulan_ini),
        filter.tahun.unwrap_or_else(waktu::tahun_ini)
    ))
    .with("status", "Kategori ditambahkan."))
}

pub async fn arsip_kategori(
    user: Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Redirect> {
    let kategori = Category::query()
        .filter(Category::id.eq(id) & Category::user_id.eq(user.id))
        .first()
        .await?;

    let Some(mut kategori) = kategori else {
        return Err(laravel::abort(404));
    };

    laravel::model::update!(kategori { is_archived: true }).await?;

    Ok(redirect!(index).with("status", "Kategori diarsipkan. Riwayat transaksinya tetap tersimpan."))
}
