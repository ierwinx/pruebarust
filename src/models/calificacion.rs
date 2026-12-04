use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};

pub const MATERIAS: [&str; 5] = ["Matemáticas", "Español", "Ciencias Naturales", "Historia", "Inglés"];

#[model(table = "calificaciones")]
pub struct Calificacion {
    pub id: i64,
    pub alumno_id: i64,
    pub materia: String,
    pub periodo: i16,
    pub presento_examen: bool,
    pub fecha_examen: Option<Date>,
    pub calificacion: Option<Decimal>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
