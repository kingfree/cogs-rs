use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("mails").await? {
        tx.schema()
            .create("mails", |table| {
                table.id();
                table.integer("from_id").index();
                table.integer("to_id").index();
                table.integer("sent_at").default(0);
                table.boolean("read").default(false);
                table.string("title");
                table.long_text("body").nullable();
                table.timestamps();
            })
            .await?;
    }
    Ok(())
}
