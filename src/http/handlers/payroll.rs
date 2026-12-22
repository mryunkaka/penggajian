use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use serde::Serialize;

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

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let unit_id = user.unit_id as i64;
    let payroll = db::query!(
        "SELECT p.id, u.name, DATE_FORMAT(p.tanggal_awal_gaji, '%Y-%m-%d') AS tanggal_awal_gaji, DATE_FORMAT(p.tanggal_akhir_gaji, '%Y-%m-%d') AS tanggal_akhir_gaji, p.gaji_bersih, p.total_potongan FROM penggajian p JOIN users u ON u.id = p.user_id WHERE u.unit_id = {unit_id} ORDER BY p.id DESC LIMIT 100"
    )
    .select_as::<PayrollRow>()
    .await?;

    Ok(inertia::render("Payroll/Index", props! { payroll }))
}
