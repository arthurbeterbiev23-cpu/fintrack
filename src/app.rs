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
        .with_middleware(|middleware, _| {
            // Railway mengakhiri HTTPS di edge; percayai proxy agar skema URL,
            // cookie, dan IP klien terbaca benar.
            middleware.trust_proxies(["*"]);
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
