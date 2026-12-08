use laravel::model::model;
use laravel::time::Timestamp;

/// Peran RBAC. Izin detail tersimpan di tabel permission_role.
#[model]
pub struct Role {
    pub id: u64,
    pub name: String,
    pub label: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
