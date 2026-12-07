mod support;

use app::events::{AlumnoEliminado, PasswordCambiado};
use app::models::{Alumno, Rol, User};
use laravel::auth::ResetPasswordEmail;
use laravel::event;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

use support::{alumno_en, calificacion, docente_de, signed_in};

// 1. Record-level authorization...

#[laravel::test]
async fn teachers_only_see_their_own_groups(app: Application) -> laravel::Result<()> {
    let propio = alumno_en(1, "A").await?;
    let ajeno = alumno_en(4, "B").await?;
    let docente = docente_de(&propio).await?;
    calificacion(&ajeno, "Historia").await?;

    app.get("/alumnos")
        .acting_as(&docente)
        .await
        .assert_inertia()
        .has_count("alumnos.data", 1)
        .equals("alumnos.data.0.id", propio.id)
        .equals("resumen.alumnos", 1)
        .equals("resumen.pendientes", 0);
    app.get(format!("/alumnos/{}", ajeno.id))
        .acting_as(&docente)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn teachers_only_grade_their_own_groups(app: Application) -> laravel::Result<()> {
    let propio = alumno_en(1, "A").await?;
    let ajeno = alumno_en(4, "B").await?;
    let docente = docente_de(&propio).await?;
    let nota_ajena = calificacion(&ajeno, "Historia").await?;
    let grade = [("materia", "Inglés"), ("periodo", "1"), ("presento_examen", "0")];

    app.post(format!("/alumnos/{}/calificaciones", propio.id))
        .acting_as(&docente)
        .form(grade)
        .await
        .assert_redirect();
    app.get(format!("/alumnos/{}/calificaciones/create", ajeno.id))
        .acting_as(&docente)
        .await
        .assert_not_found();
    app.post(format!("/alumnos/{}/calificaciones", ajeno.id))
        .acting_as(&docente)
        .form(grade)
        .await
        .assert_not_found();

    let path = format!("/calificaciones/{}", nota_ajena.id);
    app.get(format!("{path}/edit"))
        .acting_as(&docente)
        .await
        .assert_not_found();
    app.put(&path).acting_as(&docente).form(grade).await.assert_not_found();
    app.delete(&path).acting_as(&docente).await.assert_not_found();

    app.assert_database_has("calificaciones", json!({ "id": nota_ajena.id, "materia": "Historia" }))
        .await;
    app.assert_database_count("calificaciones", 2).await;

    Ok(())
}

// 2. Classic attacks against what already exists...

#[laravel::test]
async fn cross_site_requests_are_rejected(app: Application) -> laravel::Result<()> {
    let editor = signed_in(User::factory().editor()).await?;
    let alumno = Alumno::factory().create().await?;

    app.delete(format!("/alumnos/{}", alumno.id))
        .acting_as(&editor)
        .header("sec-fetch-site", "cross-site")
        .form([("password", "password")])
        .await
        .assert_status(419);

    app.assert_database_has("alumnos", json!({ "id": alumno.id })).await;

    Ok(())
}

#[laravel::test]
async fn unexpected_fields_are_not_mass_assigned(app: Application) -> laravel::Result<()> {
    let editor = signed_in(User::factory().editor()).await?;
    let alumno = Alumno::factory().create().await?;
    let otro = Alumno::factory().create().await?;

    app.put(format!("/alumnos/{}", alumno.id))
        .acting_as(&editor)
        .form([
            ("id", "999999"),
            ("matricula", "T-9"),
            ("nombre", "Luis"),
            ("apellidos", "Mora"),
            ("grado", "2"),
            ("grupo", "B"),
            ("fecha_nacimiento", "2018-04-01"),
            ("created_at", "2000-01-01 00:00:00"),
        ])
        .await
        .assert_redirect();
    app.post(format!("/alumnos/{}/calificaciones", alumno.id))
        .acting_as(&editor)
        .form([
            ("alumno_id", otro.id.to_string().as_str()),
            ("materia", "Historia"),
            ("periodo", "1"),
            ("presento_examen", "0"),
        ])
        .await
        .assert_redirect();

    let docente = signed_in(User::factory()).await?;
    app.put("/password")
        .acting_as(&docente)
        .form([
            ("current_password", "password"),
            ("password", "Nueva1234"),
            ("password_confirmation", "Nueva1234"),
            ("rol", "editor"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has("alumnos", json!({ "id": alumno.id, "matricula": "T-9" }))
        .await;
    app.assert_database_missing("alumnos", json!({ "id": 999999 })).await;
    app.assert_database_has("calificaciones", json!({ "alumno_id": alumno.id }))
        .await;
    app.assert_database_missing("calificaciones", json!({ "alumno_id": otro.id }))
        .await;
    app.assert_database_has("users", json!({ "id": docente.id, "rol": "docente" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn student_names_are_escaped_in_the_page(app: Application) -> laravel::Result<()> {
    let editor = signed_in(User::factory().editor()).await?;
    let alumno = create!(Alumno {
        matricula: "XSS-1",
        nombre: "<script>alert(1)</script>",
        apellidos: "Mora",
        grado: 1,
        grupo: "A",
        fecha_nacimiento: laravel::time::civil::date(2018, 4, 1),
    })
    .await?;

    app.get(format!("/alumnos/{}", alumno.id))
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_dont_see_html("<script>alert(1)</script>");

    Ok(())
}

#[laravel::test]
async fn search_treats_wildcards_and_quotes_as_text(app: Application) -> laravel::Result<()> {
    let editor = signed_in(User::factory().editor()).await?;
    Alumno::factory().create().await?;

    app.get("/alumnos?buscar=%25")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("alumnos.data", 0);
    app.get("/alumnos?buscar=_")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("alumnos.data", 0);
    app.get("/alumnos?buscar=%27%20or%201%3D1%20--")
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("alumnos.data", 0);

    Ok(())
}

// 3. Account lifecycle...

#[laravel::test]
async fn users_change_their_password(app: Application) -> laravel::Result<()> {
    let user = signed_in(User::factory()).await?;

    app.put("/password")
        .acting_as(&user)
        .form([
            ("current_password", "mala"),
            ("password", "Nueva1234"),
            ("password_confirmation", "Nueva1234"),
        ])
        .await
        .assert_invalid(&["current_password"]);
    app.put("/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "debil"),
            ("password_confirmation", "debil"),
        ])
        .await
        .assert_invalid(&["password"]);
    app.put("/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "Nueva1234"),
            ("password_confirmation", "Nueva1234"),
        ])
        .await
        .assert_redirect();

    app.post("/logout").acting_as(&user).await;
    app.post("/login")
        .form([("username", user.username.as_str()), ("password", "Nueva1234")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_log_out_their_other_devices(app: Application) -> laravel::Result<()> {
    let user = signed_in(User::factory()).await?;
    let events = event::fake().only::<app::events::SesionesCerradas>();

    app.delete("/dispositivos")
        .acting_as(&user)
        .form([("password", "mala")])
        .await
        .assert_invalid(&["password"]);
    app.delete("/dispositivos")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect()
        .assert_authenticated_as(&user);

    events.assert_dispatched_times::<app::events::SesionesCerradas>(1);

    Ok(())
}

#[laravel::test]
async fn users_reset_a_forgotten_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = signed_in(User::factory()).await?;

    app.post("/forgot-password")
        .form([("username", "nadie")])
        .await
        .assert_redirect();
    mail.assert_queued_times::<ResetPasswordEmail>(0);

    app.post("/forgot-password")
        .form([("username", user.username.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    assert!(emails[0].has_to(&user.username));
    let token = emails[0].mailable().token.clone();

    app.post("/reset-password")
        .form([
            ("token", "falso"),
            ("username", user.username.as_str()),
            ("password", "Nueva1234"),
            ("password_confirmation", "Nueva1234"),
        ])
        .await
        .assert_invalid(&["email"]);
    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("username", user.username.as_str()),
            ("password", "Nueva1234"),
            ("password_confirmation", "Nueva1234"),
        ])
        .await
        .assert_redirect_to("/login");
    app.post("/login")
        .form([("username", user.username.as_str()), ("password", "Nueva1234")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn deleting_a_student_asks_for_the_password(app: Application) -> laravel::Result<()> {
    let editor = signed_in(User::factory().editor()).await?;
    let alumno = Alumno::factory().create().await?;
    let path = format!("/alumnos/{}", alumno.id);

    app.delete(&path).acting_as(&editor).await.assert_invalid(&["password"]);
    app.delete(&path)
        .acting_as(&editor)
        .form([("password", "mala")])
        .await
        .assert_invalid(&["password"]);

    app.assert_database_has("alumnos", json!({ "id": alumno.id })).await;

    Ok(())
}

// 4. Audit log...

#[laravel::test]
async fn security_events_are_written_to_the_audit_log(app: Application) -> laravel::Result<()> {
    let editor = signed_in(User::factory().editor()).await?;
    let alumno = Alumno::factory().create().await?;

    app.post("/login")
        .form([("username", "intruso"), ("password", "x")])
        .await;
    app.post(format!("/alumnos/{}/calificaciones", alumno.id))
        .acting_as(&editor)
        .form([("materia", "Historia"), ("periodo", "1"), ("presento_examen", "0")])
        .await
        .assert_redirect();
    app.delete(format!("/alumnos/{}", alumno.id))
        .acting_as(&editor)
        .form([("password", "password")])
        .await
        .assert_redirect();

    app.assert_database_has("bitacora", json!({ "accion": "login_fallido", "user_id": null }))
        .await;
    app.assert_database_has(
        "bitacora",
        json!({ "accion": "calificacion_cambiada", "user_id": editor.id }),
    )
    .await;
    app.assert_database_has(
        "bitacora",
        json!({ "accion": "alumno_eliminado", "user_id": editor.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn password_changes_are_dispatched_as_events(app: Application) -> laravel::Result<()> {
    let user = signed_in(User::factory()).await?;
    let events = event::fake().only::<PasswordCambiado>().only::<AlumnoEliminado>();

    app.put("/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "Nueva1234"),
            ("password_confirmation", "Nueva1234"),
        ])
        .await
        .assert_redirect();

    events.assert_dispatched_where::<PasswordCambiado>(|event| event.user_id == user.id);
    events.assert_not_dispatched::<AlumnoEliminado>();

    Ok(())
}

#[laravel::test]
async fn only_management_reads_the_audit_log(app: Application) -> laravel::Result<()> {
    let docente = signed_in(User::factory()).await?;
    let editor = signed_in(User::factory().editor()).await?;
    assert_eq!(docente.rol, Rol::Docente);

    app.get("/bitacora").acting_as(&docente).await.assert_forbidden();
    app.get("/bitacora")
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Bitacora/Index");

    Ok(())
}
