use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};
use serde_json::json;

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
#[validate(authorize(AlumnoPolicy::manage))]
pub struct StoreAlumno {
    #[transform(uppercase)]
    #[validate(
        required.message("El campo es obligatorio."),
        max_length(20),
        unique(Alumno::matricula).message("Esta matrícula ya está registrada."),
    )]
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
}

#[laravel::input(fills = Alumno)]
#[validate(authorize(AlumnoPolicy::manage))]
pub struct UpdateAlumno {
    #[transform(uppercase)]
    #[validate(
        required.message("El campo es obligatorio."),
        max_length(20),
        unique(Alumno::matricula, ignore = route("alumno")).message("Esta matrícula ya está registrada."),
    )]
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
pub async fn index(Query(filtros): Query<Filtros>) -> laravel::Result<Page> {
    let pendiente = Calificacion::presento_examen.eq(false);

    let mut query = Alumno::query()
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

    let promedio: Option<f64> = Calificacion::query().avg(Calificacion::calificacion).await?;
    let resumen = json!({
        "alumnos": Alumno::query().count().await?,
        "promedio": promedio,
        "pendientes": Calificacion::query()
            .filter(Calificacion::presento_examen.eq(false))
            .count()
            .await?,
    });

    Ok(inertia::render("Alumnos/Index", props! { alumnos, filtros, resumen }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AlumnoPolicy::manage, ()).await?;

    Ok(inertia::render("Alumnos/Form", props! { alumno => None::<Alumno> }))
}

pub async fn store(Valid(input): Valid<StoreAlumno>) -> laravel::Result<Redirect> {
    let alumno = create!(Alumno { ..input }).await?;

    inertia::flash("toast", "Alumno registrado.")?;

    Ok(redirect!(show, &alumno))
}

pub async fn show(mut alumno: Alumno) -> laravel::Result<Page> {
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

    Ok(inertia::render(
        "Alumnos/Show",
        props! { alumno => AlumnoResumen::from(alumno), calificaciones },
    ))
}

pub async fn edit(user: Authenticated<User>, alumno: Alumno) -> laravel::Result<Page> {
    user.authorize(AlumnoPolicy::manage, ()).await?;

    Ok(inertia::render("Alumnos/Form", props! { alumno }))
}

pub async fn update(mut alumno: Alumno, Valid(input): Valid<UpdateAlumno>) -> laravel::Result<Redirect> {
    update!(alumno { ..input }).await?;

    inertia::flash("toast", "Alumno actualizado.")?;

    Ok(redirect!(show, &alumno))
}

pub async fn destroy(user: Authenticated<User>, alumno: Alumno) -> laravel::Result<Redirect> {
    user.authorize(AlumnoPolicy::manage, ()).await?;
    alumno.delete().await?;

    inertia::flash("toast", "Alumno eliminado.")?;

    Ok(redirect!(index))
}
