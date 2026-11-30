//! M10 生活记录模块：四类记录、AI 授权与批量导入。
//!
//! 生活记录是可选模块：本模块不得被核心学习流程依赖（ADR-019 D-93 / D-97）。

pub mod consent_service;
pub mod dto;
pub mod handler;
pub mod import;
pub mod record_service;
pub mod rules;
