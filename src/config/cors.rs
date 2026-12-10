use laravel::config;
use laravel::config::cors::{Allowed, Cors};
use laravel::time::ToSpan;

#[config::section]
fn cors() -> Cors {
    Cors {
        paths: vec!["api/*".to_owned()],
        // API hanya membaca data (mis. GET /api/version), jadi cukup metode GET.
        // Kalau kelak ada endpoint yang menulis data, tambahkan metodenya secara eksplisit.
        methods: Allowed::only(["GET"]),
        origins: Allowed::Any,
        origin_patterns: Vec::new(),
        headers: Allowed::Any,
        exposed_headers: Vec::new(),
        max_age: Some(0.seconds().into()),
        credentials: false,
    }
}
