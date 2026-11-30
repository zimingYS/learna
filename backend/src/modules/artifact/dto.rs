//! 实践成果域 DTO：成果 / 外部链接 / 技能点关联。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::enums::{ArtifactLinkType, ArtifactType, Contribution};
use crate::shared::patch::double_option;

// ==================== Row（DB 读取） ====================

/// `artifacts` 行。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ArtifactRow {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub project_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub artifact_type: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 列表行：成果标量 + 链接/关联计数。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ArtifactListRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub title: String,
    pub artifact_type: String,
    pub link_count: i64,
    pub content_count: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// `artifact_links` 行。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ArtifactLinkRow {
    pub id: Uuid,
    pub artifact_id: Uuid,
    pub link_type: String,
    pub url: String,
    pub title: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// 技能点关联行（join `learning_contents` 取标题）。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ArtifactContentRow {
    pub content_id: Uuid,
    pub title: String,
    pub contribution: String,
}

// ==================== 对外响应 ====================

/// 列表项。
#[derive(Debug, Clone, Serialize)]
pub struct ArtifactSummaryDto {
    pub id: Uuid,
    pub project_id: Uuid,
    pub title: String,
    pub artifact_type: ArtifactType,
    pub link_count: i64,
    pub content_count: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 链接响应。
#[derive(Debug, Clone, Serialize)]
pub struct ArtifactLinkDto {
    pub link_type: ArtifactLinkType,
    pub url: String,
    pub title: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// 技能点关联响应。
#[derive(Debug, Clone, Serialize)]
pub struct ArtifactContentDto {
    pub content_id: Uuid,
    pub title: String,
    pub contribution: Contribution,
}

/// 成果详情。
#[derive(Debug, Clone, Serialize)]
pub struct ArtifactDetailDto {
    pub id: Uuid,
    pub project_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub artifact_type: ArtifactType,
    pub links: Vec<ArtifactLinkDto>,
    pub contents: Vec<ArtifactContentDto>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 列表数据。
#[derive(Debug, Clone, Serialize)]
pub struct ArtifactListData {
    pub items: Vec<ArtifactSummaryDto>,
    pub total: i64,
}

/// 技能点关联列表数据。
#[derive(Debug, Clone, Serialize)]
pub struct ArtifactContentListData {
    pub items: Vec<ArtifactContentDto>,
    pub total: i64,
}

// ==================== 请求 ====================

/// 成果列表查询。
#[derive(Debug, Clone, Deserialize)]
pub struct ArtifactQuery {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub project_id: Option<Uuid>,
    pub content_id: Option<Uuid>,
    pub artifact_type: Option<String>,
    pub keyword: Option<String>,
}

/// 链接输入。
#[derive(Debug, Clone, Deserialize)]
pub struct ArtifactLinkInput {
    pub link_type: String,
    pub url: String,
    pub title: Option<String>,
}

/// 创建成果请求。
#[derive(Debug, Clone, Deserialize)]
pub struct CreateArtifactRequest {
    pub project_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub artifact_type: String,
    pub links: Vec<ArtifactLinkInput>,
}

/// 更新成果请求。
///
/// `description` 三态（缺失不变 / null 清空 / 值更新）；`project_id` / `owner_id` /
/// `created_at` 为只读字段，出现即 422。
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateArtifactRequest {
    pub title: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    pub description: Option<Option<String>>,
    pub artifact_type: Option<String>,
    pub links: Option<Vec<ArtifactLinkInput>>,
    pub project_id: Option<Uuid>,
    pub owner_id: Option<Uuid>,
    pub created_at: Option<String>,
}

/// 技能点关联输入。
#[derive(Debug, Clone, Deserialize)]
pub struct ArtifactContentInput {
    pub content_id: Uuid,
    pub contribution: String,
}

/// 整体替换技能点关联请求。
#[derive(Debug, Clone, Deserialize)]
pub struct ReplaceArtifactContentsRequest {
    pub items: Vec<ArtifactContentInput>,
}
