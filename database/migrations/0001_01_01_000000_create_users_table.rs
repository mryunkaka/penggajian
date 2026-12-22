use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.string("password");
            table.text("two_factor_secret");
            table.text("two_factor_recovery_codes");
            table.timestamp("two_factor_confirmed_at");
            table.string("no_hp").nullable();
            table.string("kode_absensi").length(100).nullable();
            table.text("alamat").nullable();
            table.string("foto").nullable();
            table.date("tanggal_lahir").nullable();
            table.string("tempat_lahir").nullable();
            table.enumeration("jenis_kelamin", ["Laki-laki", "Perempuan"]).nullable();
            table.string("agama").nullable();
            table.string("status_perkawinan").nullable();
            table.string("nik").nullable();
            table.string("npwp").nullable();
            table.string("jabatan").nullable();
            table.integer("toleransi_terlambat_menit").nullable();
            table.integer("default_shift").nullable();
            table.time("jam_masuk_default").nullable();
            table.time("jam_keluar_default").nullable();
            table.string("role").default("karyawan");
            table.foreign_id("unit_id").constrained().cascade_on_delete();
            table.date("tanggal_bergabung").nullable();
            table.date("tanggal_resign").nullable();
            table.remember_token();
            table.string("session_login_token").nullable();
            table.timestamps();
            table.unique(["unit_id", "kode_absensi"]);
            table.index("unit_id");
        })
        .await
}
