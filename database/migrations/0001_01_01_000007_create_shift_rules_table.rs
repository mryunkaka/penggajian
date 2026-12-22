use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shift_rules", |table| {
            table.id();
            table.foreign_id("unit_id").constrained().cascade_on_delete();
            table.string("scope_type").length(20);
            table.string("jabatan").default("");
            table.integer("shift_code");
            table.time("jam_masuk");
            table.time("jam_keluar");
            table.timestamps();
            table.unique(["unit_id", "scope_type", "jabatan", "shift_code"]);
            table.index("unit_id");
        })
        .await
}
