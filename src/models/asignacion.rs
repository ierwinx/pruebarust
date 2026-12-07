use laravel::model::model;
use laravel::time::Timestamp;

/// A group (grade and section) that a teacher teaches.
#[model(table = "asignaciones")]
pub struct Asignacion {
    pub id: i64,
    pub user_id: i64,
    pub grado: i16,
    pub grupo: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
