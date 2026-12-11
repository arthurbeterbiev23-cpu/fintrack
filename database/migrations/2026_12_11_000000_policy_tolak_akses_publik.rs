use laravel::db::AnyTransaction;

/// Memberi policy "tolak semua" pada seluruh tabel `public`.
///
/// Migration sebelumnya hanya mengaktifkan RLS tanpa policy. Di PostgreSQL itu
/// sudah menolak role non-pemilik, tetapi tidak ada dokumentasi di database
/// bahwa penolakan tersebut disengaja (dan linter Supabase memperingatkannya).
///
/// Policy ini membuat niatnya eksplisit: role `anon` dan `authenticated` yang
/// dipakai PostgREST selalu ditolak, sedangkan pemilik tabel (`postgres`, role
/// yang dipakai aplikasi) tetap melewati RLS seperti biasa.
///
/// Idempoten: policy dengan nama yang sama dibuang dulu sebelum dibuat ulang.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "DO $$ DECLARE tabel record; BEGIN \
         FOR tabel IN SELECT tablename FROM pg_catalog.pg_tables WHERE schemaname = 'public' \
         LOOP \
           EXECUTE format('DROP POLICY IF EXISTS tolak_akses_publik ON public.%I', tabel.tablename); \
           EXECUTE format('CREATE POLICY tolak_akses_publik ON public.%I FOR ALL USING (false) WITH CHECK (false)', tabel.tablename); \
         END LOOP; END $$",
    )
    .unprepared()
    .await?;

    Ok(())
}
