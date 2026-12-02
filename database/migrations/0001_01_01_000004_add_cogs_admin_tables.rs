use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("graders").await? {
        tx.schema()
            .create("graders", |table| {
                table.id();
                table.string("address");
                table.text("memo").nullable();
                table.boolean("enabled").default(true);
                table.integer("priority").default(0);
                table.timestamps();
            })
            .await?;
    }

    if !tx.schema().has_table("login_logs").await? {
        tx.schema()
            .create("login_logs", |table| {
                table.id();
                table.integer("user_id").index();
                table.string("ip").nullable();
                table.text("user_agent").nullable();
                table.integer("logged_at").default(0);
                table.timestamps();
            })
            .await?;
    }

    Ok(())
}
