use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("master_gaji", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.decimal("gaji_pokok", 12, 2).default(0.00);
            table.decimal("tunjangan_bbm", 12, 2).default(0.00);
            table.decimal("tunjangan_makan", 12, 2).default(0.00);
            table.decimal("tunjangan_jabatan", 12, 2).default(0.00);
            table.decimal("tunjangan_kehadiran", 12, 2).default(0.00);
            table.decimal("tunjangan_lainnya", 12, 2).default(0.00);
            table.decimal("potongan_terlambat", 12, 2).default(0.00);
            table.decimal("pot_bpjs_jht", 12, 2).default(0.00);
            table.decimal("pot_bpjs_kes", 12, 2).default(0.00);
            table.timestamps();
            table.big_integer("potongan_alpa").nullable();
            table.index("user_id");
        })
        .await
}
