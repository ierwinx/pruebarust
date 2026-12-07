use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;

pub async fn show(user: Authenticated<User>) -> Page {
    inertia::render("Cuenta/Show", props! { tiene_token => user.api_token.is_some() })
}
