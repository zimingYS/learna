//! Business modules for the Learna V0.1 API.
//!
//! Each module owns its tables. Cross-module access goes through public service
//! functions; query modules are the only read-only exception.

pub mod accounts;
pub mod ai;
pub mod kb;
pub mod planning;
pub mod projects;
pub mod records;
pub mod stats;
