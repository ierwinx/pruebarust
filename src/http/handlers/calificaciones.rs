use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::http::handlers::alumnos;
use crate::models::{Alumno, AlumnoPolicy, Calificacion, MATERIAS, User};

#[laravel::input(fills = Calificacion)]
#[validate(authorize(AlumnoPolicy::manage))]
pub struct CalificacionForm {
    #[validate(required.message("El campo es obligatorio."))]
    materia: String,
    #[validate(required, between(1, 3).message("El periodo debe estar entre 1 y 3."))]
    periodo: i16,
    #[serde(default)]
    presento_examen: bool,
    #[validate(
        required_if(presento_examen, true).message("El campo es obligatorio."),
        prohibited_if(presento_examen, false).message("Déjalo vacío si no presentó el examen."),
        today_or_before.message("La fecha no puede ser futura."),
    )]
    fecha_examen: Option<Date>,
    #[validate(
        required_if(presento_examen, true).message("El campo es obligatorio."),
        prohibited_if(presento_examen, false).message("Déjalo vacío si no presentó el examen."),
        between(0.0, 10.0).message("La calificación debe estar entre 0 y 10."),
    )]
    calificacion: Option<Decimal>,
}

pub async fn create(user: Authenticated<User>, alumno: Alumno) -> laravel::Result<Page> {
    user.authorize(AlumnoPolicy::manage, ()).await?;

    Ok(form(alumno, None))
}

pub async fn store(alumno: Alumno, Valid(input): Valid<CalificacionForm>) -> laravel::Result<Redirect> {
    ensure_unique(&input, alumno.id, None).await?;
    create!(Calificacion {
        alumno_id: alumno.id,
        ..input
    })
    .await?;

    inertia::flash("toast", "Calificación registrada.")?;

    Ok(redirect!(alumnos::show, &alumno))
}

pub async fn edit(user: Authenticated<User>, calificacion: Calificacion) -> laravel::Result<Page> {
    user.authorize(AlumnoPolicy::manage, ()).await?;
    let alumno = Alumno::find_or_fail(calificacion.alumno_id).await?;

    Ok(form(alumno, Some(calificacion)))
}

pub async fn update(
    mut calificacion: Calificacion,
    Valid(input): Valid<CalificacionForm>,
) -> laravel::Result<Redirect> {
    ensure_unique(&input, calificacion.alumno_id, Some(calificacion.id)).await?;
    update!(calificacion { ..input }).await?;

    inertia::flash("toast", "Calificación actualizada.")?;

    Ok(redirect!(alumnos::show, calificacion.alumno_id))
}

pub async fn destroy(user: Authenticated<User>, calificacion: Calificacion) -> laravel::Result<Redirect> {
    user.authorize(AlumnoPolicy::manage, ()).await?;
    let alumno_id = calificacion.alumno_id;
    calificacion.delete().await?;

    inertia::flash("toast", "Calificación eliminada.")?;

    Ok(redirect!(alumnos::show, alumno_id))
}

fn form(alumno: Alumno, calificacion: Option<Calificacion>) -> Page {
    inertia::render(
        "Calificaciones/Form",
        props! { alumno, calificacion => calificacion, materias => MATERIAS },
    )
}

/// One grade per student, subject and period, in a subject the school teaches.
async fn ensure_unique(input: &CalificacionForm, alumno_id: i64, ignore: Option<i64>) -> laravel::Result<()> {
    if !MATERIAS.contains(&input.materia.as_str()) {
        invalid!(materia => "La materia no es válida.");
    }

    let repeated = Calificacion::query()
        .filter(
            Calificacion::alumno_id.eq(alumno_id)
                & Calificacion::materia.eq(&input.materia)
                & Calificacion::periodo.eq(input.periodo),
        )
        .filter(ignore.map(|id| Calificacion::id.ne(id)))
        .exists()
        .await?;

    if repeated {
        invalid!(materia => "Ya existe una calificación de esta materia en el periodo.");
    }

    Ok(())
}
