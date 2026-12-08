use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Migration ini sempat gagal saat menambah index (nama terlalu panjang),
    // sehingga tabel sudah ada tetapi migration belum tercatat. Lewati pembuatan
    // tabel bila sudah ada agar `laravel migrate` bisa dijalankan ulang.
    if tx.schema().has_table("savings_transactions").await? {
        return Ok(());
    }

    tx.schema()
        .create("savings_transactions", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("savings_goal_id").constrained().cascade_on_delete();
            table.foreign_id("transaction_id").unique().constrained();
            table.string("kind");
            table.big_integer("amount");
            table.date("transaction_date");
            table.timestamps();
            table
                .index(["user_id", "savings_goal_id", "transaction_date"])
                .name("savings_tx_user_goal_date_index");
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");
        })
        .await
}
