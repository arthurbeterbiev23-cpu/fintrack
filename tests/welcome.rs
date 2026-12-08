use laravel::testing::prelude::*;

#[laravel::test]
async fn tamu_diarahkan_ke_halaman_login(app: Application) {
    // FinTrack tidak punya landing page publik; tamu langsung ke login.
    app.get("/").await.assert_redirect_to("/login");
}
