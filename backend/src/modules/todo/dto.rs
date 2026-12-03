//! M13 待办（Todo）的 DTO。
//!
//! 与项目任务 DTO 刻意分开：Todo 没有阶段 / 知识点 / 学习时长 / 状态机，
//! 只有标题、备注、可选截止日期与完成时间。

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::{AppError, AppResult, TodoStatus, double_option};

#[derive(Debug, sqlx::FromRow)]
pub struct TodoRow {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub title: String,
    pub note: Option<String>,
    pub status: String,
    pub due_date: Option<NaiveDate>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct TodoItem {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub title: String,
    pub note: Option<String>,
    pub status: TodoStatus,
    pub due_date: Option<NaiveDate>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl TryFrom<TodoRow> for TodoItem {
    type Error = AppError;

    fn try_from(row: TodoRow) -> AppResult<Self> {
        Ok(Self {
            id: row.id,
            project_id: row.project_id,
            title: row.title,
            note: row.note,
            status: TodoStatus::parse(&row.status)?,
            due_date: row.due_date,
            completed_at: row.completed_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

/// 首页快捷组件用的计数（只统计当前用户）。
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct TodoSummary {
    pub open: i64,
    pub today: i64,
    pub overdue: i64,
    pub done_today: i64,
}

#[derive(Debug, Serialize)]
pub struct TodoListData {
    pub items: Vec<TodoItem>,
    pub total: i64,
    pub summary: TodoSummary,
}

/// 列表查询。`view` 为 all / today / overdue；`today` 由前端按业务时区传入。
#[derive(Debug, Deserialize)]
pub struct TodoQuery {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub view: Option<String>,
    pub status: Option<TodoStatus>,
    pub today: Option<NaiveDate>,
}

impl TodoQuery {
    /// 返回 (limit, offset)
    pub fn window(&self) -> (i64, i64) {
        let page = self.page.unwrap_or(1).max(1);
        let page_size = self.page_size.unwrap_or(50).clamp(1, 100);
        (page_size, (page - 1) * page_size)
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateTodoRequest {
    pub title: String,
    pub note: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub project_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTodoRequest {
    pub title: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    pub note: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    pub due_date: Option<Option<NaiveDate>>,
    #[serde(default, deserialize_with = "double_option")]
    pub project_id: Option<Option<Uuid>>,
    pub status: Option<TodoStatus>,
}
