use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_column("users", "user_style").await? {
        tx.schema()
            .alter("users", |table| {
                table.string("user_style").nullable();
            })
            .await?;
    }
    if !tx.schema().has_column("users", "wallpaper").await? {
        tx.schema()
            .alter("users", |table| {
                table.string("wallpaper").nullable();
            })
            .await?;
    }
    if !tx.schema().has_column("users", "navbar_dark").await? {
        tx.schema()
            .alter("users", |table| {
                table.boolean("navbar_dark").default(false);
            })
            .await?;
    }
    Ok(())
}
