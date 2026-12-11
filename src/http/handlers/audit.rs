use laravel::prelude::*;
use laravel::view::View;

use crate::models::{AuditLog, LoginLog, User};
use crate::services::rbac;

#[laravel::query]
pub struct Filter {
    pub tabel: Option<String>,
    pub status: Option<String>,
}

/// Halaman audit dijaga izin RBAC `audit.view`, bukan nama peran.
async fn pastikan_izin(user: &User, izin: &str) -> laravel::Result<()> {
    if rbac::punya_izin(user, izin).await? {
        Ok(())
    } else {
        Err(laravel::abort(403))
    }
}

pub async fn index(
    user: Authenticated<User>,
    Query(filter): Query<Filter>,
) -> laravel::Result<View> {
    pastikan_izin(&user, "audit.view").await?;

    let tabel = filter.tabel.unwrap_or_default();
    let status = filter.status.unwrap_or_default();

    let mut query = AuditLog::query();
    if !tabel.is_empty() {
        query = query.filter(AuditLog::table_name.eq(&tabel));
    }
    let logs = query.order_by(AuditLog::id.desc()).limit(100).get().await?;

    let mut query_login = LoginLog::query();
    if !status.is_empty() {
        query_login = query_login.filter(LoginLog::status.eq(&status));
    }
    let logins = query_login
        .order_by(LoginLog::id.desc())
        .limit(100)
        .get()
        .await?;

    let tabel_tersedia: Vec<String> = AuditLog::query()
        .order_by(AuditLog::table_name)
        .pluck(AuditLog::table_name)
        .await?
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();

    Ok(view(
        "admin.audit",
        data! {
            halaman => "admin",
            pengguna => &*user,
            logs,
            logins,
            tabel,
            status,
            tabel_tersedia,
        },
    ))
}
