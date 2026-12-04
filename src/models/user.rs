use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, HasOne, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Persona;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Rol {
    Editor,
    Consulta,
}

impl Rol {
    pub fn label(self) -> &'static str {
        match self {
            Rol::Editor => "Editor",
            Rol::Consulta => "Solo lectura",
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
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_one]
    pub persona: HasOne<Option<Persona>>,
}

pub struct AlumnoPolicy;

#[policy]
impl AlumnoPolicy {
    /// Covers creating, editing and deleting students and their grades.
    pub fn manage(user: &User) -> bool {
        user.rol == Rol::Editor
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            username: fake.unique().email(),
            rol: Rol::Consulta,
            password: "password",
        })
    }

    pub fn editor(self) -> Self {
        self.state(|user, _| user.rol(Rol::Editor))
    }
}
