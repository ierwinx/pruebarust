use laravel::mail::Address;
use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "personas")]
pub struct Persona {
    pub id: i64,
    pub user_id: i64,
    pub nombre: String,
    pub apellidos: String,
    pub email: String,
    pub puesto: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Persona {
    pub fn nombre_completo(&self) -> String {
        format!("{} {}", self.nombre, self.apellidos)
    }
}

impl From<&Persona> for Address {
    fn from(persona: &Persona) -> Self {
        Address::new(&persona.email).with_name(persona.nombre_completo())
    }
}
