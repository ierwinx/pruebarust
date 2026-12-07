use laravel::event::{Event, listener};
use laravel::model::create;

use crate::events::{
    AlumnoEliminado, CalificacionCambiada, LoginFallido, PasswordCambiado, PasswordRestablecido, SesionesCerradas,
    TokenApiCambiado,
};
use crate::models::Bitacora;

#[listener(queued)]
pub async fn registrar_login_fallido(event: Event<LoginFallido>) -> laravel::Result<()> {
    let detalle = format!("Intento con el usuario «{}»", event.username);

    registrar(None, "login_fallido", detalle, &event.ip).await
}

#[listener(queued)]
pub async fn registrar_password_cambiado(event: Event<PasswordCambiado>) -> laravel::Result<()> {
    registrar(
        Some(event.user_id),
        "password_cambiado",
        "Cambió su contraseña".into(),
        &event.ip,
    )
    .await
}

#[listener(queued)]
pub async fn registrar_password_restablecido(event: Event<PasswordRestablecido>) -> laravel::Result<()> {
    let detalle = "Restableció su contraseña con un enlace".into();

    registrar(Some(event.user_id), "password_restablecido", detalle, &event.ip).await
}

#[listener(queued)]
pub async fn registrar_sesiones_cerradas(event: Event<SesionesCerradas>) -> laravel::Result<()> {
    let detalle = "Cerró sus sesiones en otros dispositivos".into();

    registrar(Some(event.user_id), "sesiones_cerradas", detalle, &event.ip).await
}

#[listener(queued)]
pub async fn registrar_alumno_eliminado(event: Event<AlumnoEliminado>) -> laravel::Result<()> {
    let detalle = format!("Eliminó al alumno {}", event.matricula);

    registrar(Some(event.user_id), "alumno_eliminado", detalle, &event.ip).await
}

#[listener(queued)]
pub async fn registrar_calificacion_cambiada(event: Event<CalificacionCambiada>) -> laravel::Result<()> {
    let detalle = format!(
        "Calificación de {} (periodo {}) {} para el alumno #{}",
        event.materia,
        event.periodo,
        event.cambio.label(),
        event.alumno_id,
    );

    registrar(Some(event.user_id), "calificacion_cambiada", detalle, &event.ip).await
}

#[listener(queued)]
pub async fn registrar_token_api(event: Event<TokenApiCambiado>) -> laravel::Result<()> {
    let (accion, detalle) = if event.generado {
        ("token_api_generado", "Generó un token para la API")
    } else {
        ("token_api_revocado", "Revocó su token de la API")
    };

    registrar(Some(event.user_id), accion, detalle.into(), &event.ip).await
}

async fn registrar(user_id: Option<i64>, accion: &str, detalle: String, ip: &str) -> laravel::Result<()> {
    create!(Bitacora {
        user_id: user_id,
        accion: accion,
        detalle: detalle,
        ip: Some(ip),
    })
    .await?;

    Ok(())
}
