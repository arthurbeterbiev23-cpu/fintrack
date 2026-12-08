use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("investment_transactions", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("investment_id").constrained().cascade_on_delete();
            table.foreign_id("transaction_id").unique().constrained();
            table.big_integer("amount");
            table.date("purchase_date");
            table.timestamps();
            table.index(["user_id", "investment_id", "purchase_date"]);
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");
        })
        .await
}
