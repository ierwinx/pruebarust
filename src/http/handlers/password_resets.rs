use laravel::auth::{Passwords, ResetPasswordEmail};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::events::PasswordRestablecido;
use crate::http::handlers::sessions;
use crate::models::User;

// Users sign in with a username, so the reset link is keyed by it and mailed to their persona...
const ENVIADO: &str = "Si el usuario existe, enviamos un enlace al correo registrado.";

#[laravel::input]
#[validate(anyone)]
pub struct SolicitarEnlace {
    #[transform(lowercase)]
    #[validate(required.message("El campo es obligatorio."))]
    username: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct RestablecerPassword {
    #[validate(required)]
    token: String,
    #[validate(required)]
    username: String,
    #[validate(
        required.message("El campo es obligatorio."),
        password.message("Usa al menos 8 caracteres, con mayúsculas, minúsculas y números."),
        confirmed.message("Las contraseñas no coinciden."),
    )]
    password: Password,
}

#[laravel::query]
pub struct Enlace {
    #[default]
    usuario: String,
}

pub async fn create() -> Page {
    inertia::render("Auth/ForgotPassword", props! {})
}

pub async fn store(passwords: Passwords<User>, Valid(form): Valid<SolicitarEnlace>) -> laravel::Result<Redirect> {
    passwords
        .send_reset_link_with(&form.username, async |mut user, token| {
            user.load(User::persona).await?;
            let Some(persona) = user.persona.as_ref() else {
                return Ok(());
            };
            let url = route!(edit, token = &token, usuario = &form.username)?;

            mail::to(persona).queue(ResetPasswordEmail { url, token }).await
        })
        .await?;

    inertia::flash("toast", ENVIADO)?;

    Ok(Redirect::back())
}

#[laravel::auth::page(reset_password)]
pub async fn edit(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(Enlace { usuario }): Query<Enlace>,
) -> laravel::Result<Page> {
    let vigente = passwords.validate(&usuario, &token).await?.is_some();

    Ok(inertia::render(
        "Auth/ResetPassword",
        props! { token, usuario, vigente },
    ))
}

pub async fn update(passwords: Passwords<User>, form: ValidRequest<RestablecerPassword>) -> laravel::Result<Redirect> {
    let user = passwords.reset(&form.username, &form.token, &form.password).await?;

    PasswordRestablecido {
        user_id: user.id,
        ip: form.request().ip().to_string(),
    }
    .dispatch()
    .await?;

    inertia::flash("toast", "Tu contraseña se restableció. Ya puedes iniciar sesión.")?;

    Ok(redirect!(sessions::create))
}
