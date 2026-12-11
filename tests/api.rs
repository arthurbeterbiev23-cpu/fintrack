use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_the_app_name_without_a_framework_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "app": "FinTrack", "status": "ok" }));
}
