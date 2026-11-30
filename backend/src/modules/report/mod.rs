//! M11 数据分析模块：只读聚合，无自有表、无写路径。
//!
//! 分层：`rules` 负责区间/参数；`queries` 集中聚合 SQL；`service` 编排快照事务；
//! `dto` 只定义对外结构。计划/生活分节未实现（ADR-015 D-74）。

pub mod dto;
pub mod handler;
pub mod queries;
pub mod rules;
pub mod service;
