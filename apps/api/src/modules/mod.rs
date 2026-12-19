//! Business modules for the Learna V0.1 API.
//!
//! Each module owns its tables. Cross-module access goes through public service
//! functions; query modules are the only read-only exception.

pub mod accounts;
pub mod ai;
pub mod attachments;
pub mod automation;
pub mod availability;
pub mod focus;
pub mod kb;
pub mod mastery;
pub mod planning;
pub mod practice;
pub mod privacy;
pub mod projects;
pub mod qa;
pub mod records;
pub mod reports;
pub mod search;
pub mod sharing;
pub mod stats;
pub mod tags;
pub mod templates;
