//! Project privacy gates and account-level AI switches.
//!
//! Data is classified as P0 (never AI), P1 (explicit grant required) or P2
//! (usable by AI under account switches). Existing `ai_excluded` flags remain
//! independent hard blocks handled by the AI module.

mod model;
mod repo;
pub mod routes;
mod service;

pub use model::{
    AccountAiSettings, AuditEntry, PrivacyGrant, ProjectPrivacy, UpdateAccountAiSettingsRequest,
    UpdateProjectPrivacyRequest,
};
pub use service::{ensure_ai_allowed, get_account_ai_settings, is_ai_allowed, log_audit};
