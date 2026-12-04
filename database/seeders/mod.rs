use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::civil::date;

use crate::models::{Alumno, Calificacion, MATERIAS, Persona, Rol, User};

// The data is deterministic so the Go, Rust and Django apps show the same rows.
const NOMBRES: [&str; 12] = [
    "Sofía",
    "Mateo",
    "Valentina",
    "Santiago",
    "Regina",
    "Sebastián",
    "Camila",
    "Leonardo",
    "Renata",
    "Diego",
    "Ximena",
    "Emiliano",
];

const APELLIDOS: [&str; 12] = [
    "García",
    "Hernández",
    "López",
    "Martínez",
    "González",
    "Pérez",
    "Rodríguez",
    "Sánchez",
    "Ramírez",
    "Cruz",
    "Flores",
    "Gómez",
];

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    users().await?;
    alumnos().await
}

async fn users() -> laravel::Result<()> {
    let cuentas = [
        (
            "admin",
            "Admin123!",
            Rol::Editor,
            "Ana",
            "Martínez López",
            "ana@escuela.test",
            "Directora",
        ),
        (
            "consulta",
            "Consulta123!",
            Rol::Consulta,
            "Carlos",
            "Ramírez Soto",
            "carlos@escuela.test",
            "Docente",
        ),
    ];

    for (username, password, rol, nombre, apellidos, email, puesto) in cuentas {
        let user = create!(User {
            username: username,
            password: password,
            rol: rol,
        })
        .await?;

        create!(Persona {
            user_id: user.id,
            nombre: nombre,
            apellidos: apellidos,
            email: email,
            puesto: puesto,
        })
        .await?;
    }

    Ok(())
}

async fn alumnos() -> laravel::Result<()> {
    for i in 0..24_usize {
        let grado = (i % 6 + 1) as i16;
        let alumno = create!(Alumno {
            matricula: format!("A-{}", 2026001 + i),
            nombre: NOMBRES[i % 12],
            apellidos: format!("{} {}", APELLIDOS[(i * 5) % 12], APELLIDOS[(i * 7 + 3) % 12]),
            grado: grado,
            grupo: ["A", "B", "C"][i % 3],
            fecha_nacimiento: date(2020 - grado, (i % 12 + 1) as i8, (i % 27 + 1) as i8),
        })
        .await?;

        if i % 11 != 10 {
            calificaciones(alumno.id, i).await?;
        }
    }

    Ok(())
}

async fn calificaciones(alumno_id: i64, i: usize) -> laravel::Result<()> {
    for (j, materia) in MATERIAS.iter().take(3).enumerate() {
        let presented = !(i + j).is_multiple_of(5);
        let nota = 60 + (i * 7 + j * 13) % 41;

        create!(Calificacion {
            alumno_id: alumno_id,
            materia: *materia,
            periodo: 1,
            presento_examen: presented,
            fecha_examen: presented.then(|| date(2026, 11, 10 + j as i8)),
            calificacion: presented.then(|| format!("{}.{}", nota / 10, nota % 10)
                .parse::<Decimal>()
                .unwrap_or_default()),
        })
        .await?;
    }

    Ok(())
}
