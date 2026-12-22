use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::attendance as rules;
use crate::models::User;

#[derive(db::FromRow, Serialize)]
struct AttendanceRow {
    id: i64,
    name: String,
    tanggal: Option<String>,
    status: Option<String>,
    jam_masuk: Option<String>,
    jam_keluar: Option<String>,
    total_menit_terlambat: i32,
}

#[derive(db::FromRow, Serialize)]
struct EmployeeOption {
    id: i64,
    name: String,
}

#[derive(db::FromRow)]
struct AttendanceEmployee {
    id: i64,
    jabatan: Option<String>,
    default_shift: Option<i32>,
    jam_masuk_default: Option<String>,
    potongan_terlambat: f64,
    toleransi_terlambat_menit: i32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewAttendance {
    #[validate(required)]
    user_id: i64,
    #[validate(required, date)]
    tanggal: String,
    #[validate(required, one_of(["hadir", "sakit", "izin", "cuti", "alpa", "wfh", "off"]))]
    status: String,
    shift: Option<i32>,
    jam_masuk: Option<String>,
    jam_keluar: Option<String>,
    #[validate(min_value(0))]
    lembur: i64,
    keterangan_lembur: Option<String>,
    #[validate(min_value(0))]
    potongan_kehadiran: i64,
    keterangan_kehadiran: Option<String>,
    #[validate(min_value(0))]
    potongan_ijin: i64,
    keterangan_ijin: Option<String>,
    #[validate(min_value(0))]
    potongan_khusus: i64,
    keterangan_potongan: Option<String>,
    keterangan_khusus: Option<String>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let unit_id = user.unit_id as i64;
    let attendance = db::query!(
        "SELECT a.id, u.name, DATE_FORMAT(a.tanggal, '%Y-%m-%d') AS tanggal, a.status, TIME_FORMAT(a.jam_masuk, '%H:%i') AS jam_masuk, TIME_FORMAT(a.jam_keluar, '%H:%i') AS jam_keluar, a.total_menit_terlambat FROM absensi a JOIN users u ON u.id = a.user_id WHERE u.unit_id = {unit_id} ORDER BY a.tanggal DESC, a.id DESC LIMIT 100"
    )
    .select_as::<AttendanceRow>()
    .await?;

    Ok(inertia::render("Attendance/Index", props! { attendance }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    let unit_id = user.unit_id as i64;
    let employees: Vec<EmployeeOption> =
        db::query!("SELECT id, name FROM users WHERE unit_id = {unit_id} AND role <> 'owner' ORDER BY name, id")
            .select_as()
            .await?;
    Ok(inertia::render("Attendance/Create", props! { employees }))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewAttendance>) -> laravel::Result<Redirect> {
    if form
        .jam_masuk
        .as_deref()
        .is_some_and(|time| !rules::is_valid_time(time))
    {
        laravel::validation::invalid!(jam_masuk => "Jam masuk harus menggunakan format HH:MM.");
    }
    if form
        .jam_keluar
        .as_deref()
        .is_some_and(|time| !rules::is_valid_time(time))
    {
        laravel::validation::invalid!(jam_keluar => "Jam keluar harus menggunakan format HH:MM.");
    }
    if form.shift.is_some_and(|shift| !(1..=20).contains(&shift)) {
        laravel::validation::invalid!(shift => "Shift harus berada di antara 1 dan 20.");
    }

    let unit_id = user.unit_id as i64;
    let employee = db::query!(
        "SELECT u.id, u.jabatan, u.default_shift,
            TIME_FORMAT(u.jam_masuk_default, '%H:%i') AS jam_masuk_default,
            COALESCE(mg.potongan_terlambat, 1000) + 0.0 AS potongan_terlambat,
            COALESCE(u.toleransi_terlambat_menit, un.toleransi_terlambat_menit, 0) AS toleransi_terlambat_menit
         FROM users u
         JOIN units un ON un.id = u.unit_id
         LEFT JOIN master_gaji mg ON mg.user_id = u.id
         WHERE u.id = {form.user_id} AND u.unit_id = {unit_id} AND u.role <> 'owner'
         ORDER BY mg.id LIMIT 1"
    )
    .select_one_as::<AttendanceEmployee>()
    .await?
    .or_abort(404)?;

    let shift = form.shift.or(employee.default_shift);
    let scheduled_start = match shift {
        Some(shift_code) => {
            let job = employee.jabatan.as_deref().unwrap_or_default();
            let row = db::query!(
                "SELECT TIME_FORMAT(jam_masuk, '%H:%i') AS scheduled_start
                 FROM shift_rules
                 WHERE unit_id = {unit_id} AND shift_code = {shift_code}
                   AND (scope_type = 'global' OR (scope_type = 'jabatan' AND jabatan = {job}))
                 ORDER BY (scope_type = 'jabatan') DESC LIMIT 1"
            )
            .select_one()
            .await?;
            match row {
                Some(row) => row.try_get("scheduled_start")?,
                None => employee.jam_masuk_default.clone(),
            }
        }
        None => employee.jam_masuk_default.clone(),
    };

    let total_menit_terlambat = rules::calculate_late_from_record(
        Some(&form.status),
        form.jam_masuk.as_deref(),
        shift,
        employee.jabatan.as_deref(),
        Some(employee.toleransi_terlambat_menit),
        scheduled_start.as_deref(),
    );
    let jumlah_potongan = (total_menit_terlambat as f64 * employee.potongan_terlambat).round() as i64;
    let jam_masuk = form.jam_masuk.map(|time| format!("{time}:00"));
    let jam_keluar = form.jam_keluar.map(|time| format!("{time}:00"));
    let empty = String::new();
    let keterangan_lembur = form.keterangan_lembur.as_deref().unwrap_or(&empty);
    let keterangan_kehadiran = form.keterangan_kehadiran.as_deref().unwrap_or(&empty);
    let keterangan_ijin = form.keterangan_ijin.as_deref().unwrap_or(&empty);
    let keterangan_potongan = form.keterangan_potongan.as_deref().unwrap_or(&empty);
    let keterangan_khusus = form.keterangan_khusus.as_deref().unwrap_or(&empty);

    let inserted = db::query!(
        "INSERT INTO absensi (user_id, tanggal, shift, status, jam_masuk, jam_keluar, total_menit_terlambat, jumlah_potongan, lembur, keterangan_lembur, potongan_kehadiran, keterangan_kehadiran, potongan_ijin, keterangan_ijin, potongan_khusus, keterangan_potongan, keterangan_khusus, created_at, updated_at)
         VALUES ({employee.id}, {form.tanggal}, {shift}, {form.status}, {jam_masuk}, {jam_keluar}, {total_menit_terlambat}, {jumlah_potongan}, {form.lembur}, {keterangan_lembur}, {form.potongan_kehadiran}, {keterangan_kehadiran}, {form.potongan_ijin}, {keterangan_ijin}, {form.potongan_khusus}, {keterangan_potongan}, {keterangan_khusus}, NOW(), NOW())"
    )
    .insert()
    .await?;
    let attendance_id = inserted.last_insert_id()?.unwrap_or_default();
    let description = "Menambahkan absensi manual.";
    let context = format!(
        "{{\"absensi_id\":{attendance_id},\"user_id\":{},\"tanggal\":\"{}\",\"status\":\"{}\"}}",
        employee.id, form.tanggal, form.status
    );
    let target_id = attendance_id.to_string();
    db::query!(
        "INSERT INTO activity_logs (user_id, unit_id, action, target_type, target_id, description, context_json, occurred_at, created_at, updated_at) VALUES ({user.id}, {unit_id}, 'create_absensi', 'absensi', {target_id}, {description}, {context}, NOW(), NOW(), NOW())"
    )
    .insert()
    .await?;

    Ok(Redirect::to("/attendance"))
}
