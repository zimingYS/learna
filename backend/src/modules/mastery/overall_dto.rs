//! M06 Phase 3：个人总体掌握 DTO。

use serde::{Deserialize, Serialize};
use sqlx::types::chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::shared::{AppError, AppResult, ContentType};

/// 总体掌握快照行（`overall_mastery` + 最近评估 + 内容元信息）
#[derive(Debug, sqlx::FromRow)]
pub struct OverallMasteryRow {
    pub content_id: Uuid,
    pub content_title: String,
    pub content_type: String,
    pub latest_assessment_id: Uuid,
    pub current_level: i16,
    pub confidence: f64,
    pub evaluated_at: DateTime<Utc>,
    pub assessment_method: String,
    pub explanation: Option<String>,
}

/// 总体掌握响应
#[derive(Debug, Serialize)]
pub struct OverallMasteryItem {
    pub content_id: Uuid,
    pub content_title: String,
    pub content_type: ContentType,
    pub latest_assessment_id: Uuid,
    pub current_level: i16,
    pub confidence: f64,
    pub evaluated_at: DateTime<Utc>,
    pub assessment_method: String,
    pub explanation: Option<String>,
}

impl TryFrom<OverallMasteryRow> for OverallMasteryItem {
    type Error = AppError;

    fn try_from(row: OverallMasteryRow) -> AppResult<Self> {
        Ok(Self {
            content_id: row.content_id,
            content_title: row.content_title,
            content_type: ContentType::parse(&row.content_type)?,
            latest_assessment_id: row.latest_assessment_id,
            current_level: row.current_level,
            confidence: row.confidence,
            evaluated_at: row.evaluated_at,
            assessment_method: row.assessment_method,
            explanation: row.explanation,
        })
    }
}

/// 总体掌握列表查询
#[derive(Debug, Deserialize)]
pub struct OverallMasteryQuery {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

/// 总体掌握列表响应
#[derive(Debug, Serialize)]
pub struct OverallMasteryListData {
    pub items: Vec<OverallMasteryItem>,
    pub total: i64,
}

/// 总体掌握历史行
#[derive(Debug, sqlx::FromRow)]
pub struct OverallMasteryHistoryRow {
    pub id: Uuid,
    pub system_level: i16,
    pub confidence: f64,
    pub assessment_method: String,
    pub evidence_cutoff_at: DateTime<Utc>,
    pub explanation: Option<String>,
    pub evaluated_at: DateTime<Utc>,
}

/// 总体掌握历史响应
#[derive(Debug, Serialize)]
pub struct OverallMasteryHistoryItem {
    pub id: Uuid,
    pub system_level: i16,
    pub confidence: f64,
    pub assessment_method: String,
    pub evidence_cutoff_at: DateTime<Utc>,
    pub explanation: Option<String>,
    pub evaluated_at: DateTime<Utc>,
}

impl From<OverallMasteryHistoryRow> for OverallMasteryHistoryItem {
    fn from(row: OverallMasteryHistoryRow) -> Self {
        Self {
            id: row.id,
            system_level: row.system_level,
            confidence: row.confidence,
            assessment_method: row.assessment_method,
            evidence_cutoff_at: row.evidence_cutoff_at,
            explanation: row.explanation,
            evaluated_at: row.evaluated_at,
        }
    }
}

/// 单内容总体掌握详情：当前快照 + 最近 50 次历史
#[derive(Debug, Serialize)]
pub struct OverallMasteryDetailData {
    pub current: Option<OverallMasteryItem>,
    pub history: Vec<OverallMasteryHistoryItem>,
}

/// 聚合输入：每个项目上下文的最新认定
#[derive(Debug, sqlx::FromRow)]
pub struct OverallContextRow {
    pub recognized_level: i16,
    pub assessed_at: DateTime<Utc>,
    pub confidence: Option<f64>,
    pub evidence_adequacy: Option<String>,
}

/// 内容元信息（归属校验 + 标题/类型）
#[derive(Debug, sqlx::FromRow)]
pub struct ContentMetaRow {
    pub title: String,
    pub content_type: String,
}
