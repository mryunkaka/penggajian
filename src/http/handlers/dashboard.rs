use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};

use crate::models::User;

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let unit_id = user.unit_id;
    let employees: i64 = db::query!("SELECT COUNT(*) FROM users WHERE unit_id = {unit_id} AND role <> 'owner'")
        .scalar()
        .await?
        .unwrap_or(0);
    let attendance: i64 =
        db::query!("SELECT COUNT(*) FROM absensi a JOIN users u ON u.id = a.user_id WHERE u.unit_id = {unit_id}")
            .scalar()
            .await?
            .unwrap_or(0);
    let payroll: i64 = db::query!(
        "SELECT COALESCE(SUM(p.gaji_bersih), 0) FROM penggajian p JOIN users u ON u.id = p.user_id WHERE u.unit_id = {unit_id}"
    )
    .scalar()
    .await?
    .unwrap_or(0);

    Ok(inertia::render(
        "Dashboard",
        props! {
            "name" => &user.name,
            "unitId" => unit_id,
            employees,
            attendance,
            payroll,
        },
    ))
}
