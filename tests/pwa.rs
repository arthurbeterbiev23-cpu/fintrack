use laravel::testing::prelude::*;

#[laravel::test]
async fn aset_pwa_tersedia(app: Application) {
    app.get("/manifest.webmanifest").await.assert_ok();
    app.get("/sw.js").await.assert_ok();
    app.get("/offline.html").await.assert_ok();
    app.get("/icons/icon-192.png").await.assert_ok();
}
