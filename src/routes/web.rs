use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, ValidateSignature};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    alumnos, bitacora, boletas, cuenta, dispositivos, password, password_resets, sessions, token,
};

pub fn routes(route: &mut Router) {
    route.get("/", async || Redirect::to("/alumnos"));

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);

        route.get("/forgot-password", password_resets::create);
        route.post("/forgot-password", password_resets::store);
        route.get("/reset-password/{token}", password_resets::edit);
        route.post("/reset-password", password_resets::update);
    });

    route
        .get("/boletas/{alumno}", boletas::show)
        .middleware(ValidateSignature);

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        resource!(cuenta::{show}).single();
        resource!(password::{update}).single();
        resource!(dispositivos::{destroy}).single();
        resource!(token::{store, destroy}).single();
        resource!(bitacora::{index});

        resource!(alumnos);

        resource!(alumnos::calificaciones)
            .shallow()
            .parameters([("calificaciones", "calificacion")]);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
