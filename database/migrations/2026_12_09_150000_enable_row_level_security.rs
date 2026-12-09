use laravel::db::AnyTransaction;

/// Supabase mengekspos schema `public` lewat PostgREST. RLS tanpa policy menutup
/// akses anon/authenticated, sementara aplikasi tetap bisa karena konek sebagai
/// pemilik tabel (role `postgres`), bukan lewat API Supabase.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "DO $$ DECLARE tabel record; BEGIN \
         FOR tabel IN SELECT tablename FROM pg_tables WHERE schemaname = 'public' LOOP \
           EXECUTE format('ALTER TABLE public.%I ENABLE ROW LEVEL SECURITY', tabel.tablename); \
         END LOOP; END $$",
    )
    .statement()
    .await?;

    Ok(())
}
