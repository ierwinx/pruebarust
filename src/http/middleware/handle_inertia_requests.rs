use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{AlumnoPolicy, BitacoraPolicy, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let auth = match request.user::<User>().await? {
            Some(mut user) => {
                user.load(User::persona).await?;
                let nombre = user.persona.as_ref().map(|persona| persona.nombre_completo());

                json!({
                    "user": { "nombre": nombre, "rol": user.rol.label() },
                    "gestionar": user.can(AlumnoPolicy::manage, ()).await?,
                    "bitacora": user.can(BitacoraPolicy::view_any, ()).await?,
                })
            }
            None => json!({ "user": null, "gestionar": false, "bitacora": false }),
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => auth,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
