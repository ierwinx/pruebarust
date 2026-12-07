use laravel::config::cors::{Allowed, Cors};
use laravel::config::{self, Env};
use laravel::time::ToSpan;

/// The API is read-only and authenticated by bearer token, so other origins get GET without cookies,
/// and only the ones listed in `CORS_ALLOWED_ORIGINS`.
#[config::section]
fn cors(env: &Env) -> Cors {
    let origins: String = env.get("CORS_ALLOWED_ORIGINS").unwrap_or_default();

    Cors {
        paths: vec!["api/*".to_owned()],
        methods: Allowed::only(["GET"]),
        origins: Allowed::only(origins.split(',').map(str::trim).filter(|origin| !origin.is_empty())),
        origin_patterns: Vec::new(),
        headers: Allowed::only(["authorization", "accept"]),
        exposed_headers: Vec::new(),
        max_age: Some(1.hour().into()),
        credentials: false,
    }
}
