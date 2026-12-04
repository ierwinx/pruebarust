mod alumno;
mod calificacion;
mod persona;
mod user;

pub use alumno::{Alumno, AlumnoFactory};
pub use calificacion::{Calificacion, MATERIAS};
pub use persona::Persona;
pub use user::{AlumnoPolicy, Rol, User, UserFactory};
