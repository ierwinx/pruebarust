use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{Rule, Rules, ValidRequest, ValidatesRequest};

use crate::events::{CalificacionCambiada, Cambio};
use crate::http::handlers::alumnos;
use crate::models::{Alumno, AlumnoPolicy, Calificacion, MATERIAS, User};

#[laravel::input(fills = Calificacion)]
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

impl ValidatesRequest for CalificacionForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let alumno = alumno_de(request).await?;
        request.authorize(AlumnoPolicy::grade, &alumno).await?;

        Ok(true)
    }

    /// One grade per student, subject and period, in a subject the school teaches.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let unique = match request.route("calificacion") {
            Some(_) => {
                let calificacion: Calificacion = request.model("calificacion").await?;

                Rule::unique(Calificacion::materia)
                    .filter(Calificacion::alumno_id.eq(calificacion.alumno_id))
                    .ignore(calificacion.id)
            }
            None => {
                let alumno: Alumno = request.model("alumno").await?;

                Rule::unique(Calificacion::materia).filter(Calificacion::alumno_id.eq(alumno.id))
            }
        };

        Ok(rules.field(
            "materia",
            (
                Rule::one_of(MATERIAS).message("La materia no es válida."),
                unique
                    .filter(Calificacion::periodo.eq(self.periodo))
                    .message("Ya existe una calificación de esta materia en el periodo."),
            ),
        ))
    }
}

pub async fn create(user: Authenticated<User>, alumno: Alumno) -> laravel::Result<Page> {
    user.authorize(AlumnoPolicy::grade, &alumno).await?;

    Ok(form(alumno, None))
}

pub async fn store(
    user: Authenticated<User>,
    alumno: Alumno,
    form: ValidRequest<CalificacionForm>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let calificacion = create!(Calificacion {
        alumno_id: alumno.id,
        ..input
    })
    .await?;

    cambio(&user, &calificacion, Cambio::Registrada, &request).await?;
    inertia::flash("toast", "Calificación registrada.")?;

    Ok(redirect!(alumnos::show, &alumno))
}

pub async fn edit(user: Authenticated<User>, calificacion: Calificacion) -> laravel::Result<Page> {
    let alumno = Alumno::find_or_fail(calificacion.alumno_id).await?;
    user.authorize(AlumnoPolicy::grade, &alumno).await?;

    Ok(form(alumno, Some(calificacion)))
}

pub async fn update(
    user: Authenticated<User>,
    mut calificacion: Calificacion,
    form: ValidRequest<CalificacionForm>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    update!(calificacion { ..input }).await?;

    cambio(&user, &calificacion, Cambio::Actualizada, &request).await?;
    inertia::flash("toast", "Calificación actualizada.")?;

    Ok(redirect!(alumnos::show, calificacion.alumno_id))
}

pub async fn destroy(
    user: Authenticated<User>,
    calificacion: Calificacion,
    request: Request,
) -> laravel::Result<Redirect> {
    let alumno = Alumno::find_or_fail(calificacion.alumno_id).await?;
    user.authorize(AlumnoPolicy::grade, &alumno).await?;
    calificacion.clone().delete().await?;

    cambio(&user, &calificacion, Cambio::Eliminada, &request).await?;
    inertia::flash("toast", "Calificación eliminada.")?;

    Ok(redirect!(alumnos::show, alumno.id))
}

fn form(alumno: Alumno, calificacion: Option<Calificacion>) -> Page {
    inertia::render(
        "Calificaciones/Form",
        props! { alumno, calificacion => calificacion, materias => MATERIAS },
    )
}

/// The student a grade belongs to, from the route that names either of them.
async fn alumno_de(request: &Request) -> laravel::Result<Alumno> {
    if request.route("calificacion").is_none() {
        return request.model("alumno").await;
    }

    let calificacion: Calificacion = request.model("calificacion").await?;

    Alumno::find_or_fail(calificacion.alumno_id).await
}

async fn cambio(user: &User, calificacion: &Calificacion, cambio: Cambio, request: &Request) -> laravel::Result<()> {
    CalificacionCambiada {
        user_id: user.id,
        alumno_id: calificacion.alumno_id,
        materia: calificacion.materia.clone(),
        periodo: calificacion.periodo,
        cambio,
        ip: request.ip().to_string(),
    }
    .dispatch()
    .await
}
