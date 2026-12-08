use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Pengaturan fitur yang dibaca dari `.env`.
#[derive(Clone, Section)]
pub struct Fitur {
    /// Register hanya bisa dimatikan lewat `.env`, bukan lewat halaman pengaturan.
    #[env("REGISTRATION_ENABLED", default = true)]
    pub registration_enabled: bool,
}
