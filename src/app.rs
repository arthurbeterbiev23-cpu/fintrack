use laravel::foundation::ApplicationBuilder;
use laravel::{Application, model};

use crate::http::middleware::example_middleware;
use crate::models::User;
use crate::routes;
laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            let keamanan = config.section::<crate::config::keamanan::Keamanan>();

            // Jangan percaya X-Forwarded-* dari siapa pun kecuali proxy yang didaftarkan
            // di TRUSTED_PROXIES (mis. IP edge Railway). Tanpa daftar, header itu dibuang,
            // jadi penyerang tidak bisa memalsukan IP untuk melewati rate limit.
            let proxy: Vec<&str> = keamanan
                .trusted_proxies
                .iter()
                .map(String::as_str)
                .filter(|nilai| *nilai != "*")
                .collect();

            if !proxy.is_empty() {
                middleware.trust_proxies(proxy);
            }

            // Batasi Host yang dilayani supaya redirect tidak bisa dibelokkan lewat
            // header Host/X-Forwarded-Host (open redirect).
            //
            // Bawaannya framework sudah memeriksa Host terhadap host `APP_URL` + subdomainnya
            // (dan pemeriksaan itu dilewati di env local/testing). `trust_hosts` MENGGANTI
            // daftar bawaan, jadi hanya dipanggil bila pengguna menambah host lain — dan host
            // APP_URL tetap dimasukkan supaya domain utama tidak ikut ditolak.
            if !keamanan.trusted_hosts.is_empty() {
                let mut host_diizinkan = vec![host_dari_url(&config.app.url).to_owned()];
                host_diizinkan.extend(keamanan.trusted_hosts.iter().cloned());
                middleware.trust_hosts(host_diizinkan);
            }

            // Header keamanan (CSP nonce, HSTS, Referrer-Policy, no-store) untuk semua respons.
            middleware.append(crate::http::middleware::header_keamanan);

            middleware.web(|web| {
                web.append(example_middleware);
            });
        })
        .with_views(|views, _| {
            views.minijinja(|environment| {
                // Filter uang tunggal yang dipakai semua view.
                environment.add_filter("rupiah", crate::services::format::rupiah);
                environment.add_filter("tanggal_indo", crate::services::waktu::tanggal_indo_filter);
                // Filter buka: mendekripsi catatan (AES-256) dan tetap
                // menampilkan data lama yang belum terenkripsi.
                environment.add_filter("buka", crate::services::keamanan::buka);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

/// Ambil nama host dari sebuah URL (`https://fintrack.example.com:8443` → `fintrack.example.com`).
/// `APP_URL` pada config sudah berisi URL lengkap; `trust_hosts` membandingkan nama host saja.
fn host_dari_url(url: &str) -> &str {
    let tanpa_skema = url
        .split_once("://")
        .map(|(_, sisa)| sisa)
        .unwrap_or(url);

    // Buang path/query, lalu buang port.
    let host_port = tanpa_skema
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();

    host_port.split(':').next().unwrap_or(host_port)
}
