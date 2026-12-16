# static-files-actix-web

Compatibility facade for [`actix-web-static-files`](https://crates.io/crates/actix-web-static-files).

Actix Web integration is maintained in `actix-web-static-files`; this crate re-exports that implementation for the reserved `static-files-actix-web` name.

## Usage

```toml
[dependencies]
actix-web = "4"
static-files = "0.3.1"
static-files-actix-web = { version = "4", features = ["static-files-03"] }

[build-dependencies]
static-files = "0.3.1"
```

```rust, ignore
use static_files_actix_web::ResourceFiles;
```

## Version compatibility

- Crate major version tracks `actix-web` `4.x` and `actix-web-static-files` `4.x`.
- `static-files` API lines are separate Cargo features: default `static-files-03`, optional legacy `static-files-02`.
- Incompatible `static-files` lines are additive features; changing the default or removing a line is a breaking version change.
