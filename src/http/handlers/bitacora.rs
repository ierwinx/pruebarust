use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Bitacora, BitacoraPolicy, User};

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(BitacoraPolicy::view_any, ()).await?;

    let entradas = Bitacora::query()
        .with(Bitacora::user)
        .order_by(Bitacora::id.desc())
        .paginate(25)
        .await?;

    Ok(inertia::render("Bitacora/Index", props! { entradas }))
}
