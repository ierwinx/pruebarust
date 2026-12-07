use laravel::auth::{Access, policy};
use laravel::crypt::Encrypted;
use laravel::db::{self, Condition, col};
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Asignacion, Calificacion, Rol, User};

#[model]
pub struct Alumno {
    pub id: i64,
    pub matricula: String,
    pub nombre: String,
    pub apellidos: String,
    pub grado: i16,
    pub grupo: String,
    pub fecha_nacimiento: Date,
    /// Allergies and conditions: health data, so it is stored encrypted.
    #[serde(skip)]
    pub observaciones: Option<Encrypted<String>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub calificaciones: HasMany<Calificacion>,
    #[has_many(filter = Calificacion::presento_examen.eq(true))]
    pub examenes_presentados: HasMany<Calificacion>,
}

impl Alumno {
    /// The students a user may see: every student for management, their own groups for teachers.
    pub fn visible_to(user: &User) -> Option<Condition> {
        if user.rol == Rol::Editor {
            return None;
        }

        Some(db::exists(db::table("asignaciones").filter(
            col("asignaciones.user_id").eq(user.id)
                & col("asignaciones.grado").eq(col("alumnos.grado"))
                & col("asignaciones.grupo").eq(col("alumnos.grupo")),
        )))
    }

    pub fn matches(text: &str) -> Condition {
        Alumno::matricula.contains(text) | Alumno::nombre.contains(text) | Alumno::apellidos.contains(text)
    }
}

pub struct AlumnoPolicy;

#[policy]
impl AlumnoPolicy {
    fn before(user: &User) -> Option<bool> {
        (user.rol == Rol::Editor).then_some(true)
    }

    /// Creating, editing and deleting students is left to the school's management.
    pub fn manage(_user: &User) -> bool {
        false
    }

    pub async fn view(user: &User, alumno: &Alumno) -> laravel::Result<Access> {
        Self::teaches(user, alumno).await
    }

    pub async fn grade(user: &User, alumno: &Alumno) -> laravel::Result<Access> {
        Self::teaches(user, alumno).await
    }
}

impl AlumnoPolicy {
    /// Teachers only reach the students in their own groups; others look like they don't exist...
    async fn teaches(user: &User, alumno: &Alumno) -> laravel::Result<Access> {
        let teaches = Asignacion::query()
            .filter(
                Asignacion::user_id.eq(user.id)
                    & Asignacion::grado.eq(alumno.grado)
                    & Asignacion::grupo.eq(&alumno.grupo),
            )
            .exists()
            .await?;

        Ok(if teaches {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        })
    }
}

#[factory(Alumno)]
pub struct AlumnoFactory;

impl AlumnoFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Alumno> {
        create!(Alumno {
            matricula: fake.unique().email().chars().take(8).collect::<String>(),
            nombre: "Ana",
            apellidos: "Pérez",
            grado: 1,
            grupo: "A",
            fecha_nacimiento: laravel::time::civil::date(2019, 3, 5),
        })
    }
}
