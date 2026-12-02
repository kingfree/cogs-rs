use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name").unique();
            table.text("memo").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("user_groups", |table| {
            table.id();
            table.string("name").unique();
            table.text("memo").nullable();
            table.integer("admin_user_id").default(0);
            table.integer("parent_id").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("problems", |table| {
            table.id();
            table.string("name").unique();
            table.string("filename").unique();
            table.long_text("detail").nullable();
            table.integer("read_force").default(0);
            table.boolean("submittable").default(true);
            table.integer("last_ac_user_id").default(0);
            table.integer("added_at").default(0);
            table.integer("author_id").default(1);
            table.integer("data_count").default(0);
            table.integer("submit_count").default(0);
            table.integer("accept_count").default(0);
            table.integer("time_limit").default(1000);
            table.integer("difficulty").default(0);
            table.integer("memory_limit").nullable();
            table.integer("plugin").default(1);
            table.integer("group_id").default(1);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("problem_tags", |table| {
            table.id();
            table.integer("problem_id").index();
            table.integer("category_id").index();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("comments", |table| {
            table.id();
            table.integer("problem_id").index();
            table.integer("user_id").index();
            table.long_text("detail").nullable();
            table.integer("posted_at").default(0);
            table.boolean("show_code").default(false);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("submissions", |table| {
            table.id();
            table.integer("problem_id").index();
            table.integer("user_id").index();
            table.integer("language").default(1);
            table.long_text("result").nullable();
            table.integer("score").default(0);
            table.integer("memory").default(0);
            table.integer("accepted").default(0);
            table.integer("submitted_at").default(0);
            table.string("ip").nullable();
            table.integer("runtime").default(0);
            table.string("source_path").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("contest_series", |table| {
            table.id();
            table.string("name").unique();
            table.text("contains").nullable();
            table.integer("owner_id").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("contest_rounds", |table| {
            table.id();
            table.integer("series_id").index();
            table.long_text("intro").nullable();
            table.integer("start_time").default(0);
            table.integer("end_time").default(0);
            table.integer("show_score").default(0);
            table.integer("read_force").default(0);
            table.integer("group_id").default(1);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("contest_scores", |table| {
            table.id();
            table.integer("round_id").index();
            table.integer("user_id").index();
            table.integer("problem_id").index();
            table.integer("submitted_at").default(0);
            table.integer("language").default(0);
            table.integer("score").default(0);
            table.long_text("result").nullable();
            table.integer("memory").default(0);
            table.integer("runtime").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("pages", |table| {
            table.id();
            table.integer("user_id").index();
            table.integer("posted_at").default(0);
            table.integer("edited_at").default(0);
            table.string("title");
            table.integer("read_force").default(0);
            table.integer("group_id").default(0);
            table.long_text("body");
            table.timestamps();
        })
        .await?;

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

    tx.schema()
        .create("settings", |table| {
            table.id();
            table.string("name").unique();
            table.long_text("value").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("privileges", |table| {
            table.id();
            table.integer("user_id").index();
            table.integer("privilege").default(0);
            table.boolean("enabled").default(false);
            table.timestamps();
        })
        .await
}
