use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Asignacion, Persona};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Rol {
    Editor,
    Docente,
}

impl Rol {
    pub fn label(self) -> &'static str {
        match self {
            Rol::Editor => "Dirección",
            Rol::Docente => "Docente",
        }
    }
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    #[auth(username)]
    pub username: String,
    pub rol: Rol,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    /// SHA-256 of the API token; the token itself is shown once and never stored.
    #[serde(skip)]
    pub api_token: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_one]
    pub persona: HasOne<Option<Persona>>,
    #[has_many]
    pub asignaciones: HasMany<Asignacion>,
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            username: fake.unique().email(),
            rol: Rol::Docente,
            password: "password",
        })
    }

    pub fn editor(self) -> Self {
        self.state(|user, _| user.rol(Rol::Editor))
    }
}
