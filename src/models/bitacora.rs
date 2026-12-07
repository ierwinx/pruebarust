use laravel::auth::policy;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Rol, User};

#[model(table = "bitacora")]
pub struct Bitacora {
    pub id: i64,
    pub user_id: Option<i64>,
    pub accion: String,
    pub detalle: String,
    pub ip: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

pub struct BitacoraPolicy;

#[policy]
impl BitacoraPolicy {
    pub fn view_any(user: &User) -> bool {
        user.rol == Rol::Editor
    }
}
