use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::{payroll as salary, period};
use crate::models::User;

#[derive(db::FromRow, Serialize)]
struct PayrollRow {
    id: i64,
    name: String,
    tanggal_awal_gaji: String,
    tanggal_akhir_gaji: String,
    gaji_bersih: i64,
    total_potongan: i64,
}

#[derive(db::FromRow)]
struct PayrollSource {
    user_id: i64,
    gaji_pokok: f64,
    tunjangan_bbm: f64,
    tunjangan_makan: f64,
    tunjangan_jabatan: f64,
    tunjangan_kehadiran: f64,
    tunjangan_lainnya: f64,
    potongan_terlambat: f64,
    potongan_alpa: f64,
    pot_bpjs_jht: f64,
    pot_bpjs_kes: f64,
    hadir: i64,
    alpa: i64,
    total_terlambat: i64,
    lembur: f64,
    potongan_ijin: f64,
    potongan_khusus: f64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct GeneratePayroll {
    #[validate(required, min_value(1), max_value(12))]
    month: i32,
    #[validate(required, min_value(2000), max_value(2100))]
    year: i32,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let unit_id = user.unit_id as i64;
    let payroll = db::query!(
        "SELECT p.id, u.name, DATE_FORMAT(p.tanggal_awal_gaji, '%Y-%m-%d') AS tanggal_awal_gaji, DATE_FORMAT(p.tanggal_akhir_gaji, '%Y-%m-%d') AS tanggal_akhir_gaji, p.gaji_bersih, p.total_potongan FROM penggajian p JOIN users u ON u.id = p.user_id WHERE u.unit_id = {unit_id} ORDER BY p.id DESC LIMIT 100"
    )
    .select_as::<PayrollRow>()
    .await?;

    Ok(inertia::render("Payroll/Index", props! { payroll }))
}

pub async fn generate(user: Authenticated<User>, Valid(form): Valid<GeneratePayroll>) -> laravel::Result<Redirect> {
    let unit_id = user.unit_id as i64;
    let unit = db::query!("SELECT hari_mulai_periode, hari_akhir_periode FROM units WHERE id = {unit_id}")
        .select_one()
        .await?
        .or_abort(404)?;
    let start_day: i32 = unit.try_get("hari_mulai_periode")?;
    let end_day: i32 = unit.try_get("hari_akhir_periode")?;
    let Some((start_date, end_date)) = period::closing_period(form.month, form.year, start_day, end_day) else {
        laravel::validation::invalid!(month => "Periode tidak valid.");
    };

    db::query!(
        "INSERT INTO master_gaji (user_id, gaji_pokok, tunjangan_bbm, tunjangan_makan, tunjangan_jabatan, tunjangan_kehadiran, tunjangan_lainnya, potongan_terlambat, pot_bpjs_jht, pot_bpjs_kes, created_at, updated_at)
         SELECT DISTINCT u.id, 1500000, 0, 0, 0, 0, 0, 1000, 0, 0, NOW(), NOW()
         FROM users u
         JOIN absensi a ON a.user_id = u.id AND a.tanggal BETWEEN {start_date} AND {end_date}
         WHERE u.unit_id = {unit_id} AND u.role <> 'owner'
           AND NOT EXISTS (SELECT 1 FROM master_gaji m WHERE m.user_id = u.id)
           AND NOT EXISTS (SELECT 1 FROM penggajian p WHERE p.user_id = u.id AND p.tanggal_awal_gaji = {start_date} AND p.tanggal_akhir_gaji = {end_date})"
    )
    .insert()
    .await?;

    let employees = db::query!(
        "SELECT u.id AS user_id,
            COALESCE(m.gaji_pokok, 1500000) + 0.0 AS gaji_pokok,
            COALESCE(m.tunjangan_bbm, 0) + 0.0 AS tunjangan_bbm,
            COALESCE(m.tunjangan_makan, 0) + 0.0 AS tunjangan_makan,
            COALESCE(m.tunjangan_jabatan, 0) + 0.0 AS tunjangan_jabatan,
            COALESCE(m.tunjangan_kehadiran, 0) + 0.0 AS tunjangan_kehadiran,
            COALESCE(m.tunjangan_lainnya, 0) + 0.0 AS tunjangan_lainnya,
            COALESCE(m.potongan_terlambat, 1000) + 0.0 AS potongan_terlambat,
            COALESCE(m.potongan_alpa, un.potongan_alpa, 0) + 0.0 AS potongan_alpa,
            COALESCE(m.pot_bpjs_jht, 0) + 0.0 AS pot_bpjs_jht,
            COALESCE(m.pot_bpjs_kes, 0) + 0.0 AS pot_bpjs_kes,
            COALESCE(a.hadir, 0) AS hadir,
            COALESCE(a.alpa, 0) AS alpa,
            COALESCE(a.total_terlambat, 0) AS total_terlambat,
            COALESCE(a.lembur, 0) + 0.0 AS lembur,
            COALESCE(a.potongan_ijin, 0) + 0.0 AS potongan_ijin,
            COALESCE(a.potongan_khusus, 0) + 0.0 AS potongan_khusus
         FROM users u
         JOIN units un ON un.id = u.unit_id
         LEFT JOIN master_gaji m ON m.user_id = u.id
         LEFT JOIN (
             SELECT user_id,
                 COUNT(*) AS total_absensi,
                 SUM(status = 'hadir') AS hadir,
                 SUM(status = 'alpa') AS alpa,
                 SUM(total_menit_terlambat) AS total_terlambat,
                 SUM(lembur) AS lembur,
                 SUM(potongan_ijin) AS potongan_ijin,
                 SUM(potongan_khusus) AS potongan_khusus
             FROM absensi
             WHERE tanggal BETWEEN {start_date} AND {end_date}
             GROUP BY user_id
         ) a ON a.user_id = u.id
         WHERE u.unit_id = {unit_id} AND u.role <> 'owner'
           AND COALESCE(a.total_absensi, 0) > 0
           AND NOT EXISTS (
               SELECT 1 FROM penggajian p
               WHERE p.user_id = u.id
                 AND p.tanggal_awal_gaji = {start_date}
                 AND p.tanggal_akhir_gaji = {end_date}
           )
         ORDER BY u.name, u.id"
    )
    .select_as::<PayrollSource>()
    .await?;

    if employees.is_empty() {
        laravel::validation::invalid!(month => "Tidak ada payroll baru untuk periode ini.");
    }

    let processed = employees.len();
    for employee in employees {
        let calculated = salary::calculate_salary(salary::PayrollInputs {
            user_id: employee.user_id as u64,
            tanggal_awal_gaji: start_date.clone(),
            tanggal_akhir_gaji: end_date.clone(),
            gaji_pokok: employee.gaji_pokok,
            tunjangan_bbm: employee.tunjangan_bbm,
            tunjangan_makan_per_hadir: employee.tunjangan_makan,
            tunjangan_jabatan_per_hadir: employee.tunjangan_jabatan,
            tunjangan_kehadiran: employee.tunjangan_kehadiran,
            tunjangan_lainnya: employee.tunjangan_lainnya,
            potongan_terlambat_per_menit: employee.potongan_terlambat,
            potongan_alpa_per_hari: employee.potongan_alpa,
            pot_bpjs_jht: employee.pot_bpjs_jht,
            pot_bpjs_kes: employee.pot_bpjs_kes,
            hadir: employee.hadir,
            alpa: employee.alpa,
            total_terlambat: employee.total_terlambat,
            lembur: employee.lembur,
            potongan_ijin: employee.potongan_ijin,
            potongan_khusus: employee.potongan_khusus,
        });

        db::query!(
            "INSERT INTO penggajian (user_id, tanggal_awal_gaji, tanggal_akhir_gaji, gaji_bersih, gaji_pokok, gaji_kotor, tunjangan_bbm, tunjangan_makan, tunjangan_jabatan, tunjangan_kehadiran, tunjangan_lainnya, lembur, potongan_kehadiran, potongan_khusus, potongan_ijin, potongan_terlambat, pot_bpjs_jht, pot_bpjs_kes, total_potongan, created_at, updated_at) VALUES ({calculated.user_id}, {calculated.tanggal_awal_gaji}, {calculated.tanggal_akhir_gaji}, {calculated.gaji_bersih}, {calculated.gaji_pokok}, {calculated.gaji_kotor}, {calculated.tunjangan_bbm}, {calculated.tunjangan_makan}, {calculated.tunjangan_jabatan}, {calculated.tunjangan_kehadiran}, {calculated.tunjangan_lainnya}, {calculated.lembur}, {calculated.potongan_kehadiran}, {calculated.potongan_khusus}, {calculated.potongan_ijin}, {calculated.potongan_terlambat}, {calculated.pot_bpjs_jht}, {calculated.pot_bpjs_kes}, {calculated.total_potongan}, NOW(), NOW())"
        )
        .insert()
        .await?;
    }

    let target_id = format!("{start_date}|{end_date}");
    let context = format!(
        "{{\"month\":{},\"year\":{},\"processed\":{processed}}}",
        form.month, form.year
    );
    db::query!(
        "INSERT INTO activity_logs (user_id, unit_id, action, target_type, target_id, description, context_json, occurred_at, created_at, updated_at) VALUES ({user.id}, {unit_id}, 'generate_penggajian', 'penggajian', {target_id}, 'Generate penggajian berhasil dijalankan.', {context}, NOW(), NOW(), NOW())"
    )
    .insert()
    .await?;

    Ok(Redirect::to("/payroll"))
}
