//! M09 实践成果模块：成果 CRUD、外部链接与技能点关联。
//!
//! 分层：`rules` 是纯函数（无 SQL）；附件不在 Phase 1（ADR-014 D-61）。

pub mod dto;
pub mod handler;
pub mod rules;
pub mod service;
