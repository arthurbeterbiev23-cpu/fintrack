use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("transactions", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("type");
            table.string("name");
            table.big_integer("amount");
            table.date("transaction_date");
            table.foreign_id("category_id").nullable().constrained();
            table.foreign_id("source_wallet_id").nullable().references("wallets");
            table.foreign_id("destination_wallet_id")
                .nullable()
                .references("wallets");
            table.foreign_id("group_event_id").nullable().constrained();
            table.text("note").nullable();
            table.soft_deletes();
            table.timestamps();
            table.index(["user_id", "transaction_date"]);
            table.index(["user_id", "type", "transaction_date"]);
            table.index(["category_id", "transaction_date"]);
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");
        })
        .await
}
