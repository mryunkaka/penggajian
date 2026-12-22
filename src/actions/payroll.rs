#[derive(Debug, Clone)]
pub struct PayrollInputs {
    pub user_id: u64,
    pub tanggal_awal_gaji: String,
    pub tanggal_akhir_gaji: String,
    pub gaji_pokok: f64,
    pub tunjangan_bbm: f64,
    pub tunjangan_makan_per_hadir: f64,
    pub tunjangan_jabatan_per_hadir: f64,
    pub tunjangan_kehadiran: f64,
    pub tunjangan_lainnya: f64,
    pub potongan_terlambat_per_menit: f64,
    pub potongan_alpa_per_hari: f64,
    pub pot_bpjs_jht: f64,
    pub pot_bpjs_kes: f64,
    pub hadir: i64,
    pub alpa: i64,
    pub total_terlambat: i64,
    pub lembur: f64,
    pub potongan_ijin: f64,
    pub potongan_khusus: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayrollBreakdown {
    pub user_id: u64,
    pub tanggal_awal_gaji: String,
    pub tanggal_akhir_gaji: String,
    pub gaji_pokok: i64,
    pub gaji_kotor: i64,
    pub gaji_bersih: i64,
    pub tunjangan_bbm: i64,
    pub tunjangan_makan: i64,
    pub tunjangan_jabatan: i64,
    pub tunjangan_kehadiran: i64,
    pub tunjangan_lainnya: i64,
    pub lembur: i64,
    pub potongan_kehadiran: i64,
    pub potongan_khusus: i64,
    pub potongan_ijin: i64,
    pub potongan_terlambat: i64,
    pub pot_bpjs_jht: i64,
    pub pot_bpjs_kes: i64,
    pub total_potongan: i64,
    pub hadir: i64,
    pub alpa: i64,
    pub potongan_alpa_per_hari: i64,
    pub total_terlambat: i64,
}

pub fn calculate_salary(input: PayrollInputs) -> PayrollBreakdown {
    let tunjangan_makan = input.tunjangan_makan_per_hadir * input.hadir as f64;
    let tunjangan_jabatan = input.tunjangan_jabatan_per_hadir * input.hadir as f64;
    let potongan_kehadiran = input.potongan_alpa_per_hari * input.alpa as f64;
    let potongan_terlambat = input.potongan_terlambat_per_menit * input.total_terlambat as f64;
    let gaji_kotor = input.gaji_pokok
        + input.tunjangan_bbm
        + tunjangan_makan
        + tunjangan_jabatan
        + input.tunjangan_kehadiran
        + input.tunjangan_lainnya
        + input.lembur;
    let total_potongan = potongan_kehadiran
        + input.potongan_ijin
        + input.potongan_khusus
        + potongan_terlambat
        + input.pot_bpjs_jht
        + input.pot_bpjs_kes;

    PayrollBreakdown {
        user_id: input.user_id,
        tanggal_awal_gaji: input.tanggal_awal_gaji,
        tanggal_akhir_gaji: input.tanggal_akhir_gaji,
        gaji_pokok: input.gaji_pokok.round() as i64,
        gaji_kotor: gaji_kotor.round() as i64,
        gaji_bersih: (gaji_kotor - total_potongan).round() as i64,
        tunjangan_bbm: input.tunjangan_bbm.round() as i64,
        tunjangan_makan: tunjangan_makan.round() as i64,
        tunjangan_jabatan: tunjangan_jabatan.round() as i64,
        tunjangan_kehadiran: input.tunjangan_kehadiran.round() as i64,
        tunjangan_lainnya: input.tunjangan_lainnya.round() as i64,
        lembur: input.lembur.round() as i64,
        potongan_kehadiran: potongan_kehadiran.round() as i64,
        potongan_khusus: input.potongan_khusus.round() as i64,
        potongan_ijin: input.potongan_ijin.round() as i64,
        potongan_terlambat: potongan_terlambat.round() as i64,
        pot_bpjs_jht: input.pot_bpjs_jht.round() as i64,
        pot_bpjs_kes: input.pot_bpjs_kes.round() as i64,
        total_potongan: total_potongan.round() as i64,
        hadir: input.hadir,
        alpa: input.alpa,
        potongan_alpa_per_hari: input.potongan_alpa_per_hari.round() as i64,
        total_terlambat: input.total_terlambat,
    }
}
