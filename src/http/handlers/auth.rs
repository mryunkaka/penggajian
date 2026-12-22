use laravel::auth::Auth;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::User;

#[derive(db::FromRow, Serialize)]
struct UnitOption {
    id: i64,
    nama_unit: String,
}

#[laravel::auth::page(login)]
pub async fn show() -> laravel::Result<Page> {
    let units: Vec<UnitOption> = db::table("units").order_by("nama_unit").get().await?;
    Ok(inertia::render("auth/Login", props! { units }))
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required)]
    login: String,
    #[validate(required)]
    password: Password,
    #[validate(required)]
    unit_id: i64,
    #[serde(default)]
    remember: bool,
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    let candidate = db::query!(
        "SELECT email FROM users WHERE unit_id = {form.unit_id} AND (email = {form.login} OR name = {form.login}) ORDER BY id LIMIT 1"
    )
    .select_one()
    .await?;
    let candidate_email: Option<String> = match candidate {
        Some(row) => Some(row.try_get("email")?),
        None => None,
    };

    let Some(candidate_email) = candidate_email else {
        laravel::validation::invalid!(login => "Nama atau email, kata sandi, atau unit tidak cocok.");
    };

    let Some(user) = auth.validate(&candidate_email, &form.password).await? else {
        laravel::validation::invalid!(login => "Nama atau email, kata sandi, atau unit tidak cocok.");
    };

    auth.login(&user).remember(form.remember).await?;
    Ok(Redirect::to("/"))
}

pub async fn destroy(auth: Auth<User>, inertia: inertia::Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/login"))
}
