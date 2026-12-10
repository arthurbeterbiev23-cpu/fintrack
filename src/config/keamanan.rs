use laravel::config::Section;

/// Pengaturan keamanan yang dibaca dari `.env`.
///
/// `TRUSTED_PROXIES`: daftar IP/CIDR proxy yang header `X-Forwarded-*` miliknya dipercaya.
/// Kosong berarti tidak ada yang dipercaya, sehingga IP klien diambil dari koneksi TCP
/// dan header kiriman klien diabaikan.
///
/// `TRUSTED_HOSTS`: daftar host tambahan yang boleh dilayani, di luar host `APP_URL`.
#[derive(Clone, Debug, Section)]
pub struct Keamanan {
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted_proxies: Vec<String>,

    #[env("TRUSTED_HOSTS", separator = ",")]
    pub trusted_hosts: Vec<String>,
}
