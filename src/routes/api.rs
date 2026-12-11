use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    // Sengaja tanpa nomor versi framework: cukup penanda bahwa API hidup.
    route.get("/version", async || {
        Json(json!({ "app": "FinTrack", "status": "ok" }))
    });

    route.fallback(async || laravel::abort(404));
}
