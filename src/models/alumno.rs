use laravel::db::Condition;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::Calificacion;

#[model]
pub struct Alumno {
    pub id: i64,
    pub matricula: String,
    pub nombre: String,
    pub apellidos: String,
    pub grado: i16,
    pub grupo: String,
    pub fecha_nacimiento: Date,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub calificaciones: HasMany<Calificacion>,
    #[has_many(filter = Calificacion::presento_examen.eq(true))]
    pub examenes_presentados: HasMany<Calificacion>,
}

impl Alumno {
    pub fn matches(text: &str) -> Condition {
        Alumno::matricula.contains(text) | Alumno::nombre.contains(text) | Alumno::apellidos.contains(text)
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
