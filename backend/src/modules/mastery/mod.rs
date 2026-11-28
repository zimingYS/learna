//! M06 掌握度评价：项目级自评、认定投影与只追加的评价历史。
//!
//! 只做「某项目中的某内容」这一层。个人总体掌握（`overall_mastery_assessments` /
//! `overall_mastery`）的聚合算法未定（ERD §12 第 6 项），阶段一**不建表、不写代码**。

pub mod dto;
pub mod handler;
pub mod rules;
pub mod service;

pub use handler::{confirm_assessment, create_assessment, detail_assessment, list_assessments};
