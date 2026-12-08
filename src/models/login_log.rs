use laravel::model::model;
use laravel::time::Timestamp;

/// Log percobaan login. Kolom ip dan user_agent berisi ciphertext (AES-256).
#[model]
pub struct LoginLog {
    pub id: u64,
    pub user_id: Option<u64>,
    pub email: Option<String>,
    pub provider: Option<String>,
    pub status: String,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: Timestamp,
}
