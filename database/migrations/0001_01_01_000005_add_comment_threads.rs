use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_column("comments", "parent_id").await? {
        tx.schema()
            .alter("comments", |table| {
                table.integer("parent_id").default(0);
            })
            .await?;
    }
    if !tx.schema().has_column("comments", "page_id").await? {
        tx.schema()
            .alter("comments", |table| {
                table.integer("page_id").default(0);
            })
            .await?;
    }
    Ok(())
}
