use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use serde::Serialize;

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

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let unit_id = user.unit_id as i64;
    let attendance = db::query!(
        "SELECT a.id, u.name, DATE_FORMAT(a.tanggal, '%Y-%m-%d') AS tanggal, a.status, TIME_FORMAT(a.jam_masuk, '%H:%i') AS jam_masuk, TIME_FORMAT(a.jam_keluar, '%H:%i') AS jam_keluar, a.total_menit_terlambat FROM absensi a JOIN users u ON u.id = a.user_id WHERE u.unit_id = {unit_id} ORDER BY a.tanggal DESC, a.id DESC LIMIT 100"
    )
    .select_as::<AttendanceRow>()
    .await?;

    Ok(inertia::render("Attendance/Index", props! { attendance }))
}
