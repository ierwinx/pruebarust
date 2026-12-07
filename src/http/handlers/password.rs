use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::events::PasswordCambiado;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(
        required.message("El campo es obligatorio."),
        current_password.message("La contraseña actual no es correcta."),
    )]
    current_password: Password,
    #[validate(
        required.message("El campo es obligatorio."),
        password.message("Usa al menos 8 caracteres, con mayúsculas, minúsculas y números."),
        confirmed.message("Las contraseñas no coinciden."),
    )]
    password: Password,
}

pub async fn update(auth: Auth<User>, form: ValidRequest<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    let user = auth.user().await?.or_abort(401)?;
    PasswordCambiado {
        user_id: user.id,
        ip: form.request().ip().to_string(),
    }
    .dispatch()
    .await?;

    inertia::flash("toast", "Contraseña actualizada. Se cerraron tus otras sesiones.")?;

    Ok(Redirect::back())
}
