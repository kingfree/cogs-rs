use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_column("users", "registered_at").await? {
        tx.schema()
            .alter("users", |table| {
                table.integer("registered_at").nullable();
            })
            .await?;
    }
    Ok(())
}
