use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokens;
use crate::http::handlers::api::alumnos;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/alumnos", alumnos::index);
        route.get("/alumnos/{alumno}", alumnos::show);
    });

    route.fallback(async || laravel::abort(404));
}
