use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("username").unique();
            table.string("name");
            table.string("email").unique();
            table.string("real_name").nullable();
            table.text("memo").nullable();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.string("legacy_password").nullable();
            table.remember_token();
            table.boolean("is_admin").default(false);
            table.integer("read_force").default(0);
            table.integer("accepted").default(0);
            table.integer("submitted").default(0);
            table.integer("grade").default(0);
            table.integer("group_id").default(1);
            table.string("last_ip").nullable();
            table.string("password_tip").nullable();
            table.string("password_tip_answer").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.big_integer("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await
}
