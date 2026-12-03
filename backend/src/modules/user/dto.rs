//! M01 用户资料与账号数据权利 DTO。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub struct UserProfileRow {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct UserProfileDto {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<UserProfileRow> for UserProfileDto {
    fn from(row: UserProfileRow) -> Self {
        Self {
            id: row.id,
            email: row.email,
            display_name: row.display_name,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateProfileRequest {
    pub display_name: String,
}

#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Deserialize)]
pub struct DeleteAccountRequest {
    pub password: String,
    /// 必须与账号当前邮箱完全一致，用于防止误删。
    pub confirm_email: String,
}

/// 数据导出：用户资料 + 主要业务表快照（按 owner 过滤）。
#[derive(Debug, Serialize)]
pub struct UserExportData {
    pub exported_at: DateTime<Utc>,
    pub user: UserProfileDto,
    pub projects: serde_json::Value,
    pub project_goals: serde_json::Value,
    pub roadmaps: serde_json::Value,
    pub stages: serde_json::Value,
    pub milestones: serde_json::Value,
    pub tasks: serde_json::Value,
    pub contents: serde_json::Value,
    pub project_contents: serde_json::Value,
    pub sessions: serde_json::Value,
    pub evidence: serde_json::Value,
    pub mastery_assessments: serde_json::Value,
    pub overall_mastery: serde_json::Value,
    pub review_items: serde_json::Value,
    pub questions: serde_json::Value,
    pub practice_sessions: serde_json::Value,
    pub artifacts: serde_json::Value,
    pub life_records: serde_json::Value,
    pub proposals: serde_json::Value,
}
