use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Kredensial OAuth Google. Login FinTrack hanya memakai akun Google.
#[derive(Clone, Section)]
pub struct Google {
    #[env("GOOGLE_CLIENT_ID")]
    pub client_id: Option<String>,
    #[env("GOOGLE_CLIENT_SECRET")]
    pub client_secret: Option<String>,
}

/// Daftar email Gmail yang otomatis mendapat peran admin saat login.
#[derive(Clone, Section)]
pub struct Admin {
    #[env("ADMIN_EMAILS", separator = ",")]
    pub emails: Vec<String>,
}
