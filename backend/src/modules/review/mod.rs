//! M07 复习管理模块：复习队列、复习记录、间隔调度。
//!
//! 分层：`scheduler` / `eligibility` / `rules` 是纯函数（无 SQL），便于单测。

pub mod dto;
pub mod eligibility;
pub mod handler;
pub mod rules;
pub mod scheduler;
pub mod service;
