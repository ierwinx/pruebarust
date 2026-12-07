use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::events::LoginFallido;
use crate::http::handlers::alumnos;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required.message("El campo es obligatorio."))]
    username: String,
    #[validate(required.message("El campo es obligatorio."))]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("Auth/Login", props! {})
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.username, login.request().ip());

    if rate_limit::check(&key, limit).await?.is_err() {
        invalid!(username => "Demasiados intentos. Espera un minuto.");
    }

    let Some(user) = auth.validate(&login.username, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;
        LoginFallido {
            username: login.username.clone(),
            ip: login.request().ip().to_string(),
        }
        .dispatch()
        .await?;

        invalid!(username => "Usuario o contraseña incorrectos.");
    };

    rate_limit::clear(&key).await?;
    auth.login(&user).await?;

    Ok(Redirect::intended(alumnos::index, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/login"))
}
