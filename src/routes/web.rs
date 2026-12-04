use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{alumnos, calificaciones, sessions};

pub fn routes(route: &mut Router) {
    route.get("/", async || Redirect::to("/alumnos"));

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        resource!(alumnos);

        route.get("/alumnos/{alumno}/calificaciones/create", calificaciones::create);
        route.post("/alumnos/{alumno}/calificaciones", calificaciones::store);
        route.get("/calificaciones/{calificacion}/edit", calificaciones::edit);
        route.put("/calificaciones/{calificacion}", calificaciones::update);
        route.delete("/calificaciones/{calificacion}", calificaciones::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
