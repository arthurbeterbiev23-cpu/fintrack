use laravel::db::{self, AnyConnection};

/// Audit log tingkat database (diisi TRIGGER MySQL) dan log percobaan login.
/// IP dan user agent di login_logs dienkripsi oleh aplikasi sebelum disimpan.
pub async fn migrate(db: &AnyConnection) -> laravel::Result<()> {
    // Migration ini memakai DDL MySQL yang commit implisit. Bila sempat gagal
    // di tengah, tabel yang sudah ada dilewati agar bisa dijalankan ulang.
    if !db.schema().has_table("audit_logs").await? {
        db.schema()
            .create("audit_logs", |table| {
                table.id();
                table.string("table_name");
                table.string("action");
                table.big_integer("row_id").nullable();
                table.big_integer("user_id").nullable();
                table.json("old_data").nullable();
                table.json("new_data").nullable();
                table.string("db_user");
                table.timestamp("created_at").use_current();
                table.index(["table_name", "row_id"]);
                table.index(["user_id", "created_at"]);
                table.engine("InnoDB");
                table.charset("utf8mb4");
                table.collation("utf8mb4_unicode_ci");
            })
            .await?;
    }

    if !db.schema().has_table("login_logs").await? {
        db.schema()
            .create("login_logs", |table| {
                table.id();
                table.big_integer("user_id").nullable();
                table.text("email").nullable();
                table.string("provider").nullable();
                table.string("status");
                table.text("ip").nullable();
                table.text("user_agent").nullable();
                table.timestamp("created_at").use_current();
                table.index(["user_id", "created_at"]);
                table.engine("InnoDB");
                table.charset("utf8mb4");
                table.collation("utf8mb4_unicode_ci");
            })
            .await?;
    }

    // Trigger menulis JSON baris ke audit_logs. Tidak ada data rahasia tambahan:
    // kolom catatan transaksi tidak ikut dicatat (catatan dienkripsi di aplikasi).
    let triggers = [
        (
            "trg_transactions_ai",
            "transactions",
            "INSERT",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, new_data, db_user, created_at) VALUES ('transactions', 'INSERT', NEW.id, NEW.user_id, JSON_OBJECT('id', NEW.id, 'type', NEW.type, 'amount', NEW.amount, 'transaction_date', NEW.transaction_date, 'category_id', NEW.category_id, 'source_wallet_id', NEW.source_wallet_id, 'destination_wallet_id', NEW.destination_wallet_id, 'group_event_id', NEW.group_event_id), USER(), NOW())",
        ),
        (
            "trg_transactions_au",
            "transactions",
            "UPDATE",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, old_data, new_data, db_user, created_at) VALUES ('transactions', 'UPDATE', NEW.id, NEW.user_id, JSON_OBJECT('type', OLD.type, 'amount', OLD.amount, 'transaction_date', OLD.transaction_date, 'deleted_at', OLD.deleted_at), JSON_OBJECT('type', NEW.type, 'amount', NEW.amount, 'transaction_date', NEW.transaction_date, 'deleted_at', NEW.deleted_at), USER(), NOW())",
        ),
        (
            "trg_transactions_ad",
            "transactions",
            "DELETE",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, old_data, db_user, created_at) VALUES ('transactions', 'DELETE', OLD.id, OLD.user_id, JSON_OBJECT('type', OLD.type, 'amount', OLD.amount, 'transaction_date', OLD.transaction_date), USER(), NOW())",
        ),
        (
            "trg_budgets_ai",
            "budgets",
            "INSERT",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, new_data, db_user, created_at) VALUES ('budgets', 'INSERT', NEW.id, NEW.user_id, JSON_OBJECT('budget_group', NEW.budget_group, 'year', NEW.year, 'month', NEW.month, 'amount', NEW.amount), USER(), NOW())",
        ),
        (
            "trg_budgets_au",
            "budgets",
            "UPDATE",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, old_data, new_data, db_user, created_at) VALUES ('budgets', 'UPDATE', NEW.id, NEW.user_id, JSON_OBJECT('amount', OLD.amount), JSON_OBJECT('amount', NEW.amount), USER(), NOW())",
        ),
        (
            "trg_budgets_ad",
            "budgets",
            "DELETE",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, old_data, db_user, created_at) VALUES ('budgets', 'DELETE', OLD.id, OLD.user_id, JSON_OBJECT('budget_group', OLD.budget_group, 'amount', OLD.amount), USER(), NOW())",
        ),
        (
            "trg_wallets_ai",
            "wallets",
            "INSERT",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, new_data, db_user, created_at) VALUES ('wallets', 'INSERT', NEW.id, NEW.user_id, JSON_OBJECT('name', NEW.name, 'kind', NEW.kind), USER(), NOW())",
        ),
        (
            "trg_wallets_au",
            "wallets",
            "UPDATE",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, old_data, new_data, db_user, created_at) VALUES ('wallets', 'UPDATE', NEW.id, NEW.user_id, JSON_OBJECT('name', OLD.name, 'kind', OLD.kind), JSON_OBJECT('name', NEW.name, 'kind', NEW.kind), USER(), NOW())",
        ),
        (
            "trg_wallets_ad",
            "wallets",
            "DELETE",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, old_data, db_user, created_at) VALUES ('wallets', 'DELETE', OLD.id, OLD.user_id, JSON_OBJECT('name', OLD.name, 'kind', OLD.kind), USER(), NOW())",
        ),
        (
            "trg_group_events_ai",
            "group_events",
            "INSERT",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, new_data, db_user, created_at) VALUES ('group_events', 'INSERT', NEW.id, NEW.user_id, JSON_OBJECT('name', NEW.name, 'event_date', NEW.event_date, 'budget_amount', NEW.budget_amount, 'status', NEW.status), USER(), NOW())",
        ),
        (
            "trg_group_events_au",
            "group_events",
            "UPDATE",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, old_data, new_data, db_user, created_at) VALUES ('group_events', 'UPDATE', NEW.id, NEW.user_id, JSON_OBJECT('budget_amount', OLD.budget_amount, 'status', OLD.status), JSON_OBJECT('budget_amount', NEW.budget_amount, 'status', NEW.status), USER(), NOW())",
        ),
        (
            "trg_group_events_ad",
            "group_events",
            "DELETE",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, old_data, db_user, created_at) VALUES ('group_events', 'DELETE', OLD.id, OLD.user_id, JSON_OBJECT('name', OLD.name, 'budget_amount', OLD.budget_amount), USER(), NOW())",
        ),
        (
            "trg_savings_tx_ai",
            "savings_transactions",
            "INSERT",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, new_data, db_user, created_at) VALUES ('savings_transactions', 'INSERT', NEW.id, NEW.user_id, JSON_OBJECT('savings_goal_id', NEW.savings_goal_id, 'transaction_id', NEW.transaction_id, 'kind', NEW.kind, 'amount', NEW.amount), USER(), NOW())",
        ),
        (
            "trg_savings_tx_au",
            "savings_transactions",
            "UPDATE",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, old_data, new_data, db_user, created_at) VALUES ('savings_transactions', 'UPDATE', NEW.id, NEW.user_id, JSON_OBJECT('kind', OLD.kind, 'amount', OLD.amount), JSON_OBJECT('kind', NEW.kind, 'amount', NEW.amount), USER(), NOW())",
        ),
        (
            "trg_savings_tx_ad",
            "savings_transactions",
            "DELETE",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, old_data, db_user, created_at) VALUES ('savings_transactions', 'DELETE', OLD.id, OLD.user_id, JSON_OBJECT('savings_goal_id', OLD.savings_goal_id, 'kind', OLD.kind, 'amount', OLD.amount), USER(), NOW())",
        ),
        (
            "trg_invest_tx_ai",
            "investment_transactions",
            "INSERT",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, new_data, db_user, created_at) VALUES ('investment_transactions', 'INSERT', NEW.id, NEW.user_id, JSON_OBJECT('investment_id', NEW.investment_id, 'transaction_id', NEW.transaction_id, 'amount', NEW.amount), USER(), NOW())",
        ),
        (
            "trg_invest_tx_au",
            "investment_transactions",
            "UPDATE",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, old_data, new_data, db_user, created_at) VALUES ('investment_transactions', 'UPDATE', NEW.id, NEW.user_id, JSON_OBJECT('amount', OLD.amount), JSON_OBJECT('amount', NEW.amount), USER(), NOW())",
        ),
        (
            "trg_invest_tx_ad",
            "investment_transactions",
            "DELETE",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, old_data, db_user, created_at) VALUES ('investment_transactions', 'DELETE', OLD.id, OLD.user_id, JSON_OBJECT('investment_id', OLD.investment_id, 'amount', OLD.amount), USER(), NOW())",
        ),
        (
            "trg_user_settings_ai",
            "user_settings",
            "INSERT",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, new_data, db_user, created_at) VALUES ('user_settings', 'INSERT', NEW.id, NEW.user_id, JSON_OBJECT('allowance_day', NEW.allowance_day, 'default_cigarette_price', NEW.default_cigarette_price), USER(), NOW())",
        ),
        (
            "trg_user_settings_au",
            "user_settings",
            "UPDATE",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, old_data, new_data, db_user, created_at) VALUES ('user_settings', 'UPDATE', NEW.id, NEW.user_id, JSON_OBJECT('allowance_day', OLD.allowance_day, 'default_cigarette_price', OLD.default_cigarette_price), JSON_OBJECT('allowance_day', NEW.allowance_day, 'default_cigarette_price', NEW.default_cigarette_price), USER(), NOW())",
        ),
        (
            "trg_user_settings_ad",
            "user_settings",
            "DELETE",
            "INSERT INTO audit_logs (table_name, action, row_id, user_id, old_data, db_user, created_at) VALUES ('user_settings', 'DELETE', OLD.id, OLD.user_id, JSON_OBJECT('allowance_day', OLD.allowance_day), USER(), NOW())",
        ),
    ];

    for (name, table, event, body) in triggers {
        db.query(db::sqlx::AssertSqlSafe(format!(
            "DROP TRIGGER IF EXISTS {name}"
        )))
        .unprepared()
        .await?;

        db.query(db::sqlx::AssertSqlSafe(format!(
            "CREATE TRIGGER {name} AFTER {event} ON {table} FOR EACH ROW {body}"
        )))
        .unprepared()
        .await?;
    }

    Ok(())
}
