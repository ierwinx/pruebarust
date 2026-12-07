mod support;

use app::http::guards::ApiTokens;
use app::models::{Alumno, User};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

use support::{alumno_en, calificacion, docente_de, signed_in};

/// The path of the report card link on a student's page.
async fn enlace_de_boleta(app: &Application, user: &User, alumno: &Alumno) -> String {
    let response = app.get(format!("/alumnos/{}", alumno.id)).acting_as(user).await;
    let page = response.assert_inertia();
    let url = page
        .prop("boleta")
        .and_then(|url| url.as_str())
        .expect("the page links the report card");

    url[url.find("/boletas/").expect("a report card URL")..].to_owned()
}

// 5. Sensitive data...

#[laravel::test]
async fn medical_notes_are_encrypted_at_rest(app: Application) -> laravel::Result<()> {
    let editor = signed_in(User::factory().editor()).await?;

    app.post("/alumnos")
        .acting_as(&editor)
        .form([
            ("matricula", "T-1"),
            ("nombre", "Luis"),
            ("apellidos", "Mora"),
            ("grado", "1"),
            ("grupo", "A"),
            ("fecha_nacimiento", "2018-04-01"),
            ("observaciones", "Alergia a la penicilina"),
        ])
        .await
        .assert_redirect();

    let alumno = Alumno::first_where(Alumno::matricula.eq("T-1"))
        .await?
        .expect("the student");
    let guardado = db::query!("SELECT observaciones FROM alumnos WHERE id = {alumno.id}")
        .scalar::<String>()
        .await?
        .unwrap_or_default();
    assert!(!guardado.is_empty() && !guardado.contains("penicilina"));

    app.get(format!("/alumnos/{}", alumno.id))
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("observaciones", "Alergia a la penicilina");
    app.get("/alumnos")
        .acting_as(&editor)
        .await
        .assert_dont_see("penicilina");

    Ok(())
}

#[laravel::test]
async fn report_cards_need_a_valid_signature(app: Application) -> laravel::Result<()> {
    let alumno = create!(Alumno {
        matricula: "B-1",
        nombre: "Luis (Lucho)",
        apellidos: "Mora",
        grado: 1,
        grupo: "A",
        fecha_nacimiento: laravel::time::civil::date(2018, 4, 1),
        observaciones: Some("Asma"),
    })
    .await?;
    let otro = Alumno::factory().create().await?;
    calificacion(&alumno, "Historia").await?;
    let docente = docente_de(&alumno).await?;
    let enlace = enlace_de_boleta(&app, &docente, &alumno).await;

    let boleta = app.get(&enlace).await;
    boleta
        .assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_header("cache-control", "private, no-store");
    let pdf = boleta.text();
    assert!(pdf.starts_with("%PDF-") && pdf.trim_end().ends_with("%%EOF"));
    assert!(pdf.contains(r"(Luis \(Lucho\) Mora)") && pdf.contains("(Historia)"));
    assert!(!pdf.contains("Asma"), "the report card leaves the medical notes out");

    app.get(format!("/boletas/{}", alumno.id)).await.assert_forbidden();
    app.get(enlace.replace(&format!("/boletas/{}", alumno.id), &format!("/boletas/{}", otro.id)))
        .await
        .assert_forbidden();

    app.travel(8.days());
    app.get(&enlace).await.assert_forbidden();

    Ok(())
}

// 6. API with tokens and CORS...

fn app_con_portal() -> Application {
    app::testing::configure()
        .with_env("CORS_ALLOWED_ORIGINS", "https://portal.escuela.test")
        .create()
}

#[laravel::test]
async fn the_api_needs_a_valid_token(app: Application) -> laravel::Result<()> {
    app.get("/api/alumnos")
        .header("accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/alumnos")
        .token("inventado")
        .header("accept", "application/json")
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn api_tokens_are_shown_once_and_stored_hashed(app: Application) -> laravel::Result<()> {
    let propio = alumno_en(1, "A").await?;
    let ajeno = alumno_en(4, "B").await?;
    let docente = docente_de(&propio).await?;

    app.post("/token")
        .acting_as(&docente)
        .form([("password", "mala")])
        .await
        .assert_invalid(&["password"]);
    let generado = app
        .post("/token")
        .acting_as(&docente)
        .form([("password", "password")])
        .await;
    generado.assert_redirect();
    let docente = User::find_or_fail(docente.id).await?;

    let cuenta = app
        .get("/cuenta")
        .acting_as(&docente)
        .with_cookies_from(&generado)
        .await;
    let page = cuenta.assert_inertia();
    let token = page.page().flash["token"].as_str().expect("the token, once").to_owned();
    page.equals("tiene_token", true);
    app.get("/cuenta")
        .acting_as(&docente)
        .with_cookies_from(&cuenta)
        .await
        .assert_inertia()
        .missing_flash("token");

    app.assert_database_has(
        "users",
        json!({ "id": docente.id, "api_token": ApiTokens::hash(&token) }),
    )
    .await;
    app.assert_database_missing("users", json!({ "api_token": token }))
        .await;

    app.get("/api/alumnos")
        .token(&token)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.id", propio.id)
        .assert_json_missing_path("data.0.observaciones");
    app.get(format!("/api/alumnos/{}", propio.id))
        .token(&token)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json_path("alumno.matricula", propio.matricula.as_str());
    app.get(format!("/api/alumnos/{}", ajeno.id))
        .token(&token)
        .header("accept", "application/json")
        .await
        .assert_not_found();

    app.delete("/token").acting_as(&docente).await.assert_redirect();
    app.get("/api/alumnos")
        .token(&token)
        .header("accept", "application/json")
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test(app = app_con_portal)]
async fn only_listed_origins_may_call_the_api(app: Application) {
    app.get("/api/version")
        .header("origin", "https://portal.escuela.test")
        .await
        .assert_header("access-control-allow-origin", "https://portal.escuela.test");
    app.get("/api/version")
        .header("origin", "https://malicioso.test")
        .await
        .assert_header_missing("access-control-allow-origin");
}

#[laravel::test]
async fn no_origin_may_call_the_api_unless_listed(app: Application) {
    app.get("/api/version")
        .header("origin", "https://portal.escuela.test")
        .await
        .assert_ok()
        .assert_header_missing("access-control-allow-origin");
}

#[laravel::test]
async fn the_api_is_rate_limited(app: Application) {
    for _ in 0..60 {
        app.get("/api/version").await.assert_ok();
    }

    app.get("/api/version").await.assert_status(429);
}

// 7. Headers and session...

#[laravel::test]
async fn hsts_is_sent_only_when_the_local_proxy_says_https(app: Application) {
    app.get("/login")
        .with_ip([127, 0, 0, 1])
        .header("x-forwarded-proto", "https")
        .await
        .assert_header("strict-transport-security", "max-age=31536000; includeSubDomains");
    app.get("/login")
        .with_ip([203, 0, 113, 7])
        .header("x-forwarded-proto", "https")
        .await
        .assert_header_missing("strict-transport-security");
}

#[laravel::test]
async fn pages_send_a_strict_content_security_policy(app: Application) {
    let response = app.get("/login").await;
    response
        .assert_ok()
        .assert_header("referrer-policy", "strict-origin-when-cross-origin")
        .assert_header_present("permissions-policy")
        .assert_header("x-frame-options", "SAMEORIGIN")
        .assert_header_missing("strict-transport-security");

    let csp = response
        .header("content-security-policy")
        .expect("a CSP header")
        .to_owned();
    assert!(csp.contains("'strict-dynamic'") && csp.contains("object-src 'none'"));
    let nonce = csp
        .split("'nonce-")
        .nth(1)
        .and_then(|rest| rest.split('\'').next())
        .expect("a nonce");
    response.assert_see_html(&format!("nonce=\"{nonce}\""));

    let otro = app.get("/login").await;
    assert_ne!(
        otro.header("content-security-policy"),
        Some(csp.as_str()),
        "a new nonce per request"
    );
}
