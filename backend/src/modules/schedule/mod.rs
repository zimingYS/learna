//! M04 调度模块：每日学习目标、手工计划活动与时间冲突检测。
//!
//! Phase 1 只做手工排计划；动态优先级、AI 自动排期与超载建议不在本模块
//! （ADR-017 D-86）。计划活动不代表实际学习，标记 completed 不写 LearningSession。

pub mod activity_service;
pub mod dto;
pub mod goal_service;
pub mod handler;
pub mod rules;
