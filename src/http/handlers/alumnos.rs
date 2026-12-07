pub mod calificaciones;

use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::url;
use laravel::validation::{Rule, Rules, ValidRequest, ValidatesRequest};
use serde::{Deserialize, Serialize};

use crate::events::AlumnoEliminado;
use crate::http::handlers::boletas;
use crate::models::{Alumno, AlumnoPolicy, Calificacion, User};

#[derive(Clone, Copy, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Examen {
    Pendiente,
    AlDia,
}

#[laravel::query]
#[derive(Serialize)]
pub struct Filtros {
    buscar: Option<String>,
    grado: Option<i16>,
    examen: Option<Examen>,
}

#[laravel::input(fills = Alumno)]
pub struct AlumnoForm {
    #[transform(uppercase)]
    #[validate(required.message("El campo es obligatorio."), max_length(20))]
    matricula: String,
    #[validate(required.message("El campo es obligatorio."), max_length(80))]
    nombre: String,
    #[validate(required.message("El campo es obligatorio."), max_length(80))]
    apellidos: String,
    #[validate(required, between(1, 6).message("El grado debe estar entre 1 y 6."))]
    grado: i16,
    #[validate(required, one_of("A", "B", "C").message("El grupo no es válido."))]
    grupo: String,
    #[validate(
        required.message("El campo es obligatorio."),
        before_today.message("La fecha debe ser anterior a hoy."),
    )]
    fecha_nacimiento: Date,
    #[validate(max_length(2000).message("Usa como máximo 2000 caracteres."))]
    observaciones: Option<String>,
}

impl ValidatesRequest for AlumnoForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AlumnoPolicy::manage, ()).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let mut unique = Rule::unique(Alumno::matricula);
        if request.route("alumno").is_some() {
            let alumno: Alumno = request.model("alumno").await?;
            unique = unique.ignore(alumno.id);
        }

        Ok(rules.field("matricula", [unique.message("Esta matrícula ya está registrada.")]))
    }
}

/// Deleting a student takes its grades with it, so it asks for the password again.
#[laravel::input]
#[validate(authorize(AlumnoPolicy::manage))]
pub struct ConfirmarPassword {
    #[validate(
        required.message("Escribe tu contraseña para confirmar."),
        current_password.message("La contraseña no es correcta."),
    )]
    password: Password,
}

#[derive(Serialize)]
struct Resumen {
    alumnos: u64,
    promedio: Option<f64>,
    pendientes: u64,
}

/// A student with the average and exam counts the pages show.
#[derive(Serialize)]
struct AlumnoResumen {
    id: i64,
    matricula: String,
    nombre: String,
    apellidos: String,
    grado: i16,
    grupo: String,
    fecha_nacimiento: Date,
    promedio: Option<f64>,
    examenes: u64,
    presentados: u64,
}

impl From<Alumno> for AlumnoResumen {
    fn from(alumno: Alumno) -> Self {
        Self {
            promedio: alumno.calificaciones.avg(Calificacion::calificacion),
            examenes: alumno.calificaciones.count(),
            presentados: alumno.examenes_presentados.count(),
            id: alumno.id,
            matricula: alumno.matricula,
            nombre: alumno.nombre,
            apellidos: alumno.apellidos,
            grado: alumno.grado,
            grupo: alumno.grupo,
            fecha_nacimiento: alumno.fecha_nacimiento,
        }
    }
}

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>, Query(filtros): Query<Filtros>) -> laravel::Result<Page> {
    let pendiente = Calificacion::presento_examen.eq(false);

    let mut query = Alumno::query()
        .filter(Alumno::visible_to(&user))
        .filter(filtros.buscar.as_deref().map(Alumno::matches))
        .filter(filtros.grado.map(|grado| Alumno::grado.eq(grado)));

    query = match filtros.examen {
        Some(Examen::Pendiente) => query.has_where(Alumno::calificaciones, pendiente),
        Some(Examen::AlDia) => query
            .has(Alumno::calificaciones)
            .doesnt_have_where(Alumno::calificaciones, pendiente),
        None => query,
    };

    let alumnos = query
        .with_count((Alumno::calificaciones, Alumno::examenes_presentados))
        .with_avg(Alumno::calificaciones, Calificacion::calificacion)
        .order_by(Alumno::apellidos)
        .order_by(Alumno::nombre)
        .order_by(Alumno::id)
        .paginate(10)
        .await?
        .appends(&filtros)
        .map(AlumnoResumen::from);

    Ok(inertia::render(
        "Alumnos/Index",
        props! { alumnos, filtros, resumen => resumen(&user).await? },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AlumnoPolicy::manage, ()).await?;

    Ok(inertia::render(
        "Alumnos/Form",
        props! { alumno => None::<Alumno>, observaciones => None::<String> },
    ))
}

pub async fn store(Valid(input): Valid<AlumnoForm>) -> laravel::Result<Redirect> {
    let alumno = create!(Alumno { ..input }).await?;

    inertia::flash("toast", "Alumno registrado.")?;

    Ok(redirect!(show, &alumno))
}

pub async fn show(user: Authenticated<User>, mut alumno: Alumno) -> laravel::Result<Page> {
    user.authorize(AlumnoPolicy::view, &alumno).await?;

    alumno
        .load_count((Alumno::calificaciones, Alumno::examenes_presentados))
        .await?;
    alumno
        .load_avg(Alumno::calificaciones, Calificacion::calificacion)
        .await?;

    let calificaciones = alumno
        .calificaciones()
        .order_by(Calificacion::periodo)
        .order_by(Calificacion::materia)
        .get()
        .await?;

    let observaciones = alumno.observaciones.as_deref().cloned();
    let boleta = url::temporary_signed_route(boletas::show, 7.days(), alumno.id)?;

    Ok(inertia::render(
        "Alumnos/Show",
        props! { alumno => AlumnoResumen::from(alumno), calificaciones, observaciones, boleta },
    ))
}

pub async fn edit(user: Authenticated<User>, alumno: Alumno) -> laravel::Result<Page> {
    user.authorize(AlumnoPolicy::manage, ()).await?;

    let observaciones = alumno.observaciones.as_deref().cloned();

    Ok(inertia::render("Alumnos/Form", props! { alumno, observaciones }))
}

pub async fn update(mut alumno: Alumno, Valid(input): Valid<AlumnoForm>) -> laravel::Result<Redirect> {
    update!(alumno { ..input }).await?;

    inertia::flash("toast", "Alumno actualizado.")?;

    Ok(redirect!(show, &alumno))
}

pub async fn destroy(
    user: Authenticated<User>,
    alumno: Alumno,
    confirmacion: ValidRequest<ConfirmarPassword>,
) -> laravel::Result<Redirect> {
    let matricula = alumno.matricula.clone();
    alumno.delete().await?;

    AlumnoEliminado {
        user_id: user.id,
        matricula,
        ip: confirmacion.request().ip().to_string(),
    }
    .dispatch()
    .await?;

    inertia::flash("toast", "Alumno eliminado.")?;

    Ok(redirect!(index))
}

/// Totals over the students the user may see, so a teacher never learns about other groups.
async fn resumen(user: &User) -> laravel::Result<Resumen> {
    let visibles = Alumno::visible_to(user)
        .map(|visible| Calificacion::alumno_id.is_in(Alumno::query().filter(visible).select_column(Alumno::id)));

    Ok(Resumen {
        alumnos: Alumno::query().filter(Alumno::visible_to(user)).count().await?,
        promedio: Calificacion::query()
            .filter(visibles.clone())
            .avg(Calificacion::calificacion)
            .await?,
        pendientes: Calificacion::query()
            .filter(visibles)
            .filter(Calificacion::presento_examen.eq(false))
            .count()
            .await?,
    })
}
