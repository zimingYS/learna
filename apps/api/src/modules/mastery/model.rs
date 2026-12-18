use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgePoint {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub aliases: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgePointList {
    pub items: Vec<KnowledgePoint>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateKnowledgePointRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub aliases: Option<Vec<String>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateKnowledgePointRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub aliases: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelScores {
    pub t: f64,
    pub s: f64,
    pub r: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MasteryView {
    pub knowledge_point_id: Uuid,
    pub name: String,
    pub score: f64,
    pub level: String,
    pub level_rank: i16,
    pub needs_review: bool,
    pub fully_mastered: bool,
    pub pending_retest: bool,
    pub evidence_count: i64,
    pub last_evidence_on: Option<NaiveDate>,
    pub channel_scores: ChannelScores,
    pub algorithm_version: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectMasteryView {
    pub project_id: Uuid,
    pub items: Vec<MasteryView>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddEvidenceRequest {
    pub channel: Option<String>,
    pub score_percent: Option<f64>,
    pub occurred_on: Option<String>,
    pub quality: Option<f64>,
    pub source: Option<String>,
    pub source_label: Option<String>,
    pub objective: Option<bool>,
    /// AI 主观评分的置信度（0–1）。AI 来源且置信度 < 0.70 或缺失时进入 pending_review。
    pub confidence: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MasteryEvidence {
    pub id: Uuid,
    pub knowledge_point_id: Uuid,
    pub channel: String,
    pub score_percent: f64,
    pub quality: f64,
    pub source: String,
    pub source_label: String,
    pub objective: bool,
    pub occurred_on: NaiveDate,
    pub status: String,
    pub invalid_reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceResponse {
    pub evidence: MasteryEvidence,
    pub mastery: MasteryView,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvalidateEvidenceRequest {
    pub reason: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkKnowledgePointRequest {
    pub knowledge_point_id: Option<Uuid>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalKnowledgePointInput {
    pub knowledge_point_id: Uuid,
    pub target_level: Option<i16>,
    pub weight: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetGoalKnowledgePointsRequest {
    pub items: Option<Vec<GoalKnowledgePointInput>>,
}
