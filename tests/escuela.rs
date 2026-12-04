use app::models::{Alumno, Persona, User, UserFactory};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn signed_in(factory: UserFactory) -> laravel::Result<User> {
    let user = factory.create().await?;
    create!(Persona {
        user_id: user.id,
        nombre: "Ana",
        apellidos: "Ruiz",
        email: &user.username,
        puesto: "Docente",
    })
    .await?;

    Ok(user)
}

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get("/alumnos").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_log_in_with_their_username(app: Application) -> laravel::Result<()> {
    let user = signed_in(User::factory()).await?;

    app.post("/login")
        .form([("username", user.username.as_str()), ("password", "mala")])
        .await
        .assert_guest();

    app.post("/login")
        .form([("username", user.username.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/alumnos")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn read_only_users_cannot_change_anything(app: Application) -> laravel::Result<()> {
    let viewer = signed_in(User::factory()).await?;
    let alumno = Alumno::factory().create().await?;
    let path = format!("/alumnos/{}", alumno.id);

    app.get("/alumnos")
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Alumnos/Index");
    app.get(&path).acting_as(&viewer).await.assert_ok();
    app.get("/alumnos/create").acting_as(&viewer).await.assert_forbidden();
    app.get(format!("{path}/edit"))
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.post("/alumnos").acting_as(&viewer).await.assert_forbidden();
    app.delete(&path).acting_as(&viewer).await.assert_forbidden();

    app.assert_database_has("alumnos", json!({ "id": alumno.id })).await;

    Ok(())
}

#[laravel::test]
async fn editors_manage_students_and_grades(app: Application) -> laravel::Result<()> {
    let editor = signed_in(User::factory().editor()).await?;

    app.post("/alumnos")
        .acting_as(&editor)
        .form([
            ("matricula", "t-1"),
            ("nombre", "Luis"),
            ("apellidos", "Mora"),
            ("grado", "2"),
            ("grupo", "B"),
            ("fecha_nacimiento", "2018-04-01"),
        ])
        .await
        .assert_redirect();
    app.assert_database_has("alumnos", json!({ "matricula": "T-1", "grado": 2 }))
        .await;

    let alumno = Alumno::factory().create().await?;
    let path = format!("/alumnos/{}", alumno.id);

    app.put(&path)
        .acting_as(&editor)
        .form([
            ("matricula", "T-2"),
            ("nombre", "Luis"),
            ("apellidos", "Mora"),
            ("grado", "3"),
            ("grupo", "C"),
            ("fecha_nacimiento", "2018-04-01"),
        ])
        .await
        .assert_redirect();
    app.assert_database_has("alumnos", json!({ "id": alumno.id, "matricula": "T-2" }))
        .await;

    let grade = [
        ("materia", "Historia"),
        ("periodo", "1"),
        ("presento_examen", "1"),
        ("fecha_examen", "2026-11-10"),
        ("calificacion", "8.5"),
    ];
    for _ in 0..2 {
        app.post(format!("{path}/calificaciones"))
            .acting_as(&editor)
            .form(grade)
            .await
            .assert_redirect();
    }
    app.assert_database_count("calificaciones", 1).await;

    app.get(&path).acting_as(&editor).await.assert_ok();
    app.get("/alumnos?examen=al_dia&buscar=mora&grado=3")
        .acting_as(&editor)
        .await
        .assert_ok();

    app.delete(&path).acting_as(&editor).await.assert_redirect();
    app.assert_database_missing("alumnos", json!({ "id": alumno.id })).await;
    app.assert_database_count("calificaciones", 0).await;

    Ok(())
}

#[laravel::test]
async fn exam_fields_depend_on_whether_it_was_taken(app: Application) -> laravel::Result<()> {
    let editor = signed_in(User::factory().editor()).await?;
    let alumno = Alumno::factory().create().await?;

    app.post(format!("/alumnos/{}/calificaciones", alumno.id))
        .acting_as(&editor)
        .form([
            ("materia", "Historia"),
            ("periodo", "1"),
            ("presento_examen", "0"),
            ("calificacion", "9"),
        ])
        .await;
    app.assert_database_count("calificaciones", 0).await;

    app.post(format!("/alumnos/{}/calificaciones", alumno.id))
        .acting_as(&editor)
        .form([("materia", "Historia"), ("periodo", "1"), ("presento_examen", "0")])
        .await;
    app.assert_database_count("calificaciones", 1).await;

    Ok(())
}
