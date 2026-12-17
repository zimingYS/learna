//! Accounts module: users, sessions, authentication, and CSRF.
//!
//! Tables: `users`, `sessions`.

mod cookies;
mod error;
mod extractor;
mod model;
mod repo;
mod service;

pub mod middleware;
pub mod routes;

pub use model::CurrentUser;
