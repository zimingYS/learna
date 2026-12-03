//! M09 实践成果模块：成果 CRUD、外部链接与技能点关联。
//!
//! 分层：`rules` / `asset_rules` 是纯函数（无 SQL）；附件在 Phase 2（ADR-025）。

pub mod asset;
pub mod asset_dto;
pub mod asset_rules;
pub mod dto;
pub mod handler;
pub mod rules;
pub mod service;
