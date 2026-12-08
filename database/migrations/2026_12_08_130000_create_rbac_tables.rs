use laravel::db::AnyTransaction;

/// RBAC: peran, izin, dan penghubungnya. Setiap pengguna punya satu peran.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("roles", |table| {
            table.id();
            table.string("name").unique();
            table.string("label");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("permissions", |table| {
            table.id();
            table.string("name").unique();
            table.string("label");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("permission_role", |table| {
            table.id();
            table.foreign_id("role_id").references("roles").cascade_on_delete();
            table
                .foreign_id("permission_id")
                .references("permissions")
                .cascade_on_delete();
            table.unique(["role_id", "permission_id"]);
        })
        .await?;

    tx.schema()
        .alter("users", |table| {
            table.foreign_id("role_id").nullable().references("roles");
        })
        .await?;

    // Peran dan izin bawaan.
    tx.query("INSERT INTO roles (name, label, created_at, updated_at) VALUES ('admin', 'Administrator', NOW(), NOW()), ('user', 'Pengguna', NOW(), NOW())")
        .statement()
        .await?;

    tx.query("INSERT INTO permissions (name, label, created_at, updated_at) VALUES ('finance.manage', 'Mengelola data keuangan', NOW(), NOW()), ('audit.view', 'Melihat log audit', NOW(), NOW()), ('user.manage', 'Mengelola pengguna dan peran', NOW(), NOW())")
        .statement()
        .await?;

    // Admin mendapat semua izin.
    tx.query("INSERT INTO permission_role (role_id, permission_id) SELECT r.id, p.id FROM roles r CROSS JOIN permissions p WHERE r.name = 'admin'")
        .statement()
        .await?;

    // Pengguna biasa hanya boleh mengelola data keuangannya sendiri.
    tx.query("INSERT INTO permission_role (role_id, permission_id) SELECT r.id, p.id FROM roles r JOIN permissions p ON p.name = 'finance.manage' WHERE r.name = 'user'")
        .statement()
        .await?;

    // Pengguna yang sudah ada menjadi pengguna biasa.
    tx.query("UPDATE users SET role_id = (SELECT id FROM roles WHERE name = 'user') WHERE role_id IS NULL")
        .statement()
        .await?;

    Ok(())
}
