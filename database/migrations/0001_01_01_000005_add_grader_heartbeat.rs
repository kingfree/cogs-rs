use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("graders").await?
        && !tx.schema().has_column("graders", "last_heartbeat_at").await? {
            tx.schema()
                .alter("graders", |table| {
                    table.integer("last_heartbeat_at").nullable();
                    table.integer("pid").nullable();
                    table.string("last_error").nullable();
                })
                .await?;
        }

    Ok(())
}
