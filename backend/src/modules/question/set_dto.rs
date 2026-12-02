//! M08 Phase 2：题组 DTO（有序试卷）。
//!
//! `set_type=manual` 为唯一可创建的题组；`wrong_book` 是错题动态视图，不落成员行（ADR-013 D-54）。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::QuestionType;
use crate::shared::enums::QuestionSetType;

/// `question_sets` 行。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct QuestionSetRow {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub title: String,
    pub description: Option<String>,
    pub set_type: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 题组列表摘要。
#[derive(Debug, Clone, Serialize)]
pub struct QuestionSetSummaryDto {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub title: String,
    pub description: Option<String>,
    pub set_type: QuestionSetType,
    pub item_count: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 列表 SQL 行（含成员计数）。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct QuestionSetSummaryRow {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub title: String,
    pub description: Option<String>,
    pub set_type: String,
    pub item_count: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 题组成员查询行（含当前版本题干）。
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct QuestionSetItemRow {
    pub question_id: Uuid,
    pub question_type: String,
    pub stem: String,
    pub sequence_no: i16,
}

/// 题组成员（按 sequence_no 排序，返回当前版本题干）。
#[derive(Debug, Clone, Serialize)]
pub struct QuestionSetItemDto {
    pub question_id: Uuid,
    pub question_type: QuestionType,
    pub stem: String,
    pub sequence_no: i16,
}

/// 题组详情。
#[derive(Debug, Clone, Serialize)]
pub struct QuestionSetDetailDto {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub title: String,
    pub description: Option<String>,
    pub set_type: QuestionSetType,
    pub items: Vec<QuestionSetItemDto>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 题组列表数据。
#[derive(Debug, Clone, Serialize)]
pub struct QuestionSetListData {
    pub items: Vec<QuestionSetSummaryDto>,
    pub total: i64,
}

/// 题组列表查询。
#[derive(Debug, Clone, Deserialize)]
pub struct QuestionSetQuery {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub project_id: Option<Uuid>,
    pub set_type: Option<String>,
}

/// 创建题组请求。
#[derive(Debug, Clone, Deserialize)]
pub struct CreateQuestionSetRequest {
    pub title: String,
    pub description: Option<String>,
    pub project_id: Option<Uuid>,
    pub question_ids: Option<Vec<Uuid>>,
}

/// 修改题组请求。
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateQuestionSetRequest {
    pub title: Option<String>,
    #[serde(default, deserialize_with = "crate::shared::patch::double_option")]
    pub description: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::shared::patch::double_option")]
    pub project_id: Option<Option<Uuid>>,
}

/// 整体替换题组成员请求（顺序即试卷顺序）。
#[derive(Debug, Clone, Deserialize)]
pub struct ReplaceQuestionSetItemsRequest {
    pub question_ids: Vec<Uuid>,
}
