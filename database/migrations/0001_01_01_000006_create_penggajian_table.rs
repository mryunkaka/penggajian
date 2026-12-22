use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("penggajian", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.date("tanggal_awal_gaji");
            table.date("tanggal_akhir_gaji");
            table.big_integer("gaji_bersih").default(0);
            table.big_integer("gaji_pokok").default(0);
            table.big_integer("gaji_kotor").default(0);
            table.big_integer("tunjangan_bbm").default(0);
            table.big_integer("tunjangan_makan").default(0);
            table.big_integer("tunjangan_jabatan").default(0);
            table.big_integer("tunjangan_kehadiran").default(0);
            table.big_integer("tunjangan_lainnya").default(0);
            table.big_integer("lembur").default(0);
            table.big_integer("potongan_kehadiran").default(0);
            table.big_integer("potongan_khusus").default(0);
            table.big_integer("potongan_ijin").default(0);
            table.big_integer("potongan_terlambat").default(0);
            table.big_integer("pot_bpjs_jht").default(0);
            table.big_integer("pot_bpjs_kes").default(0);
            table.big_integer("total_potongan").default(0);
            table.timestamps();
            table.index("user_id");
        })
        .await
}
