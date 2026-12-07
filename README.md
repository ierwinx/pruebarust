# Control Escolar — Laravel for Rust

Aplicación de control escolar (alumnos, calificaciones, boletas en PDF, bitácora, tokens de API y dispositivos) hecha con **[Laravel for Rust](https://laravel.com/rust/docs)** en el backend e **Inertia + React + TypeScript + Tailwind** en el frontend.

Es la versión en Rust de un mismo proyecto que también existe en Go ([pruebago](https://github.com/ierwinx/pruebago)), para comparar los dos frameworks con la misma aplicación.

## Requisitos

- Rust (la versión que indica `rust-version` en `Cargo.toml`)
- Node.js y npm
- PostgreSQL

## Instalación

```bash
cp .env.example .env
cargo run -- key:generate    # escribe APP_KEY en .env
npm install && npm run build
cargo run -- migrate --seed
```

## Servidor HTTPS en el puerto 443

Al iniciar el servidor, la aplicación levanta HTTPS en el puerto **443** con un certificado autofirmado:

```bash
cargo run            # o: laravel dev
```

```
Certificado autofirmado creado en storage/certs/localhost.crt
HTTPS en https://localhost → http://127.0.0.1:8000
Server running at `http://127.0.0.1:8000`. Press Ctrl+C to stop.
```

Abre **https://localhost**.

### Cómo funciona

Laravel for Rust (v0.2) solo sirve HTTP y no deja conectar TLS a su servidor, que es el que se encarga del apagado ordenado, las *ticks* y el trabajo en segundo plano. Por eso [`src/https.rs`](src/https.rs) recibe HTTPS en el puerto 443 dentro del mismo proceso (con `rustls` y `hyper`, en un hilo y *runtime* propios) y reenvía cada petición al servidor del framework en `127.0.0.1:SERVER_PORT`, agregando los encabezados `X-Forwarded-For`, `-Host` y `-Proto`. `src/app.rs` confía en esos encabezados solo cuando vienen de loopback, así que la app sabe que la petición es segura: las cookies salen con `Secure` y las respuestas llevan HSTS. Acepta HTTP/2 y HTTP/1.1.

| Variable | Valor por defecto | Para qué sirve |
|---|---|---|
| `HTTPS_PORT` | *(vacío)* | Puerto HTTPS. Si está vacío, solo se sirve HTTP. |
| `HTTPS_HOST` | *(todas las interfaces)* | Dirección donde escucha HTTPS. |
| `HTTPS_CERT` | `storage/certs/localhost.crt` | Certificado (PEM). Se genera si no existe. |
| `HTTPS_KEY` | `storage/certs/localhost.key` | Llave privada (PEM). |
| `SERVER_PORT` | `8000` | Puerto HTTP interno del framework. |

- **macOS** deja abrir el puerto 443 sin `sudo` solo si se escucha en todas las interfaces, por eso `HTTPS_HOST` va vacío. Si lo fijas a `127.0.0.1`, necesitarás `sudo`.
- El certificado es **autofirmado** (generado con `rcgen`): el navegador mostrará una advertencia. Para que macOS confíe en él:

  ```bash
  sudo security add-trusted-cert -d -r trustRoot -k /Library/Keychains/System.keychain storage/certs/localhost.crt
  ```

- `storage/certs/` está en `.gitignore`: la llave privada nunca se sube al repositorio.
- En producción usa un certificado real (por ejemplo, Let's Encrypt) o un balanceador que termine TLS.

> **Postgres.app:** si la primera petición tarda ~30 s y falla, Postgres.app está esperando que permitas la conexión del binario nuevo. Acepta el aviso o desactiva *"Ask for permission when apps connect"* en sus ajustes.

## Comandos útiles

```bash
cargo test                     # pruebas
cargo clippy --all-targets     # lint
cargo fmt                      # formato
cargo run -- route:list        # rutas
cargo run -- queue:work        # worker de colas
npm run types:check            # TypeScript
```

## ¿Por qué Laravel for Rust?

### Ventajas de Rust como lenguaje

- **Seguridad de memoria sin recolector de basura.** El compilador evita *data races*, accesos a memoria liberada y nulos inesperados antes de que el programa corra.
- **Rendimiento de primer nivel** y latencia estable: sin pausas de GC y con un consumo de memoria muy bajo.
- **Sistema de tipos expresivo.** `Option`, `Result`, *enums* con datos y *pattern matching* hacen que muchos errores de negocio no compilen; los errores se propagan con `?` sin repetir código.
- **Un solo binario**, fácil de desplegar y de poner en un contenedor pequeño.
- **Ecosistema async maduro**: `tokio`, `hyper`, `axum` y `rustls` (el frente HTTPS de este proyecto se construyó sobre ellos).
- **Herramientas excelentes**: `cargo`, `clippy` y `rustfmt` vienen integradas.

### Ventajas del framework

- **Todo incluido, al estilo Laravel**: rutas, validación tipada (`Valid<T>`), ORM y consultas tipadas, migraciones SQL, *seeders* y *factories*, sesiones, caché, colas, *workflows* durables, eventos, correo, notificaciones, *broadcasting* e Inertia.
- **Sobre `axum` y `tokio`**: aprovecha el rendimiento del ecosistema async de Rust sin tener que armar cada pieza a mano.
- **Productividad conocida.** Si vienes de Laravel en PHP, los conceptos (middleware, políticas, `migrate`, `queue:work`) se sienten familiares.
- **Seguridad por defecto**: CSRF, cookies cifradas, *hashing* de contraseñas, limitación de peticiones y validación de proxies de confianza.
- **Pruebas de primera clase** con `#[laravel::test]` y *fakes* de colas, correo y demás subsistemas.
- **Apagado ordenado**: termina las peticiones y el trabajo pendiente antes de cerrar.

### Desventajas a considerar

- **Compilación lenta** comparada con Go, sobre todo la primera vez y en modo *release*.
- **Curva de aprendizaje alta**: *ownership*, *lifetimes* y `async` exigen tiempo al principio.
- **Framework joven (v0.2).** La API puede cambiar entre versiones y hay menos ejemplos y *crates* específicos que en Laravel para PHP.
- **No sirve TLS por sí mismo**; por eso este proyecto agrega su propio frente HTTPS.
- **No es Laravel para PHP**: los conceptos se parecen, pero la API es distinta.

## Licencia

MIT. Consulta [LICENSE.md](LICENSE.md).
