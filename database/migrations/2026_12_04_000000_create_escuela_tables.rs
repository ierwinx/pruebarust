use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("personas", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("nombre").length(80);
            table.string("apellidos").length(80);
            table.string("email").unique();
            table.string("puesto").length(80);
            table.timestamps();

            table.unique(["user_id"]);
        })
        .await?;

    tx.schema()
        .create("alumnos", |table| {
            table.id();
            table.string("matricula").length(20).unique();
            table.string("nombre").length(80);
            table.string("apellidos").length(80);
            table.small_integer("grado");
            table.char("grupo").length(1);
            table.date("fecha_nacimiento");
            table.timestamps();

            table.index(["grado", "grupo"]);
        })
        .await?;

    tx.schema()
        .create("calificaciones", |table| {
            table.id();
            table.foreign_id("alumno_id").constrained().cascade_on_delete();
            table.string("materia").length(40);
            table.small_integer("periodo");
            table.boolean("presento_examen").default(false);
            table.date("fecha_examen").nullable();
            table.decimal("calificacion", 4, 1).nullable();
            table.timestamps();

            table.unique(["alumno_id", "materia", "periodo"]);
        })
        .await
}
