use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("units", |table| {
            table.id();
            table.string("nama_unit");
            table.text("alamat_unit").nullable();
            table.string("no_hp_unit").nullable();
            table.string("logo_unit").nullable();
            table.integer("toleransi_terlambat_menit").default(0);
            table.integer("hari_mulai_periode").default(26);
            table.integer("hari_akhir_periode").default(25);
            table.timestamps();
            table.big_integer("potongan_alpa").unsigned().default(0);
            table.date_time("subscription_expires_at").nullable();
            table.date_time("subscription_locked_at").nullable();
            table.text("subscription_notes").nullable();
        })
        .await
}
