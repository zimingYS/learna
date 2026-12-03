//! M04 学习任务与依赖：软删除、状态迁移、前置依赖图。

pub mod dto;
pub mod graph;
pub mod handler;
pub mod rules;
pub mod service;
pub mod task_content;

pub use dto::{TaskContentItem, TaskContentListData, TaskItem, TaskListData};
pub use handler::{
    create, create_content, create_dependency, delete, delete_content, delete_dependency, detail,
    list, list_contents, list_dependencies, summaries, update,
};
