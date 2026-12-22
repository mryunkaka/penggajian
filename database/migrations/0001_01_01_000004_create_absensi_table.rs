use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("absensi", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.big_integer("shift").unsigned().nullable();
            table.date("tanggal").nullable();
            table.string("status").nullable();
            table.time("jam_masuk").nullable();
            table.time("jam_keluar").nullable();
            table.integer("total_menit_terlambat").default(0);
            table.big_integer("jumlah_potongan").default(0);
            table.string("keterangan_potongan").nullable();
            table.big_integer("lembur").default(0);
            table.string("keterangan_lembur").nullable();
            table.big_integer("potongan_kehadiran").default(0);
            table.string("keterangan_kehadiran").nullable();
            table.big_integer("potongan_ijin").default(0);
            table.string("keterangan_ijin").nullable();
            table.big_integer("potongan_khusus").default(0);
            table.string("keterangan_khusus").nullable();
            table.timestamps();
            table.index("user_id");
        })
        .await
}
