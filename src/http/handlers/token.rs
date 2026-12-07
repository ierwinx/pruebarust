use laravel::hash::Password;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::events::TokenApiCambiado;
use crate::http::guards::ApiTokens;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct GenerarToken {
    #[validate(
        required.message("Escribe tu contraseña para confirmar."),
        current_password.message("La contraseña no es correcta."),
    )]
    password: Password,
}

/// Replaces the user's API token; the plain token is flashed once and only its hash is kept.
pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    form: ValidRequest<GenerarToken>,
) -> laravel::Result<Redirect> {
    let token = laravel::str::random(48);
    update!(user {
        api_token: Some(ApiTokens::hash(&token))
    })
    .await?;

    TokenApiCambiado {
        user_id: user.id,
        generado: true,
        ip: form.request().ip().to_string(),
    }
    .dispatch()
    .await?;

    inertia::flash("token", token)?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(mut user): Authenticated<User>, request: Request) -> laravel::Result<Redirect> {
    update!(user {
        api_token: None::<String>
    })
    .await?;

    TokenApiCambiado {
        user_id: user.id,
        generado: false,
        ip: request.ip().to_string(),
    }
    .dispatch()
    .await?;

    inertia::flash(
        "toast",
        "Token revocado. Las aplicaciones que lo usaban ya no tienen acceso.",
    )?;

    Ok(Redirect::back())
}
