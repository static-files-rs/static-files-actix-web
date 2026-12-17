# static-files-actix-web

[Actix Web](https://crates.io/crates/actix-web) integration for embedding [`static-files`](https://crates.io/crates/static-files) resources.

This crate is the reserved-name facade for [`actix-web-static-files`](https://crates.io/crates/actix-web-static-files); it re-exports the maintained Actix Web implementation under the `static-files-actix-web` name.

## Features

- Embeds static assets in the binary at compile time.
- Serves embedded assets through an [Actix Web](https://crates.io/crates/actix-web) [`ResourceFiles`](https://docs.rs/actix-web-static-files/latest/actix_web_static_files/struct.ResourceFiles.html) service.
- ETag generation with `If-None-Match` (`304`) and `If-Match` (`412`) handling.
- `GET` and `HEAD` support, `index.html` resolution, and SPA fallback handling.
- Explicit `static-files` compatibility features (`static-files-02`, `static-files-03`).

## Installation

```toml
[dependencies]
actix-web = "4"
static-files = "0.3.5"
static-files-actix-web = "4"

[build-dependencies]
static-files = "0.3.5"
```

For the legacy `static-files` 0.2 API line:

```toml
static-files-actix-web = { version = "4", default-features = false, features = ["static-files-02"] }
```

## Quick start

Create a `static` directory containing `index.html` and any other assets. Add `build.rs`:

```rust, no_run
use static_files::resource_dir;

fn main() -> std::io::Result<()> {
    resource_dir("./static").build()
}
```

Then serve the generated resources from `src/main.rs`:

```rust, ignore
use actix_web::{App, HttpServer};
use static_files_actix_web::ResourceFiles;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        let generated = generate();
        App::new().service(
            ResourceFiles::new("/", generated).resolve_not_found_to_root(),
        )
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
```

## Runnable example

A complete demo with `build.rs`, generated resources, and an Actix Web server lives in [`examples/demo`](https://github.com/static-files-rs/static-files-actix-web/tree/main/examples/demo):

```bash
cd examples/demo
cargo run
```

The demo listens on `http://127.0.0.1:8080` (override with `BIND=127.0.0.1:3000`). Verify it with:

```bash
curl -i http://127.0.0.1:8080/
curl -i http://127.0.0.1:8080/app.js
curl -i http://127.0.0.1:8080/missing-page   # SPA fallback to index.html
curl -i -X POST http://127.0.0.1:8080/       # 405 Method Not Allowed
```

## Serving behavior

`ResourceFiles::new("/", generate())` serves embedded resources relative to the supplied mount path.

- `GET` and `HEAD` return the matching asset with its MIME type and `ETag`.
- Existing directories resolve to `index.html`; use `do_not_resolve_defaults()` to disable that.
- Use `resolve_not_found_to_root()` or `resolve_not_found_to("app.html")` for SPA fallback.
- `If-None-Match` returns `304 Not Modified`; a failing `If-Match` returns `412 Precondition Failed`.
- Unsupported methods return `405 Method Not Allowed` with `Allow: GET, HEAD`.
- Invalid paths return `400 Bad Request`; missing static resources return `404 Not Found` when no fallback is configured.

## Version compatibility

- Crate major version tracks [`actix-web`](https://crates.io/crates/actix-web) `4.x` and [`actix-web-static-files`](https://crates.io/crates/actix-web-static-files) `4.x`.
- Default features enable `change-detection` and `static-files-03`; optional legacy `static-files-02` is available with `default-features = false`.
- Incompatible `static-files` API lines are additive Cargo features. Changing the default line or removing a supported line is a breaking crate version change.

## License

Dual-licensed under `MIT` or the [Unlicense](http://unlicense.org/).
