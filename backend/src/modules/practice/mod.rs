//! M08 练习模块：会话编排、抽题、提交作答与交卷。
//!
//! 分层：`selector` 只做抽题 SQL；`service` 负责事务边界与状态机。

pub mod dto;
pub mod handler;
pub mod selector;
pub mod service;
