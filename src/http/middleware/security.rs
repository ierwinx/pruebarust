use laravel::http::{HeaderValue, Next, Request, Response, middleware};
use laravel::view;

/// The headers the framework's own `SecurityHeaders` leaves out. A header the handler already set wins.
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let secure = request.is_secure();
    let nonce = laravel::str::random(32);
    view::use_csp_nonce(&nonce);

    let mut response = next.run(request).await;
    let headers = response.headers_mut();

    let csp = format!(
        "script-src 'nonce-{nonce}' 'strict-dynamic'; object-src 'none'; base-uri 'none'; frame-ancestors 'self'; form-action 'self'"
    );
    if let Ok(csp) = HeaderValue::from_str(&csp) {
        headers.entry("content-security-policy").or_insert(csp);
    }
    headers
        .entry("referrer-policy")
        .or_insert(HeaderValue::from_static("strict-origin-when-cross-origin"));
    headers.entry("permissions-policy").or_insert(HeaderValue::from_static(
        "camera=(), microphone=(), geolocation=(), payment=()",
    ));
    headers
        .entry("cross-origin-opener-policy")
        .or_insert(HeaderValue::from_static("same-origin"));
    if secure {
        headers
            .entry("strict-transport-security")
            .or_insert(HeaderValue::from_static("max-age=31536000; includeSubDomains"));
    }

    response
}
