use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Alumno, AlumnoPolicy, Calificacion, User};

#[derive(Serialize)]
pub struct Expediente {
    alumno: Alumno,
    calificaciones: Vec<Calificacion>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<impl IntoResponse> {
    let alumnos = Alumno::query()
        .filter(Alumno::visible_to(&user))
        .order_by(Alumno::apellidos)
        .order_by(Alumno::id)
        .paginate(25)
        .await?;

    Ok(Json(alumnos))
}

pub async fn show(user: Authenticated<User>, alumno: Alumno) -> laravel::Result<Json<Expediente>> {
    user.authorize(AlumnoPolicy::view, &alumno).await?;

    let calificaciones = alumno
        .calificaciones()
        .order_by(Calificacion::periodo)
        .order_by(Calificacion::materia)
        .get()
        .await?;

    Ok(Json(Expediente { alumno, calificaciones }))
}
