use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::models::User;

#[derive(db::FromRow, Serialize)]
struct EmployeeRow {
    id: i64,
    name: String,
    email: String,
    role: String,
    jabatan: Option<String>,
    kode_absensi: Option<String>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let unit_id = user.unit_id as i64;
    let employees = db::query!(
        "SELECT id, name, email, role, jabatan, kode_absensi FROM users WHERE unit_id = {unit_id} AND role <> 'owner' ORDER BY name, id LIMIT 100"
    )
    .select_as::<EmployeeRow>()
    .await?;

    Ok(inertia::render("Users/Index", props! { employees }))
}
