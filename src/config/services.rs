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
