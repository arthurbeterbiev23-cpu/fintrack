use laravel::db::AnyConnection;

/// Mengaktifkan Row Level Security (RLS) di semua tabel schema `public`.
///
/// Supabase mengekspos schema `public` lewat API (PostgREST) memakai anon key.
/// Tanpa RLS, tabel bisa dibaca dari luar aplikasi. Dengan RLS aktif dan tanpa
/// policy, role `anon`/`authenticated` tidak bisa menyentuh tabel, sementara
/// aplikasi tetap berjalan karena konek sebagai pemilik tabel (role `postgres`)
/// dan pemilik tabel tidak terkena RLS.
///
/// Kenapa ada migration baru: migration RLS lama sempat dihapus ketika proyek
/// dipindah sementara ke MySQL, karena sintaks `DO $$ ... $$` tidak dikenal
/// MySQL. Database sekarang PostgreSQL lagi, dan migration bersifat maju saja,
/// jadi proteksi ini dikembalikan lewat migration baru (bukan yang lama).
///
/// `ENABLE ROW LEVEL SECURITY` bersifat idempoten, aman dijalankan berulang.
pub async fn migrate(db: &AnyConnection) -> laravel::Result<()> {
    db.query(
        "DO $$ DECLARE tabel record; BEGIN \
         FOR tabel IN SELECT tablename FROM pg_catalog.pg_tables WHERE schemaname = 'public' \
         LOOP EXECUTE format('ALTER TABLE public.%I ENABLE ROW LEVEL SECURITY', tabel.tablename); \
         END LOOP; END $$",
    )
    .unprepared()
    .await?;

    // Pastikan tidak ada tabel public yang tertinggal tanpa RLS. Kalau ada,
    // hentikan migration supaya masalahnya tidak diam-diam terbawa.
    let tersisa: i64 = db
        .query(
            "SELECT count(*) FROM pg_catalog.pg_class c \
             JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace \
             WHERE n.nspname = 'public' AND c.relkind IN ('r', 'p') AND NOT c.relrowsecurity",
        )
        .scalar()
        .await?
        .unwrap_or(0);

    if tersisa > 0 {
        return Err(laravel::Error::msg(format!(
            "masih ada {tersisa} tabel public tanpa Row Level Security"
        )));
    }

    Ok(())
}
