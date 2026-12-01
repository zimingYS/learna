//! M02 学习项目管理：项目本体、生命周期、归档与受控删除。

pub mod commitment;
pub mod delete;
pub mod dto;
pub mod event;
pub mod handler;
pub mod priority;
pub mod rules;
pub mod scheduling_dto;
pub mod scheduling_rules;
pub mod service;

pub use dto::{ProjectItem, ProjectListData};
pub use handler::{
    activate, archive, cancel_priority_override, commitment_status, complete, create,
    create_commitment_rule, create_priority_override, delete, delete_commitment_rule, detail,
    extend_deadline, list, list_commitment_rules, list_priority_overrides, list_project_events,
    pause, purge, reopen, resume, update, update_commitment_rule, update_priority_override,
};
pub use rules::ProjectAction;
