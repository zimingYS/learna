//! M12 AI 智能服务：学习分析的编排与取数。
//!
//! 只做「读本用户数据 → 调 ai-service → 校验返回」，**不写任何业务表**。
//! 变更提案（`plan_change`）与路线生成属后续阶段，不在此模块预埋。

pub mod context;
pub mod dto;
pub mod goal_suggest;
pub mod goal_suggest_dto;
pub mod handler;
pub mod milestone_suggest;
pub mod milestone_suggest_dto;
pub mod priority;
pub mod priority_dto;
pub mod question;
pub mod question_dto;
pub mod question_rules;
pub mod roadmap;
pub mod roadmap_dto;
pub mod roadmap_rules;
pub mod rules;
pub mod service;
pub mod task_breakdown;
pub mod task_breakdown_dto;

pub use handler::{
    analyze, breakdown_tasks, generate_questions, generate_roadmap, status, suggest_goals,
    suggest_milestones, suggest_priority,
};
