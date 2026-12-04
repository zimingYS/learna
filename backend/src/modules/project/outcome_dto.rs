//! 项目最终成果（ProjectOutcome）DTO。
//!
//! 一个项目可拥有多个最终成果；`sort_order` 最小且 `status=active` 的第一条
//! 同步到 `learning_projects.outcome_*`，用于兼容项目列表与概览。

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::types::chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::shared::double_option;

/// 成果行（`project_outcomes` 的物理形状）
#[derive(Debug, sqlx::FromRow)]
pub struct ProjectOutcomeRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub target_at: Option<DateTime<Utc>>,
    pub outcome_type: String,
    pub metadata: Option<Value>,
    pub sort_order: i32,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 成果响应
#[derive(Debug, Serialize)]
pub struct ProjectOutcomeItem {
    pub id: Uuid,
    pub project_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub target_at: Option<DateTime<Utc>>,
    pub outcome_type: String,
    pub metadata: Option<Value>,
    pub sort_order: i32,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ProjectOutcomeRow> for ProjectOutcomeItem {
    fn from(row: ProjectOutcomeRow) -> Self {
        Self {
            id: row.id,
            project_id: row.project_id,
            title: row.title,
            description: row.description,
            target_at: row.target_at,
            outcome_type: row.outcome_type,
            metadata: row.metadata,
            sort_order: row.sort_order,
            status: row.status,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// 成果列表数据
#[derive(Debug, Serialize)]
pub struct ProjectOutcomeListData {
    pub items: Vec<ProjectOutcomeItem>,
}

/// 创建成果请求
#[derive(Debug, Deserialize)]
pub struct CreateProjectOutcomeRequest {
    pub title: String,
    pub description: Option<String>,
    pub target_at: Option<DateTime<Utc>>,
    pub outcome_type: Option<String>,
    pub metadata: Option<Value>,
    pub sort_order: Option<i32>,
}

/// 更新成果请求（可空字段三态）
#[derive(Debug, Deserialize)]
pub struct UpdateProjectOutcomeRequest {
    pub title: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    pub description: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    pub target_at: Option<Option<DateTime<Utc>>>,
    pub outcome_type: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    pub metadata: Option<Option<Value>>,
    pub sort_order: Option<i32>,
    pub status: Option<String>,
}
