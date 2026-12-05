//! 知识库域 DTO：知识库 / 多级目录节点 / 学习资料 / 项目关联。
//!
//! 四层对象刻意分开：知识库是容器，目录节点负责组织，学习内容负责承载学习，
//! 资料负责提供文件或链接。关联不复制内容，项目级设置仍落在 `project_contents`。

use serde::{Deserialize, Serialize};
use sqlx::types::chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::content::dto::ContentCreateData;
use crate::shared::{AppError, AppResult, BodyFormat, ContentStatus, ContentType, double_option};

// ---------------------------------------------------------------------------
// 枚举
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CollectionSource {
    Manual,
    Import,
    AiConfirmed,
}

impl CollectionSource {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Import => "import",
            Self::AiConfirmed => "ai_confirmed",
        }
    }

    pub fn parse(value: &str) -> AppResult<Self> {
        match value {
            "manual" => Ok(Self::Manual),
            "import" => Ok(Self::Import),
            "ai_confirmed" => Ok(Self::AiConfirmed),
            other => Err(AppError::Internal(format!(
                "unknown collection source in database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Folder,
    Section,
}

impl NodeKind {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Folder => "folder",
            Self::Section => "section",
        }
    }

    pub fn parse(value: &str) -> AppResult<Self> {
        match value {
            "folder" => Ok(Self::Folder),
            "section" => Ok(Self::Section),
            other => Err(AppError::Internal(format!(
                "unknown node kind in database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceType {
    Link,
    Video,
    Note,
    File,
}

impl ResourceType {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Link => "link",
            Self::Video => "video",
            Self::Note => "note",
            Self::File => "file",
        }
    }

    pub fn parse(value: &str) -> AppResult<Self> {
        match value {
            "link" => Ok(Self::Link),
            "video" => Ok(Self::Video),
            "note" => Ok(Self::Note),
            "file" => Ok(Self::File),
            other => Err(AppError::Internal(format!(
                "unknown resource type in database: {other}"
            ))),
        }
    }
}

/// 知识库列表状态过滤：比 DB 枚举多一个 `all`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CollectionStatusFilter {
    Active,
    Archived,
    All,
}

// ---------------------------------------------------------------------------
// 知识库
// ---------------------------------------------------------------------------

#[derive(Debug, sqlx::FromRow)]
pub struct CollectionRow {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub cover_color: Option<String>,
    pub source: String,
    pub status: String,
    pub node_count: i64,
    pub content_count: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CollectionItem {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub cover_color: Option<String>,
    pub source: CollectionSource,
    pub status: ContentStatus,
    pub node_count: i64,
    /// 已挂载学习内容的节点数（不是目录节点总数）
    pub content_count: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl TryFrom<CollectionRow> for CollectionItem {
    type Error = AppError;

    fn try_from(row: CollectionRow) -> AppResult<Self> {
        Ok(Self {
            id: row.id,
            name: row.name,
            description: row.description,
            cover_color: row.cover_color,
            source: CollectionSource::parse(&row.source)?,
            status: ContentStatus::parse(&row.status)?,
            node_count: row.node_count,
            content_count: row.content_count,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

#[derive(Debug, Serialize)]
pub struct CollectionListData {
    pub items: Vec<CollectionItem>,
    pub total: i64,
}

#[derive(Debug, Deserialize)]
pub struct CollectionQuery {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub status: Option<CollectionStatusFilter>,
    pub q: Option<String>,
}

impl CollectionQuery {
    pub fn window(&self) -> (i64, i64) {
        let page = self.page.unwrap_or(1).max(1);
        let page_size = self.page_size.unwrap_or(20).clamp(1, 100);
        (page_size, (page - 1) * page_size)
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateCollectionRequest {
    pub name: String,
    pub description: Option<String>,
    pub cover_color: Option<String>,
}

/// 更新知识库；`description` / `cover_color` 为三态，`status` 用于归档与恢复。
#[derive(Debug, Deserialize)]
pub struct UpdateCollectionRequest {
    pub name: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    pub description: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    pub cover_color: Option<Option<String>>,
    pub status: Option<ContentStatus>,
}

#[derive(Debug, Deserialize)]
pub struct PurgeQuery {
    #[serde(default)]
    pub purge: bool,
}

// ---------------------------------------------------------------------------
// 目录节点
// ---------------------------------------------------------------------------

#[derive(Debug, sqlx::FromRow)]
pub struct NodeRow {
    pub id: Uuid,
    pub collection_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub node_kind: String,
    pub title: String,
    pub content_id: Option<Uuid>,
    pub content_title: Option<String>,
    pub content_type: Option<String>,
    pub content_status: Option<String>,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NodeContentRef {
    pub id: Uuid,
    pub title: String,
    pub content_type: ContentType,
    pub status: ContentStatus,
}

#[derive(Debug, Clone, Serialize)]
pub struct NodeItem {
    pub id: Uuid,
    pub collection_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub node_kind: NodeKind,
    pub title: String,
    pub sort_order: i32,
    /// 该节点挂载的学习文档；为 `null` 表示只是目录，不承载正文
    pub content: Option<NodeContentRef>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl TryFrom<NodeRow> for NodeItem {
    type Error = AppError;

    fn try_from(row: NodeRow) -> AppResult<Self> {
        let content = match (row.content_id, row.content_title) {
            (Some(id), Some(title)) => Some(NodeContentRef {
                id,
                title,
                content_type: ContentType::parse(row.content_type.as_deref().unwrap_or_default())?,
                status: ContentStatus::parse(row.content_status.as_deref().unwrap_or_default())?,
            }),
            _ => None,
        };
        Ok(Self {
            id: row.id,
            collection_id: row.collection_id,
            parent_id: row.parent_id,
            node_kind: NodeKind::parse(&row.node_kind)?,
            title: row.title,
            sort_order: row.sort_order,
            content,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct TreeNode {
    #[serde(flatten)]
    pub item: NodeItem,
    pub children: Vec<TreeNode>,
}

#[derive(Debug, Serialize)]
pub struct NodeTreeData {
    pub items: Vec<TreeNode>,
    pub total: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateNodeRequest {
    pub title: String,
    pub node_kind: NodeKind,
    pub parent_id: Option<Uuid>,
    pub sort_order: Option<i32>,
}

/// 更新节点；`parent_id` 三态：缺失＝不变、显式 `null`＝提升为根、值＝移动。
#[derive(Debug, Deserialize)]
pub struct UpdateNodeRequest {
    pub title: Option<String>,
    pub node_kind: Option<NodeKind>,
    #[serde(default, deserialize_with = "double_option")]
    pub parent_id: Option<Option<Uuid>>,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct AttachContentRequest {
    pub content_id: Uuid,
}

/// 在节点下新建学习文档并挂载；节点本身仍是目录位置。
#[derive(Debug, Deserialize)]
pub struct CreateNodeContentRequest {
    pub title: String,
    pub content_type: ContentType,
    pub description: Option<String>,
    pub body: Option<String>,
    pub body_format: Option<BodyFormat>,
    pub source_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct NodeContentCreateData {
    pub node: NodeItem,
    pub content: ContentCreateData,
}

// ---------------------------------------------------------------------------
// 学习资料
// ---------------------------------------------------------------------------

#[derive(Debug, sqlx::FromRow)]
pub struct ResourceRow {
    pub id: Uuid,
    pub collection_id: Uuid,
    pub node_id: Option<Uuid>,
    pub title: String,
    pub resource_type: String,
    pub url: Option<String>,
    pub description: Option<String>,
    pub file_name: Option<String>,
    pub mime_type: Option<String>,
    pub size_bytes: Option<i64>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct ResourceItem {
    pub id: Uuid,
    pub collection_id: Uuid,
    pub node_id: Option<Uuid>,
    pub title: String,
    pub resource_type: ResourceType,
    pub url: Option<String>,
    pub description: Option<String>,
    pub file_name: Option<String>,
    pub mime_type: Option<String>,
    pub size_bytes: Option<i64>,
    pub created_at: DateTime<Utc>,
}

impl TryFrom<ResourceRow> for ResourceItem {
    type Error = AppError;

    fn try_from(row: ResourceRow) -> AppResult<Self> {
        Ok(Self {
            id: row.id,
            collection_id: row.collection_id,
            node_id: row.node_id,
            title: row.title,
            resource_type: ResourceType::parse(&row.resource_type)?,
            url: row.url,
            description: row.description,
            file_name: row.file_name,
            mime_type: row.mime_type,
            size_bytes: row.size_bytes,
            created_at: row.created_at,
        })
    }
}

#[derive(Debug, Serialize)]
pub struct ResourceListData {
    pub items: Vec<ResourceItem>,
    pub total: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateResourceRequest {
    pub title: String,
    pub resource_type: ResourceType,
    pub url: Option<String>,
    pub description: Option<String>,
}

/// multipart 解析后的文件资料；避免把 8 个参数平铺进 service。
#[derive(Debug)]
pub struct UploadResourceInput {
    pub node_id: Uuid,
    pub title: Option<String>,
    pub file_name: Option<String>,
    pub mime_type: String,
    pub data: Vec<u8>,
}

// ---------------------------------------------------------------------------
// 项目关联
// ---------------------------------------------------------------------------

#[derive(Debug, sqlx::FromRow)]
pub struct ProjectLinkRow {
    pub project_id: Uuid,
    pub project_name: String,
    pub linked_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct ProjectLinkItem {
    pub project_id: Uuid,
    pub project_name: String,
    pub linked_at: DateTime<Utc>,
}

impl From<ProjectLinkRow> for ProjectLinkItem {
    fn from(row: ProjectLinkRow) -> Self {
        Self {
            project_id: row.project_id,
            project_name: row.project_name,
            linked_at: row.linked_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CollectionProjectListData {
    pub items: Vec<ProjectLinkItem>,
    pub total: i64,
}

#[derive(Debug, Deserialize)]
pub struct LinkProjectRequest {
    pub project_id: Uuid,
}
