use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("update users set rol = 'docente' where rol = 'consulta'")
        .statement()
        .await?;

    tx.schema()
        .create("asignaciones", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.small_integer("grado");
            table.char("grupo").length(1);
            table.timestamps();

            table.unique(["user_id", "grado", "grupo"]);
        })
        .await?;

    tx.schema()
        .create("bitacora", |table| {
            table.id();
            table.foreign_id("user_id").nullable().references("users").null_on_delete();
            table.string("accion").length(40);
            table.string("detalle");
            table.string("ip").length(45).nullable();
            table.timestamps();

            table.index(["created_at"]);
        })
        .await
}
