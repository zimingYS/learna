//! Account-level weekly availability used by planning capacity checks.
//!
//! Tables: `account_availability`.

mod model;
mod repo;
pub mod routes;
mod service;

pub use model::{AvailabilityDay, AvailabilityResponse};
pub use service::{capacity_minutes, get_availability, update_availability};
