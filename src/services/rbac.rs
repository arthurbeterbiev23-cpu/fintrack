//! RBAC: pemeriksaan izin lewat tabel `permissions` dan `permission_role`.
//!
//! Peran hanya pengelompokan. Keputusan akses selalu memakai nama izin, jadi
//! menambah peran baru cukup dengan memberi izin di database — handler tidak
//! perlu tahu nama perannya.

use laravel::db::{self, col};

use crate::models::{Permission, User};

/// Apakah peran pengguna memiliki izin `nama`?
///
/// Mengembalikan `false` (bukan error) bila pengguna belum punya peran atau
/// izin itu belum terdaftar, supaya pemanggil hanya perlu menangani satu kasus.
pub async fn punya_izin(user: &User, nama: &str) -> laravel::Result<bool> {
    let Some(role_id) = user.role_id else {
        return Ok(false);
    };

    let izin: Option<u64> = Permission::query()
        .filter(Permission::name.eq(nama))
        .value(Permission::id)
        .await?;

    let Some(permission_id) = izin else {
        return Ok(false);
    };

    db::table("permission_role")
        .filter(col("role_id").eq(role_id) & col("permission_id").eq(permission_id))
        .exists()
        .await
}
