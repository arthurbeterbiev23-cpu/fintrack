use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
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
            table.index(["user_id", "savings_goal_id", "transaction_date"]);
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");
        })
        .await
}
