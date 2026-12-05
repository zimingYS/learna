//! M06 掌握度评价 DTO（自评、系统评价建议、确认/拒绝）。
//!
//! 三个等级字段刻意并列而不是合成一个：`self_level` / `system_level` /
//! `recognized_level` 是三条独立的事实线，合起来就无法回答「这个等级是谁给的、
//! 用户是否认同」（PRD §7.2）。
//!
//! `confidence` 自第二阶段起有了生产者（AI 自评可信度，ADR-011 D8），进 v1 契约；
//! `disagreement_status` 的 `null` 本身有含义：未比较（≠ none）。
//!
//! **契约变更（ADR-011 D5）**：`recognized_level` 由必填改**可空**——建议行可能
//! 产生于「尚无任何认定」时，此时认定快照为 NULL，写假值就是伪造。

use serde::{Deserialize, Serialize};
use sqlx::types::chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::evidence::dto::EvidenceItem;
use crate::shared::{AppResult, DisagreementStatus, EvidenceAdequacy, EvidenceType};

/// 评价行（`mastery_assessments` 的物理形状）
#[derive(Debug, sqlx::FromRow)]
pub struct AssessmentRow {
    pub id: Uuid,
    pub project_content_id: Uuid,
    pub self_level: Option<i16>,
    pub system_level: Option<i16>,
    pub recognized_level: Option<i16>,
    pub confidence: Option<f64>,
    pub disagreement_status: Option<String>,
    pub assessment_reason: Option<String>,
    pub assessment_method: String,
    pub evidence_adequacy: Option<String>,
    pub evidence_summary: Option<String>,
    pub assessed_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub rejected_at: Option<DateTime<Utc>>,
    pub reject_reason: Option<String>,
}

/// 评价响应（`MasteryAssessmentItem`）
#[derive(Debug, Serialize)]
pub struct AssessmentItem {
    pub id: Uuid,
    pub project_content_id: Uuid,
    pub self_level: Option<i16>,
    pub system_level: Option<i16>,
    pub recognized_level: Option<i16>,
    pub confidence: Option<f64>,
    pub disagreement_status: Option<DisagreementStatus>,
    pub assessment_reason: Option<String>,
    pub assessment_method: String,
    pub evidence_adequacy: Option<EvidenceAdequacy>,
    pub evidence_summary: Option<String>,
    pub assessed_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub rejected_at: Option<DateTime<Utc>>,
    pub reject_reason: Option<String>,
    /// 本次评价引用的证据（M05 `learning_evidence`）；一并返回，避免前端按条再查一轮
    pub evidence: Vec<EvidenceItem>,
}

impl AssessmentItem {
    /// 把行与已加载的证据拼成响应
    pub fn assemble(row: AssessmentRow, evidence: Vec<EvidenceItem>) -> AppResult<Self> {
        Ok(Self {
            id: row.id,
            project_content_id: row.project_content_id,
            self_level: row.self_level,
            system_level: row.system_level,
            recognized_level: row.recognized_level,
            confidence: row.confidence,
            disagreement_status: match row.disagreement_status.as_deref() {
                Some(value) => Some(DisagreementStatus::parse(value)?),
                None => None,
            },
            assessment_reason: row.assessment_reason,
            assessment_method: row.assessment_method,
            evidence_adequacy: match row.evidence_adequacy.as_deref() {
                Some(value) => Some(EvidenceAdequacy::parse(value)?),
                None => None,
            },
            evidence_summary: row.evidence_summary,
            assessed_at: row.assessed_at,
            confirmed_at: row.confirmed_at,
            rejected_at: row.rejected_at,
            reject_reason: row.reject_reason,
            evidence,
        })
    }
}

/// 评价列表数据（`MasteryAssessmentListData`）
#[derive(Debug, Serialize)]
pub struct AssessmentListData {
    pub items: Vec<AssessmentItem>,
    pub total: i64,
}

/// 记录一次自评（`CreateMasteryAssessmentRequest`）。
///
/// 请求里没有 `system_level` / `recognized_level` 的**写入通道**：系统评价是服务端结论，
/// 认定等级是它的投影，可写就等于允许用户伪造「系统说我 L4」。两个字段用
/// `Option<Value>` 接住，是为了让「偷偷传了」得到统一信封的 422，而不是被 `serde`
/// 静默忽略（M03 那条 `JsonRejection` 返回纯文本的坑）。
#[derive(Debug, Deserialize)]
pub struct CreateAssessmentRequest {
    pub project_content_id: Uuid,
    pub self_level: i16,
    pub assessment_reason: Option<String>,
    #[serde(default)]
    pub evidence_ids: Vec<Uuid>,
    /// 未设目标掌握等级时，用户显式宣告达标（M06 §6）；已设目标时提交即 422
    #[serde(default)]
    pub declare_achieved: bool,
    #[serde(default)]
    pub system_level: Option<serde_json::Value>,
    #[serde(default)]
    pub recognized_level: Option<serde_json::Value>,
}

/// 发起系统评价 / AI 建议（`POST .../system-evaluations`、`POST .../ai-suggestions`）。
///
/// 请求体只有目标——等级由服务端产出（规则引擎或 AI），客户端提交等级一律 422。
/// 同理不接受 `assessment_reason`：理由是产出的一部分，不是输入。
#[derive(Debug, Deserialize)]
pub struct SuggestRequest {
    pub project_content_id: Uuid,
    #[serde(default)]
    pub system_level: Option<serde_json::Value>,
    #[serde(default)]
    pub recognized_level: Option<serde_json::Value>,
    #[serde(default)]
    pub self_level: Option<serde_json::Value>,
    #[serde(default)]
    pub confidence: Option<serde_json::Value>,
}

/// 系统评价响应：建议行 + 判定依据（证据信号与充分程度）。
///
/// 证据不足时 `assessment` 为 `None` 且带 `message`——明确返回「证据不足」，
/// 不产出等级、不落行（任务书约束 9）。
#[derive(Debug, Serialize)]
pub struct SuggestionData {
    /// 建议行；`None` = 证据不足，未产出
    pub assessment: Option<AssessmentItem>,
    /// 证据充分程度四级（PRD §7.3）；不足时为 `insufficient`
    pub evidence_adequacy: EvidenceAdequacy,
    /// 五路判定信号（ADR-011 D2），供前端展示判定依据
    pub signals: EvidenceSignalsView,
    /// 证据不足或有其他说明时的人类可读信息
    pub message: Option<String>,
}

/// 判定信号的响应形状（字段语义同 `rules::EvidenceSignals`）
#[derive(Debug, Serialize)]
pub struct EvidenceSignalsView {
    pub objective_count: i64,
    pub practice_sessions: i64,
    pub session_count: i64,
    pub active_days: i64,
    pub evidence_count: i64,
}

/// 拒绝系统评价建议（`POST .../{id}/reject`）；理由可选、≤2000 字
#[derive(Debug, Deserialize)]
pub struct RejectRequest {
    pub reason: Option<String>,
}

// ==================== 对内：Rust → Python（ADR-011 D8）====================

/// 送给 `/internal/mastery/suggest` 的判定快照；字段与 Python `MasterySuggestRequest` 同名。
///
/// 只送摘要不送原文证据 id：防虚构是结构性的——AI 只产文本，建议行挂载的证据 id
/// 一律由 Rust 从 `evidence_scan` 的真实 DB 行取（任务书约束 8）。
#[derive(Debug, Serialize)]
pub struct PythonMasteryRequest {
    pub content_title: String,
    pub content_type: String,
    pub self_level: Option<i16>,
    pub recognized_level: Option<i16>,
    pub evidence_adequacy: String,
    pub objective_count: i64,
    pub practice_sessions: i64,
    pub session_count: i64,
    pub active_days: i64,
    pub evidence_count: i64,
    pub evidence: Vec<PythonEvidenceDigest>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PythonEvidenceDigest {
    pub evidence_type: String,
    pub title: Option<String>,
    pub description: Option<String>,
}

/// Python 响应的 `data`；`deny_unknown_fields` 与 Python `extra="forbid"` 同构
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PythonMasteryData {
    pub suggested_level: Option<i16>,
    pub confidence: Option<f64>,
    pub rationale: String,
    pub evidence_summary: String,
    #[serde(default)]
    pub data_note: Option<String>,
    pub model: String,
}

/// Python 信封只声明 `data`：其余字段（code/message/request_id）改语义不波及 Rust
#[derive(Debug, Deserialize)]
pub struct PythonMasteryEnvelope {
    pub data: Option<PythonMasteryData>,
}

/// 评价列表查询：三个过滤条件可叠加，均为 AND 语义
#[derive(Debug, Deserialize)]
pub struct AssessmentQuery {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    /// 精确到「某项目中的某内容」；前端掌握度面板用这个
    pub project_content_id: Option<Uuid>,
    /// 跨项目看同一份内容被评价过几次
    pub content_id: Option<Uuid>,
    /// 该项目下全部内容的评价
    pub project_id: Option<Uuid>,
}

impl AssessmentQuery {
    /// 返回 (limit, offset)，与全局分页约定一致（1 ≤ page_size ≤ 100）
    pub fn window(&self) -> (i64, i64) {
        let page = self.page.unwrap_or(1).max(1);
        let page_size = self.page_size.unwrap_or(20).clamp(1, 100);
        (page_size, (page - 1) * page_size)
    }
}

/// 项目内容上下文的当前态（写评价前先读并锁住）
#[derive(Debug, sqlx::FromRow)]
pub struct ContextRow {
    pub project_content_id: Uuid,
    pub project_id: Uuid,
    pub content_id: Uuid,
    pub content_type: String,
    pub title: String,
    pub current_status: String,
    pub target_mastery_level: Option<i16>,
    pub achieved_at: Option<DateTime<Utc>>,
}

/// 证据关联行：带出 `assessment_id`，一次查询按评价成组
#[derive(Debug, sqlx::FromRow)]
pub struct AssessmentEvidenceRow {
    pub assessment_id: Uuid,
    pub id: Uuid,
    pub session_id: Option<Uuid>,
    pub evidence_type: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub external_url: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl AssessmentEvidenceRow {
    /// 转成 M05 的证据响应，并保留所属评价 id 供分组
    pub fn into_pair(self) -> AppResult<(Uuid, EvidenceItem)> {
        let assessment_id = self.assessment_id;
        let evidence_type = EvidenceType::parse(&self.evidence_type)?;

        Ok((
            assessment_id,
            EvidenceItem {
                id: self.id,
                session_id: self.session_id,
                evidence_type,
                title: self.title,
                description: self.description,
                external_url: self.external_url,
                file_name: None,
                mime_type: None,
                size_bytes: None,
                created_at: self.created_at,
            },
        ))
    }
}
