use laravel::db::{self, AnyConnection};

/// Menutup peringatan keamanan Supabase `function_search_path_mutable` (lint 0011).
///
/// Fungsi trigger audit sebelumnya dibuat tanpa `search_path` tetap, sehingga PostgreSQL
/// memakai `search_path` milik pemanggil. Migration ini membuat ulang setiap fungsi dengan
/// `SET search_path = ''` dan menyebut tabel tujuan secara penuh (`public.audit_logs`),
/// jadi tidak ada nama yang bisa dibelokkan ke skema lain.
///
/// `CREATE OR REPLACE FUNCTION` mempertahankan OID fungsi, jadi trigger yang sudah terpasang
/// tetap menunjuk ke fungsi yang sama. Isi trigger sama persis dengan migration
/// `2026_12_08_130100_create_audit_tables_and_triggers`; migration lama tidak diubah karena
/// sudah dijalankan di database, dan Laravel Rust hanya menjalankan migration maju.
pub async fn migrate(db: &AnyConnection) -> laravel::Result<()> {
    // (nama fungsi tanpa akhiran _fn, event trigger, isi fungsi)
    let fungsi = [
        (
            "trg_transactions_ai",
            "INSERT",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, new_data, db_user, created_at) VALUES ('transactions', 'INSERT', NEW.id, NEW.user_id, json_build_object('id', NEW.id, 'type', NEW.type, 'amount', NEW.amount, 'transaction_date', NEW.transaction_date, 'category_id', NEW.category_id, 'source_wallet_id', NEW.source_wallet_id, 'destination_wallet_id', NEW.destination_wallet_id, 'group_event_id', NEW.group_event_id), current_user, now())",
        ),
        (
            "trg_transactions_au",
            "UPDATE",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, old_data, new_data, db_user, created_at) VALUES ('transactions', 'UPDATE', NEW.id, NEW.user_id, json_build_object('type', OLD.type, 'amount', OLD.amount, 'transaction_date', OLD.transaction_date, 'deleted_at', OLD.deleted_at), json_build_object('type', NEW.type, 'amount', NEW.amount, 'transaction_date', NEW.transaction_date, 'deleted_at', NEW.deleted_at), current_user, now())",
        ),
        (
            "trg_transactions_ad",
            "DELETE",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, old_data, db_user, created_at) VALUES ('transactions', 'DELETE', OLD.id, OLD.user_id, json_build_object('type', OLD.type, 'amount', OLD.amount, 'transaction_date', OLD.transaction_date), current_user, now())",
        ),
        (
            "trg_budgets_ai",
            "INSERT",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, new_data, db_user, created_at) VALUES ('budgets', 'INSERT', NEW.id, NEW.user_id, json_build_object('budget_group', NEW.budget_group, 'year', NEW.year, 'month', NEW.month, 'amount', NEW.amount), current_user, now())",
        ),
        (
            "trg_budgets_au",
            "UPDATE",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, old_data, new_data, db_user, created_at) VALUES ('budgets', 'UPDATE', NEW.id, NEW.user_id, json_build_object('amount', OLD.amount), json_build_object('amount', NEW.amount), current_user, now())",
        ),
        (
            "trg_budgets_ad",
            "DELETE",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, old_data, db_user, created_at) VALUES ('budgets', 'DELETE', OLD.id, OLD.user_id, json_build_object('budget_group', OLD.budget_group, 'amount', OLD.amount), current_user, now())",
        ),
        (
            "trg_wallets_ai",
            "INSERT",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, new_data, db_user, created_at) VALUES ('wallets', 'INSERT', NEW.id, NEW.user_id, json_build_object('name', NEW.name, 'kind', NEW.kind), current_user, now())",
        ),
        (
            "trg_wallets_au",
            "UPDATE",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, old_data, new_data, db_user, created_at) VALUES ('wallets', 'UPDATE', NEW.id, NEW.user_id, json_build_object('name', OLD.name, 'kind', OLD.kind), json_build_object('name', NEW.name, 'kind', NEW.kind), current_user, now())",
        ),
        (
            "trg_wallets_ad",
            "DELETE",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, old_data, db_user, created_at) VALUES ('wallets', 'DELETE', OLD.id, OLD.user_id, json_build_object('name', OLD.name, 'kind', OLD.kind), current_user, now())",
        ),
        (
            "trg_group_events_ai",
            "INSERT",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, new_data, db_user, created_at) VALUES ('group_events', 'INSERT', NEW.id, NEW.user_id, json_build_object('name', NEW.name, 'event_date', NEW.event_date, 'budget_amount', NEW.budget_amount, 'status', NEW.status), current_user, now())",
        ),
        (
            "trg_group_events_au",
            "UPDATE",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, old_data, new_data, db_user, created_at) VALUES ('group_events', 'UPDATE', NEW.id, NEW.user_id, json_build_object('budget_amount', OLD.budget_amount, 'status', OLD.status), json_build_object('budget_amount', NEW.budget_amount, 'status', NEW.status), current_user, now())",
        ),
        (
            "trg_group_events_ad",
            "DELETE",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, old_data, db_user, created_at) VALUES ('group_events', 'DELETE', OLD.id, OLD.user_id, json_build_object('name', OLD.name, 'budget_amount', OLD.budget_amount), current_user, now())",
        ),
        (
            "trg_savings_tx_ai",
            "INSERT",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, new_data, db_user, created_at) VALUES ('savings_transactions', 'INSERT', NEW.id, NEW.user_id, json_build_object('savings_goal_id', NEW.savings_goal_id, 'transaction_id', NEW.transaction_id, 'kind', NEW.kind, 'amount', NEW.amount), current_user, now())",
        ),
        (
            "trg_savings_tx_au",
            "UPDATE",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, old_data, new_data, db_user, created_at) VALUES ('savings_transactions', 'UPDATE', NEW.id, NEW.user_id, json_build_object('kind', OLD.kind, 'amount', OLD.amount), json_build_object('kind', NEW.kind, 'amount', NEW.amount), current_user, now())",
        ),
        (
            "trg_savings_tx_ad",
            "DELETE",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, old_data, db_user, created_at) VALUES ('savings_transactions', 'DELETE', OLD.id, OLD.user_id, json_build_object('savings_goal_id', OLD.savings_goal_id, 'kind', OLD.kind, 'amount', OLD.amount), current_user, now())",
        ),
        (
            "trg_invest_tx_ai",
            "INSERT",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, new_data, db_user, created_at) VALUES ('investment_transactions', 'INSERT', NEW.id, NEW.user_id, json_build_object('investment_id', NEW.investment_id, 'transaction_id', NEW.transaction_id, 'amount', NEW.amount), current_user, now())",
        ),
        (
            "trg_invest_tx_au",
            "UPDATE",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, old_data, new_data, db_user, created_at) VALUES ('investment_transactions', 'UPDATE', NEW.id, NEW.user_id, json_build_object('amount', OLD.amount), json_build_object('amount', NEW.amount), current_user, now())",
        ),
        (
            "trg_invest_tx_ad",
            "DELETE",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, old_data, db_user, created_at) VALUES ('investment_transactions', 'DELETE', OLD.id, OLD.user_id, json_build_object('investment_id', OLD.investment_id, 'amount', OLD.amount), current_user, now())",
        ),
        (
            "trg_user_settings_ai",
            "INSERT",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, new_data, db_user, created_at) VALUES ('user_settings', 'INSERT', NEW.id, NEW.user_id, json_build_object('allowance_day', NEW.allowance_day, 'default_cigarette_price', NEW.default_cigarette_price), current_user, now())",
        ),
        (
            "trg_user_settings_au",
            "UPDATE",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, old_data, new_data, db_user, created_at) VALUES ('user_settings', 'UPDATE', NEW.id, NEW.user_id, json_build_object('allowance_day', OLD.allowance_day, 'default_cigarette_price', OLD.default_cigarette_price), json_build_object('allowance_day', NEW.allowance_day, 'default_cigarette_price', NEW.default_cigarette_price), current_user, now())",
        ),
        (
            "trg_user_settings_ad",
            "DELETE",
            "INSERT INTO public.audit_logs (table_name, action, row_id, user_id, old_data, db_user, created_at) VALUES ('user_settings', 'DELETE', OLD.id, OLD.user_id, json_build_object('allowance_day', OLD.allowance_day), current_user, now())",
        ),
    ];

    for (name, event, body) in fungsi {
        // Trigger DELETE tidak punya NEW; kembalikan OLD agar baris lama tetap valid.
        let kembali = if event == "DELETE" { "OLD" } else { "NEW" };

        db.query(db::sqlx::AssertSqlSafe(format!(
            "CREATE OR REPLACE FUNCTION public.{name}_fn() RETURNS trigger LANGUAGE plpgsql SET search_path = '' AS $$ BEGIN {body}; RETURN {kembali}; END; $$"
        )))
        .unprepared()
        .await?;
    }

    // Pastikan tidak ada fungsi trigger audit yang masih memakai search_path pemanggil.
    let tersisa: i64 = db
        .query(
            "SELECT count(*) FROM pg_catalog.pg_proc p JOIN pg_catalog.pg_namespace n ON n.oid = p.pronamespace WHERE n.nspname = 'public' AND p.proname LIKE 'trg\\_%\\_fn' AND NOT EXISTS (SELECT 1 FROM unnest(coalesce(p.proconfig, '{}')) AS c WHERE c LIKE 'search_path=%')",
        )
        .scalar()
        .await?
        .unwrap_or(0);

    if tersisa > 0 {
        return Err(laravel::Error::msg(format!(
            "masih ada {tersisa} fungsi trigger audit tanpa search_path tetap"
        )));
    }

    Ok(())
}
