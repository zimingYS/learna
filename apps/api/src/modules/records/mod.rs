//! Records module: daily archives, multi-project records, and revisions.
//!
//! Tables: `daily_archives`, `record_sessions`, `record_entries`,
//! `record_revisions`. Implemented in PoC stage P2.

mod model;
mod repo;
pub mod routes;
mod service;

pub use model::{Archive, ArchiveEntry, ArchiveSection, Record, RecordEntry};
pub use service::{create_copied_record, create_focus_record_tx, get_archive, get_record};
