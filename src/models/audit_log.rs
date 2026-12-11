use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

/// Audit log diisi oleh TRIGGER PostgreSQL (PL/pgSQL), bukan oleh handler.
#[model]
pub struct AuditLog {
    pub id: u64,
    pub table_name: String,
    pub action: String,
    pub row_id: Option<i64>,
    pub user_id: Option<u64>,
    pub old_data: Option<Value>,
    pub new_data: Option<Value>,
    pub db_user: String,
    pub created_at: Timestamp,
}
