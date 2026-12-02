use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{dashboard, passwords, registrations, sessions, users};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", dashboard::show);
        route.get("/forgot-password", passwords::edit);
        route.put("/forgot-password", passwords::update);
        route.post("/logout", sessions::destroy);
        resource!(users);
    });

    route.fallback(async || laravel::abort(404));
}
