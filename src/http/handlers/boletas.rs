use laravel::prelude::*;

use crate::models::{Alumno, Calificacion};
use crate::pdf::Pdf;

/// The report card behind a temporary signed link, so parents can open it without an account.
pub async fn show(alumno: Alumno) -> laravel::Result<Response> {
    let calificaciones = alumno
        .calificaciones()
        .order_by(Calificacion::periodo)
        .order_by(Calificacion::materia)
        .get()
        .await?;

    let pdf = boleta(&alumno, &calificaciones).render();

    Ok(pdf.with_headers([
        ("content-type", "application/pdf"),
        ("content-disposition", "inline; filename=\"boleta.pdf\""),
        ("cache-control", "private, no-store"),
        ("referrer-policy", "no-referrer"),
    ]))
}

fn boleta(alumno: &Alumno, calificaciones: &[Calificacion]) -> Pdf {
    let mut pdf = Pdf::default();
    pdf.text(50, 740, 18, true, "Boleta de calificaciones")
        .text(50, 720, 10, false, "Control Escolar")
        .text(50, 690, 13, true, &format!("{} {}", alumno.nombre, alumno.apellidos))
        .text(
            50,
            672,
            10,
            false,
            &format!("Matrícula {} · {}° {}", alumno.matricula, alumno.grado, alumno.grupo),
        );

    let columnas = [
        (50, "Materia"),
        (250, "Periodo"),
        (330, "Examen"),
        (450, "Calificación"),
    ];
    for (x, titulo) in columnas {
        pdf.text(x, 640, 10, true, titulo);
    }
    pdf.line(50, 634, 560);

    let mut y = 618;
    for calificacion in calificaciones {
        let examen = if calificacion.presento_examen {
            "Presentado"
        } else {
            "Pendiente"
        };
        let nota = calificacion
            .calificacion
            .as_ref()
            .map(ToString::to_string)
            .unwrap_or("-".into());
        pdf.text(50, y, 10, false, &calificacion.materia)
            .text(250, y, 10, false, &calificacion.periodo.to_string())
            .text(330, y, 10, false, examen)
            .text(450, y, 10, false, &nota);
        y -= 18;
    }
    if calificaciones.is_empty() {
        pdf.text(50, y, 10, false, "Sin calificaciones registradas.");
    }

    pdf.text(
        50,
        60,
        8,
        false,
        "Documento de uso personal. El enlace que lo genera caduca a los 7 días.",
    );
    pdf
}
