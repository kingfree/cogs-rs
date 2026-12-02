use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("contest_scores", |table| {
            table.unique(["round_id", "user_id", "problem_id"]);
        })
        .await?;
    tx.schema()
        .alter("problem_tags", |table| {
            table.unique(["problem_id", "category_id"]);
        })
        .await?;
    tx.schema()
        .alter("privileges", |table| {
            table.unique(["user_id", "privilege"]);
        })
        .await?;
    tx.schema()
        .alter("submissions", |table| {
            table.index(["user_id", "problem_id", "accepted"]);
        })
        .await?;
    tx.schema()
        .alter("comments", |table| {
            table.index(["page_id"]);
        })
        .await?;
    tx.schema()
        .alter("mails", |table| {
            table.index(["to_id", "read"]);
        })
        .await?;
    tx.schema()
        .alter("contest_rounds", |table| {
            table.index(["start_time", "end_time"]);
        })
        .await?;
    Ok(())
}
