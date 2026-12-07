use laravel::event::Event;
use laravel::queue::Queueable;
use serde::{Deserialize, Serialize};

#[derive(Event, Queueable)]
pub struct LoginFallido {
    pub username: String,
    pub ip: String,
}

#[derive(Event, Queueable)]
pub struct PasswordCambiado {
    pub user_id: i64,
    pub ip: String,
}

#[derive(Event, Queueable)]
pub struct PasswordRestablecido {
    pub user_id: i64,
    pub ip: String,
}

#[derive(Event, Queueable)]
pub struct SesionesCerradas {
    pub user_id: i64,
    pub ip: String,
}

#[derive(Event, Queueable)]
pub struct AlumnoEliminado {
    pub user_id: i64,
    pub matricula: String,
    pub ip: String,
}

#[derive(Event, Queueable)]
pub struct CalificacionCambiada {
    pub user_id: i64,
    pub alumno_id: i64,
    pub materia: String,
    pub periodo: i16,
    pub cambio: Cambio,
    pub ip: String,
}

#[derive(Event, Queueable)]
pub struct TokenApiCambiado {
    pub user_id: i64,
    pub generado: bool,
    pub ip: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cambio {
    Registrada,
    Actualizada,
    Eliminada,
}

impl Cambio {
    pub fn label(self) -> &'static str {
        match self {
            Cambio::Registrada => "registrada",
            Cambio::Actualizada => "actualizada",
            Cambio::Eliminada => "eliminada",
        }
    }
}
