//! M04 调度模块：每日学习目标、手工计划活动、冲突检测与可解释优先级建议。
//!
//! Phase 2 追加动态优先级评分与按日超载建议；AI 自动排期仍不在本模块。
//! 计划活动不代表实际学习，标记 completed 不写 LearningSession。

pub mod activity_service;
pub mod dto;
pub mod goal_service;
pub mod handler;
pub mod link_service;
pub mod priority;
pub mod priority_dto;
pub mod rules;
