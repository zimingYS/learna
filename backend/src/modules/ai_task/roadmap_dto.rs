//! M12 Phase 2：AI 路线生成 DTO。

use serde::{Deserialize, Serialize};
use sqlx::types::chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::ai_task::dto::ProjectDigest;
use crate::modules::roadmap::dto::{RoadmapItem, StageItem};

/// 浏览器请求：生成某个项目的路线草案。
#[derive(Debug, Deserialize)]
pub struct GenerateRoadmapRequest {
    pub project_id: Uuid,
    pub goal_description: String,
}

/// Rust → Python 请求。
#[derive(Debug, Serialize)]
pub struct PythonRoadmapRequest {
    pub project_name: String,
    pub goal_description: String,
    pub existing_stage_count: i64,
    /// 该项目按 owner/project 过滤后的结构上下文；不含其他项目数据
    pub project_context: ProjectDigest,
}

/// Python → Rust 响应（`data` 部分）。
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PythonRoadmapResponse {
    pub summary: String,
    pub stages: Vec<PythonRoadmapStage>,
    pub model: String,
    #[serde(default)]
    pub prompt_tokens: Option<i64>,
    #[serde(default)]
    pub completion_tokens: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PythonRoadmapStage {
    pub name: String,
    pub description: Option<String>,
}

/// 路线草案响应：路线 + 阶段列表 + 模型来源。
#[derive(Debug, Serialize)]
pub struct RoadmapDraftData {
    pub roadmap: RoadmapItem,
    pub stages: Vec<StageItem>,
    pub model: String,
    pub generated_at: DateTime<Utc>,
}
