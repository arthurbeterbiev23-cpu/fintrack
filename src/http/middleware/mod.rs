use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::view;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}

/// Header keamanan untuk semua respons.
///
/// - CSP memakai nonce per request; template membaca nilainya lewat `{{ csp_nonce() }}`
///   pada tag `<script>` inline. `unsafe-eval` diperlukan Alpine.js (ekspresi `x-data`
///   dijalankan dengan `new Function`), bukan untuk membuka celah eksekusi baru.
/// - HSTS hanya dikirim di koneksi HTTPS.
/// - `Cache-Control: no-store` untuk halaman HTML dan CSV agar saldo/transaksi tidak
///   tersimpan di cache browser atau cache perantara.
#[middleware]
pub async fn header_keamanan(request: Request, next: Next) -> Response {
    let nonce = laravel::str::random(32);
    view::use_csp_nonce(&nonce);

    let aman = request.is_secure();

    // Di luar produksi, izinkan aset dari server Vite (http://localhost:5173) supaya
    // `laravel dev` tetap berjalan. Produksi hanya memuat berkas hasil build.
    let pengembangan = std::env::var("APP_ENV").is_ok_and(|nilai| nilai != "production");
    let vite = if pengembangan {
        " http://localhost:5173 ws://localhost:5173"
    } else {
        ""
    };

    let response = next.run(request).await;

    let csp = format!(
        "default-src 'self'; \
         script-src 'self' 'nonce-{nonce}' 'strict-dynamic' 'unsafe-eval'{vite}; \
         style-src 'self' 'unsafe-inline'{vite}; \
         img-src 'self' data:{vite}; \
         font-src 'self' data:{vite}; \
         connect-src 'self'{vite}; \
         object-src 'none'; \
         base-uri 'none'; \
         form-action 'self'; \
         frame-ancestors 'self'"
    );

    let mut headers: Vec<(&'static str, String)> = vec![
        ("content-security-policy", csp),
        ("referrer-policy", "same-origin".to_owned()),
        (
            "permissions-policy",
            "geolocation=(), microphone=(), camera=()".to_owned(),
        ),
    ];

    if aman {
        headers.push((
            "strict-transport-security",
            "max-age=31536000; includeSubDomains".to_owned(),
        ));
    }

    // Hanya halaman berisi data dan berkas ekspor yang perlu no-store;
    // aset statis (CSS/JS/ikon) tetap boleh di-cache.
    let tipe = response
        .headers()
        .get("content-type")
        .and_then(|nilai| nilai.to_str().ok())
        .unwrap_or("");

    if tipe.starts_with("text/html") || tipe.starts_with("text/csv") {
        headers.push(("cache-control", "no-store, max-age=0".to_owned()));
    }

    response.with_headers(headers)
}
