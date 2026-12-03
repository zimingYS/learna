//! M12 AI 分析的对外契约与对内（Python）报文。
//!
//! 三组结构刻意分开，不共用一个「万能 DTO」：
//! - 对外请求/响应：面向前端，字段随产品演进；
//! - 对内请求：喂给 Python 的数据快照，字段名与 Python 侧 `extra="forbid"` 严格对齐；
//! - 对内响应：只取 `data`，刻意不解析 Python 的 `code`（M12 §3）。

use serde::{Deserialize, Serialize};
use sqlx::types::chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::shared::{AiAnalysisType, AiLevel};

// ==================== 对外：浏览器 → Rust ====================

/// 发起一次学习分析
#[derive(Debug, Deserialize)]
pub struct AnalyzeRequest {
    /// 由 `rules::parse_analysis_type` 转 422；不用枚举直接反序列化是因为
    /// axum 的 `JsonRejection` 会返回纯文本，破坏统一信封
    pub analysis_type: String,
    /// 缺省 30 天，上限 365（越界 422）
    #[serde(default)]
    pub period_days: Option<i32>,
    /// 限定到某个项目；不给则覆盖该用户全部项目
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// 用户额外关注点，原样进提示词（已截断）
    #[serde(default)]
    pub focus: Option<String>,
}

/// 一条观察
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub title: String,
    pub detail: String,
    #[serde(default)]
    pub evidence: Vec<String>,
}

/// 一个问题 / 困难
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Problem {
    pub title: String,
    pub detail: String,
    pub severity: AiLevel,
    #[serde(default)]
    pub evidence: Vec<String>,
}

/// 一条建议
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Suggestion {
    pub action: String,
    pub rationale: String,
    pub priority: AiLevel,
    #[serde(default)]
    pub related: Option<String>,
}

/// 分析结果（对外）
#[derive(Debug, Serialize)]
pub struct AnalysisData {
    pub analysis_type: AiAnalysisType,
    pub headline: String,
    pub findings: Vec<Finding>,
    pub problems: Vec<Problem>,
    pub suggestions: Vec<Suggestion>,
    /// 数据局限说明；非空时前端必须显式展示，不能让用户误以为是完整结论
    pub data_note: Option<String>,
    pub model: String,
    pub generated_at: DateTime<Utc>,
    /// 本次实际读取的数据范围（PRD §16.4：用户要能判断依据是什么）
    pub context: ContextSummary,
}

/// 取数范围回执；与 `LearningContext` 的计数同源，避免两处口径打架
#[derive(Debug, Serialize)]
pub struct ContextSummary {
    pub period_days: i32,
    pub project_id: Option<Uuid>,
    pub session_count: i64,
    pub total_minutes: i64,
    pub content_count: i64,
    pub evidence_count: i64,
    pub task_count: i64,
    /// 数据超过单次上限时为 true：只分析了最近的一部分
    pub truncated: bool,
}

/// AI 能力状态（对外）
#[derive(Debug, Serialize)]
pub struct AiStatusData {
    pub available: bool,
    pub model: Option<String>,
    /// 不可用时的具体原因，用于前端提示；可用时为 None
    pub reason: Option<String>,
}

// ==================== 对内：Rust → Python ====================

#[derive(Debug, Serialize)]
pub struct PythonAnalyzeRequest {
    pub analysis_type: &'static str,
    pub period_days: i32,
    pub focus: Option<String>,
    pub context: LearningContext,
}

/// 学习数据快照；字段与 Python `LearningContext` 严格同名
#[derive(Debug, Serialize)]
pub struct LearningContext {
    pub period_days: i32,
    pub total_minutes: i64,
    pub session_count: i64,
    pub sessions: Vec<SessionDigest>,
    pub contents: Vec<ContentDigest>,
    pub evidence: Vec<EvidenceDigest>,
    pub tasks: Vec<TaskDigest>,
    /// 项目级结构上下文；全局分析时为 `None`
    pub project: Option<ProjectDigest>,
}

/// 项目级结构上下文：目标 / 路线 / 阶段 / 掌握 / 复习 / 成果。
///
/// 活动、内容、任务已在 `LearningContext` 顶层按同一 `project_id` 过滤，
/// 此处不重复，避免同一份数据在提示词里出现两次。
#[derive(Debug, Clone, Serialize)]
pub struct ProjectDigest {
    pub name: String,
    pub description: Option<String>,
    pub project_type: String,
    pub status: String,
    pub deadline_type: String,
    pub deadline_at: Option<String>,
    pub goals: Vec<GoalDigest>,
    pub roadmap: Option<RoadmapDigest>,
    pub stages: Vec<StageDigest>,
    pub mastery: Vec<MasteryDigest>,
    pub reviews: Vec<ReviewDigest>,
    pub artifacts: Vec<ArtifactDigest>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GoalDigest {
    pub title: String,
    pub description: Option<String>,
    pub goal_type: String,
    pub status: String,
    pub target_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RoadmapDigest {
    pub version: i32,
    pub status: String,
    pub source: String,
    pub change_summary: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StageDigest {
    pub name: String,
    pub description: Option<String>,
    pub sequence_no: i32,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MasteryDigest {
    pub content_title: String,
    pub current_status: String,
    pub target_mastery_level: Option<i16>,
    pub recognized_level: Option<i16>,
    pub self_level: Option<i16>,
    pub system_level: Option<i16>,
    pub assessed_at: Option<String>,
    pub assessment_method: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReviewDigest {
    pub content_title: String,
    pub review_type: String,
    pub status: String,
    pub next_review_at: Option<String>,
    pub interval_seconds: i64,
    pub repetition_count: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct ArtifactDigest {
    pub title: String,
    pub artifact_type: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SessionDigest {
    pub title: Option<String>,
    pub activity_type: String,
    pub started_at: String,
    pub duration_minutes: i32,
    pub project_name: Option<String>,
    pub summary: Option<String>,
    pub what_done: Option<String>,
    pub problems: Option<String>,
    pub next_steps: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ContentDigest {
    pub title: String,
    pub content_type: String,
    pub status: Option<String>,
    pub project_name: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct EvidenceDigest {
    pub evidence_type: String,
    pub title: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TaskDigest {
    pub title: String,
    pub status: String,
    pub project_name: Option<String>,
}

// ==================== 对内：Python → Rust ====================

/// 只声明 `data`：Python 的信封里还有 code / message / request_id / schema_version，
/// serde 默认忽略未知字段，因此 Python 侧改语义码不会波及 Rust（M12 §3）
#[derive(Debug, Deserialize)]
pub struct PythonEnvelope<T> {
    pub data: Option<T>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PythonAnalysisData {
    pub analysis_type: String,
    pub headline: String,
    #[serde(default)]
    pub findings: Vec<Finding>,
    #[serde(default)]
    pub problems: Vec<Problem>,
    #[serde(default)]
    pub suggestions: Vec<Suggestion>,
    #[serde(default)]
    pub data_note: Option<String>,
    pub model: String,
    #[serde(default)]
    pub prompt_tokens: Option<i64>,
    #[serde(default)]
    pub completion_tokens: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct PythonStatusData {
    pub llm_configured: bool,
    pub model: Option<String>,
}

// ==================== 取数用的行结构 ====================

#[derive(Debug, sqlx::FromRow)]
pub struct SessionRow {
    pub title: Option<String>,
    pub activity_type: String,
    pub started_at: DateTime<Utc>,
    pub duration_minutes: i32,
    pub project_name: Option<String>,
    pub summary: Option<String>,
    pub what_done: Option<String>,
    pub problems: Option<String>,
    pub next_steps: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct ContentRow {
    pub title: String,
    pub content_type: String,
    pub status: Option<String>,
    pub project_name: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct EvidenceRow {
    pub evidence_type: String,
    pub title: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct TaskRow {
    pub title: String,
    pub status: String,
    pub project_name: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct TotalsRow {
    pub total_minutes: i64,
    pub session_count: i64,
}

#[derive(Debug, sqlx::FromRow)]
pub struct ProjectRow {
    pub name: String,
    pub description: Option<String>,
    pub project_type: String,
    pub status: String,
    pub deadline_type: String,
    pub deadline_at: Option<DateTime<Utc>>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct GoalRow {
    pub title: String,
    pub description: Option<String>,
    pub goal_type: String,
    pub status: String,
    pub target_at: Option<DateTime<Utc>>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct RoadmapRow {
    pub version: i32,
    pub status: String,
    pub source: String,
    pub change_summary: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct ProjectStageRow {
    pub name: String,
    pub description: Option<String>,
    pub sequence_no: i32,
    pub status: String,
}

#[derive(Debug, sqlx::FromRow)]
pub struct MasteryRow {
    pub content_title: String,
    pub current_status: String,
    pub target_mastery_level: Option<i16>,
    pub recognized_level: Option<i16>,
    pub self_level: Option<i16>,
    pub system_level: Option<i16>,
    pub assessed_at: Option<DateTime<Utc>>,
    pub assessment_method: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct ReviewRow {
    pub content_title: String,
    pub review_type: String,
    pub status: String,
    pub next_review_at: Option<DateTime<Utc>>,
    pub interval_seconds: i64,
    pub repetition_count: i32,
}

#[derive(Debug, sqlx::FromRow)]
pub struct ArtifactRow {
    pub title: String,
    pub artifact_type: String,
    pub description: Option<String>,
}
