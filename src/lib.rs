//! Compatibility facade for [`actix_web_static_files`], the [Actix Web](https://docs.rs/actix-web/4/actix_web/) integration for [`static-files`](https://docs.rs/static-files/0.3.3/static_files/).
//!
//! `actix-web-static-files` is the maintained Actix Web integration crate.
//! This crate exists for the reserved `static-files-actix-web` name and
//! re-exports the maintained implementation.
//!
//! # Compatibility
//!
//! Incompatible `static-files` releases are supported through additive Cargo
//! features (`static-files-02`, `static-files-03`, ...). The crate version
//! tracks the supported [Actix Web](https://docs.rs/actix-web/4/actix_web/) major version.

pub use actix_web_static_files::*;
