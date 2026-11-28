//! M06 掌握度评价 DTO（第一阶段：项目级自评与认定）。
//!
//! 三个等级字段刻意并列而不是合成一个：`self_level` / `system_level` /
//! `recognized_level` 是三条独立的事实线，合起来就无法回答「这个等级是谁给的、
//! 用户是否认同」（PRD §7.2）。
//!
//! `confidence` 阶段一恒为 NULL（没有系统评价即无可信度可言），因此**不进 v1 契约**——
//! 没有生产者的字段不对外承诺（ADR-007 契约最小承诺）；`disagreement_status` 保留在外，
//! 因为它的 `null` 本身有含义：未比较。

use serde::{Deserialize, Serialize};
use sqlx::types::chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::evidence::dto::EvidenceItem;
use crate::shared::{AppResult, DisagreementStatus, EvidenceType};

/// 评价行（`mastery_assessments` 的物理形状）
#[derive(Debug, sqlx::FromRow)]
pub struct AssessmentRow {
    pub id: Uuid,
    pub project_content_id: Uuid,
    pub self_level: Option<i16>,
    pub system_level: Option<i16>,
    pub recognized_level: i16,
    pub disagreement_status: Option<String>,
    pub assessment_reason: Option<String>,
    pub assessment_method: String,
    pub assessed_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
}

/// 评价响应（`MasteryAssessmentItem`）
#[derive(Debug, Serialize)]
pub struct AssessmentItem {
    pub id: Uuid,
    pub project_content_id: Uuid,
    pub self_level: Option<i16>,
    pub system_level: Option<i16>,
    pub recognized_level: i16,
    pub disagreement_status: Option<DisagreementStatus>,
    pub assessment_reason: Option<String>,
    pub assessment_method: String,
    pub assessed_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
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
            disagreement_status: match row.disagreement_status.as_deref() {
                Some(value) => Some(DisagreementStatus::parse(value)?),
                None => None,
            },
            assessment_reason: row.assessment_reason,
            assessment_method: row.assessment_method,
            assessed_at: row.assessed_at,
            confirmed_at: row.confirmed_at,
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
                created_at: self.created_at,
            },
        ))
    }
}
