//! M13 轻量待办清单：独立于项目任务，完成写 `completed_at`。

pub mod dto;
pub mod handler;
pub mod rules;
pub mod service;

pub use dto::{
    CreateTodoRequest, TodoItem, TodoListData, TodoQuery, TodoSummary, UpdateTodoRequest,
};
pub use handler::{create, delete, list, update};
