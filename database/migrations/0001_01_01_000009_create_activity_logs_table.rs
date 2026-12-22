use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("activity_logs", |table| {
            table.id();
            table.big_integer("user_id").unsigned().nullable();
            table.big_integer("unit_id").unsigned().nullable();
            table.string("session_token").nullable();
            table.string("action").length(80);
            table.string("target_type").length(80).default("");
            table.string("target_id").length(100).nullable();
            table.text("description");
            table.long_text("context_json").nullable();
            table.string("ip_address").length(45).nullable();
            table.string("user_agent").nullable();
            table.date_time("occurred_at");
            table.timestamps();
            table.index("user_id");
            table.index("unit_id");
            table.index("action");
            table.index("occurred_at");
        })
        .await
}
