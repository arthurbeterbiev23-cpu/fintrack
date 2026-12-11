use laravel::model::model;
use laravel::time::Timestamp;

/// Izin RBAC. Hubungan peran-izin disimpan di tabel `permission_role`.
#[model]
pub struct Permission {
    pub id: u64,
    pub name: String,
    pub label: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
