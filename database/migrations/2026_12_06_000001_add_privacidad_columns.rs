use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("alumnos", |table| {
            table.text("observaciones").nullable();
        })
        .await?;

    tx.schema()
        .alter("users", |table| {
            table.string("api_token").length(64).nullable().unique();
        })
        .await
}
