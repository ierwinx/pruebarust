#![allow(dead_code)]

use app::models::{Alumno, Asignacion, Calificacion, Persona, User, UserFactory};
use laravel::model::create;

pub async fn signed_in(factory: UserFactory) -> laravel::Result<User> {
    let user = factory.create().await?;
    create!(Persona {
        user_id: user.id,
        nombre: "Ana",
        apellidos: "Ruiz",
        email: &user.username,
        puesto: "Docente",
    })
    .await?;

    Ok(user)
}

/// A teacher assigned to the student's group.
pub async fn docente_de(alumno: &Alumno) -> laravel::Result<User> {
    let docente = signed_in(User::factory()).await?;
    create!(Asignacion {
        user_id: docente.id,
        grado: alumno.grado,
        grupo: &alumno.grupo,
    })
    .await?;

    Ok(docente)
}

pub async fn alumno_en(grado: i16, grupo: &'static str) -> laravel::Result<Alumno> {
    Alumno::factory()
        .state(move |alumno, _| alumno.grado(grado).grupo(grupo))
        .create()
        .await
}

pub async fn calificacion(alumno: &Alumno, materia: &str) -> laravel::Result<Calificacion> {
    create!(Calificacion {
        alumno_id: alumno.id,
        materia: materia,
        periodo: 1,
        presento_examen: false,
    })
    .await
}
