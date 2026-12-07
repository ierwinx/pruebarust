//! HTTPS in front of the application's own server.
//!
//! Laravel for Rust serves plain HTTP and keeps its server (graceful shutdown, ticks, background
//! work) to itself, so this module terminates TLS on `HTTPS_PORT` and forwards each request to that
//! server on loopback, adding `X-Forwarded-For`, `-Host` and `-Proto`. The app trusts those headers
//! only from loopback, so it sees the request as secure and its cookies come out `Secure`.

use std::convert::Infallible;
use std::net::{IpAddr, SocketAddr};
use std::path::Path;
use std::sync::Arc;

use http_body_util::{Either, Full};
use hyper::body::{Bytes, Incoming};
use hyper::header::{self, HeaderName, HeaderValue};
use hyper::{Request, Response, StatusCode, Uri, Version};
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::conn::auto;
use laravel::config::Env;
use tokio_rustls::TlsAcceptor;
use tokio_rustls::rustls::ServerConfig;
use tokio_rustls::rustls::crypto::aws_lc_rs;
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer};

type Body = Either<Incoming, Full<Bytes>>;

const HOP_BY_HOP: [HeaderName; 5] = [
    header::CONNECTION,
    HeaderName::from_static("keep-alive"),
    header::PROXY_AUTHORIZATION,
    header::TE,
    header::UPGRADE,
];

/// Listens on `HTTPS_PORT` when it is set and serves from a thread of its own, so the
/// application keeps its runtime to itself. Without `HTTPS_PORT` it does nothing.
pub fn start() -> Result<(), String> {
    let env = Env::from_process();
    let Some(port) = env.get::<u16>("HTTPS_PORT") else {
        return Ok(());
    };
    // On macOS an unprivileged process may bind a port below 1024 only on every interface, not on
    // 127.0.0.1, so the default listens everywhere.
    let host: IpAddr = env.get("HTTPS_HOST").unwrap_or(IpAddr::from([0u16; 8]));
    let upstream = format!(
        "{}:{}",
        env.get::<String>("SERVER_HOST").unwrap_or_else(|| "127.0.0.1".into()),
        env.get::<u16>("SERVER_PORT").unwrap_or(8000),
    );
    let cert = env
        .get::<String>("HTTPS_CERT")
        .unwrap_or_else(|| "storage/certs/localhost.crt".into());
    let key = env
        .get::<String>("HTTPS_KEY")
        .unwrap_or_else(|| "storage/certs/localhost.key".into());

    let fail = |error: &dyn std::fmt::Display| format!("https: {error}");
    ensure_self_signed(Path::new(&cert), Path::new(&key)).map_err(|e| fail(&e))?;
    let tls = tls_config(Path::new(&cert), Path::new(&key)).map_err(|e| fail(&e))?;

    let listener = std::net::TcpListener::bind(SocketAddr::new(host, port))
        .map_err(|e| format!("https: {e} (los puertos menores a 1024 en una IP concreta piden sudo)"))?;
    listener.set_nonblocking(true).map_err(|e| fail(&e))?;

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("https")
        .enable_all()
        .build()
        .map_err(|e| fail(&e))?;

    let suffix = if port == 443 { String::new() } else { format!(":{port}") };
    println!("HTTPS en https://localhost{suffix} → http://{upstream}");

    std::thread::spawn(move || {
        runtime.block_on(async move {
            let listener = tokio::net::TcpListener::from_std(listener).expect("listener in runtime");
            serve(listener, TlsAcceptor::from(Arc::new(tls)), Arc::from(upstream)).await;
        });
    });

    Ok(())
}

async fn serve(listener: tokio::net::TcpListener, acceptor: TlsAcceptor, upstream: Arc<str>) {
    let client: Client<HttpConnector, Incoming> = Client::builder(TokioExecutor::new()).build_http();

    loop {
        let Ok((stream, peer)) = listener.accept().await else {
            continue;
        };
        let (acceptor, client, upstream) = (acceptor.clone(), client.clone(), upstream.clone());

        tokio::spawn(async move {
            let Ok(tls) = acceptor.accept(stream).await else { return };
            let service = hyper::service::service_fn(move |request| {
                forward(client.clone(), upstream.clone(), peer.ip(), request)
            });
            let _ = auto::Builder::new(TokioExecutor::new())
                .serve_connection(TokioIo::new(tls), service)
                .await;
        });
    }
}

async fn forward(
    client: Client<HttpConnector, Incoming>,
    upstream: Arc<str>,
    peer: IpAddr,
    mut request: Request<Incoming>,
) -> Result<Response<Body>, Infallible> {
    // HTTP/2 carries the host in the URI's authority instead of a Host header.
    let host = request.headers().get(header::HOST).cloned().or_else(|| {
        request
            .uri()
            .authority()
            .and_then(|a| HeaderValue::from_str(a.as_str()).ok())
    });
    let path = request.uri().path_and_query().map_or("/", |p| p.as_str());
    *request.uri_mut() = Uri::try_from(format!("http://{upstream}{path}")).expect("valid upstream URI");
    *request.version_mut() = Version::HTTP_11;

    let headers = request.headers_mut();
    for name in &HOP_BY_HOP {
        headers.remove(name);
    }
    if let Some(host) = host {
        headers.insert(header::HOST, host.clone());
        headers.insert("x-forwarded-host", host);
    }
    headers.insert(
        "x-forwarded-for",
        HeaderValue::from_str(&peer.to_string()).expect("IP header"),
    );
    headers.insert("x-forwarded-proto", HeaderValue::from_static("https"));

    Ok(match client.request(request).await {
        Ok(response) => response.map(Either::Left),
        Err(error) => {
            tracing::warn!(%error, "https: la app no respondió");
            let mut response = Response::new(Either::Right(Full::from("Bad Gateway")));
            *response.status_mut() = StatusCode::BAD_GATEWAY;
            response
        }
    })
}

fn tls_config(cert: &Path, key: &Path) -> Result<ServerConfig, Box<dyn std::error::Error>> {
    let chain = CertificateDer::pem_file_iter(cert)?.collect::<Result<Vec<_>, _>>()?;
    let key = PrivateKeyDer::from_pem_file(key)?;

    let mut config = ServerConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_single_cert(chain, key)?;
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];

    Ok(config)
}

/// Writes a self-signed certificate for localhost when `cert` doesn't exist yet. Browsers warn
/// about it until you trust it.
fn ensure_self_signed(cert: &Path, key: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if cert.exists() {
        return Ok(());
    }

    let names = vec!["localhost".to_string(), "127.0.0.1".to_string(), "::1".to_string()];
    let generated = rcgen::generate_simple_self_signed(names)?;

    for path in [cert, key] {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
    }
    write_private(key, generated.signing_key.serialize_pem().as_bytes())?;
    std::fs::write(cert, generated.cert.pem())?;

    println!("Certificado autofirmado creado en {}", cert.display());
    Ok(())
}

#[cfg(unix)]
fn write_private(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;

    std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?
        .write_all(contents)
}

#[cfg(not(unix))]
fn write_private(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    std::fs::write(path, contents)
}
