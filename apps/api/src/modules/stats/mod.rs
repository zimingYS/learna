//! Read-only statistics module. It owns no tables and computes V0.1 metrics live.
//!
//! Implemented in PoC stage P2.

mod model;
mod repo;
pub mod routes;
pub mod service;

pub use model::{MasteryOverview, ProjectPeriodStats, ReviewOverview};
