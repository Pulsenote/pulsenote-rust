//! Official Rust client for the [Pulsenote](https://pulsenote.eu) email API.
//!
//! The data-plane client in [`apis`] and [`models`] is generated from the
//! Pulsenote OpenAPI spec (see `scripts/generate.sh`); [`Pulsenote`] is a thin
//! hand-written wrapper that wires up authentication and the base URL and
//! exposes the send operation ergonomically.
//!
//! ```no_run
//! use pulsenote::{Pulsenote, SendEmailDto};
//!
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! let client = Pulsenote::from_env()?;
//!
//! let mut msg = SendEmailDto::new("greg@example.com".to_string());
//! msg.from = Some("noreply@acme.com".to_string());
//! msg.subject = Some("Welcome".to_string());
//! msg.html = Some("<h1>Hi</h1>".to_string());
//!
//! let sent = client.send(msg).await?;
//! # Ok(())
//! # }
//! ```
#![allow(unused_imports)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::empty_docs)]
// openapi-generator style in the generated `apis`/`models`; not our code.
#![allow(clippy::derivable_impls)]
#![allow(clippy::needless_return)]

extern crate reqwest;
extern crate serde;
extern crate serde_json;
extern crate serde_repr;
extern crate url;

pub mod apis;
pub mod models;

mod client;

pub use client::{FromEnvError, Pulsenote, DEFAULT_BASE_URL};

// Re-export the most common types at the crate root so callers can write
// `use pulsenote::{Pulsenote, SendEmailDto, SendEmailResponseDto};`.
pub use models::{SendEmailDto, SendEmailResponseDto};
