//! M12 Phase 1 提案模块：生成、列表、接受、拒绝。
//!
//! 提案是「待用户确认的建议」，不是生效数据：生成只写 `change_proposals(pending)`，
//! 接受才在单事务内应用目标领域变更（ADR-020 D-106）。

mod apply;
pub mod context;
pub mod dto;
pub mod handler;
pub mod payload;
pub mod rules;
pub mod service;
