use laravel::db::AnyTransaction;

/// Login hanya lewat Google. Tabel users menyimpan tautan akun Google
/// (provider + provider_id), waktu login terakhir, dan password boleh kosong.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("password").nullable().change();
            table.string("provider").nullable();
            table.string("provider_id").nullable();
            table.timestamp("last_login_at").nullable();

            table.unique(["provider", "provider_id"]);
        })
        .await
}
