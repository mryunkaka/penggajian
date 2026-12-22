use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subscription_requests", |table| {
            table.id();
            table.foreign_id("unit_id").constrained().cascade_on_delete();
            table.string("requested_by").nullable();
            table.string("contact").nullable();
            table.string("duration_code").length(50);
            table.string("duration_label").length(100);
            table.string("proof_path");
            table.string("status").length(30).default("pending");
            table.text("admin_notes").nullable();
            table.big_integer("approved_by").unsigned().nullable();
            table.date_time("approved_at").nullable();
            table.big_integer("rejected_by").unsigned().nullable();
            table.date_time("rejected_at").nullable();
            table.date_time("starts_at").nullable();
            table.date_time("expires_at").nullable();
            table.date_time("created_at");
            table.date_time("updated_at");
            table.index("unit_id");
            table.index("status");
        })
        .await
}
