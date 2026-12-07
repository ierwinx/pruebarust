use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::events::SesionesCerradas;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct CerrarSesiones {
    #[validate(
        required.message("Escribe tu contraseña para confirmar."),
        current_password.message("La contraseña no es correcta."),
    )]
    password: Password,
}

/// Signs the user out everywhere except this device...
pub async fn destroy(auth: Auth<User>, form: ValidRequest<CerrarSesiones>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    let user = auth.user().await?.or_abort(401)?;
    SesionesCerradas {
        user_id: user.id,
        ip: form.request().ip().to_string(),
    }
    .dispatch()
    .await?;

    inertia::flash("toast", "Se cerraron tus sesiones en otros dispositivos.")?;

    Ok(Redirect::back())
}
