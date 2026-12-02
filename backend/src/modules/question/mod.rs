//! M08 题库模块：题目 CRUD、版本、审核状态机与判分规则。
//!
//! 分层：`rules` / `grading` 是纯函数（无 SQL），便于表驱动单测。

pub mod ai;
pub mod dto;
pub mod grading;
pub mod handler;
pub mod rules;
pub mod service;
pub mod set;
pub mod set_dto;
pub mod wrong_question;
