use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("budgets", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("budget_group");
            table.integer("year");
            table.integer("month");
            table.big_integer("amount");
            table.timestamps();
            table.unique(["user_id", "budget_group", "year", "month"]);
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");
        })
        .await
}
