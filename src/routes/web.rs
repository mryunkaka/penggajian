use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{attendance, auth, dashboard, payroll, users};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show);
        route.post("/login", auth::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", dashboard::show);
        route.get("/users", users::index);
        route.get("/attendance", attendance::index);
        route.get("/attendance/create", attendance::create);
        route.post("/attendance", attendance::store);
        route.get("/payroll", payroll::index);
        route.post("/payroll/generate", payroll::generate);
        route.post("/logout", auth::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
