use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::Throttle;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, security_headers};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            app.instance(PasswordRule::min(8).mixed_case().numbers());
        })
        .booted(async |_| {
            let app = &laravel::config().app;
            if app.env.is_production() && app.debug {
                Err(std::io::Error::other(
                    "APP_DEBUG must be false in production: debug pages expose internals",
                ))?;
            }

            Ok(())
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // HTTPS ends at a reverse proxy on this same machine (see the README), so its
            // X-Forwarded-* headers are trusted only from loopback.
            middleware
                .trust_proxies(["127.0.0.1", "::1"])
                .append(security_headers)
                .web(|web| {
                    web.append(inertia::middleware(HandleInertiaRequests));
                })
                .api(|api| {
                    api.append(Throttle::per_minute(60));
                });
        })
}

pub fn create() -> Application {
    configure().create()
}
