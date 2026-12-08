use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::{User, UserSetting};

#[laravel::input]
#[validate(authenticated, form = "pengaturan")]
pub struct SimpanPengaturan {
    #[validate(
        required.message("Tanggal uang saku wajib diisi."),
        min_value(1).message("Tanggal harus antara 1 dan 28."),
        max_value(28).message("Tanggal harus antara 1 dan 28.")
    )]
    allowance_day: i32,
    #[validate(
        required.message("Harga rokok wajib diisi."),
        min_value(0).message("Harga rokok tidak boleh negatif.")
    )]
    default_cigarette_price: i64,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<View> {
    let pengaturan = UserSetting::query()
        .filter(UserSetting::user_id.eq(user.id))
        .first()
        .await?;

    Ok(view(
        "pengaturan.index",
        data! {
            halaman => "pengaturan",
            pengguna => &*user,
            pengaturan,
            versi => laravel::VERSION,
        },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Valid(form): Valid<SimpanPengaturan>,
) -> laravel::Result<Redirect> {
    let pengaturan = UserSetting::query()
        .filter(UserSetting::user_id.eq(user.id))
        .first()
        .await?;

    match pengaturan {
        Some(mut pengaturan) => {
            laravel::model::update!(pengaturan {
                allowance_day: form.allowance_day,
                default_cigarette_price: form.default_cigarette_price,
            })
            .await?;
        }
        None => {
            create!(UserSetting {
                user_id: user.id,
                allowance_day: form.allowance_day,
                default_cigarette_price: form.default_cigarette_price,
            })
            .await?;
        }
    }

    Ok(redirect!(index).with("status", "Pengaturan disimpan."))
}
