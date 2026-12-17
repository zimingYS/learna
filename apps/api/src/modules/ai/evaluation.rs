use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::config::AiProviderConfig;
use crate::modules::{privacy, projects};
use crate::shared::error::ServiceError;

use super::provider::{self, ProviderMessage};

const EVIDENCE_MAX_CHARS: usize = 4000;
const SUMMARY_MAX_CHARS: usize = 500;

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct GoalAiEvaluation {
    pub id: Uuid,
    pub project_id: Uuid,
    pub goal_id: Uuid,
    pub evidence: String,
    pub estimated_percent: i32,
    pub confidence: f64,
    pub summary: String,
    pub status: String,
    pub model: Option<String>,
    pub created_at: DateTime<Utc>,
    pub decided_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalAiEvaluationList {
    pub items: Vec<GoalAiEvaluation>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateGoalEvaluationRequest {
    pub evidence: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecideGoalEvaluationRequest {
    pub accept: Option<bool>,
}

async fn require_goal(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    goal_id: Uuid,
) -> Result<projects::Goal, ServiceError> {
    let detail = projects::get_project_detail(pool, user_id, project_id).await?;
    detail
        .goals
        .into_iter()
        .find(|goal| goal.id == goal_id)
        .ok_or(ServiceError::NotFound)
}

pub async fn list_evaluations(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    goal_id: Uuid,
) -> Result<GoalAiEvaluationList, ServiceError> {
    let goal = require_goal(pool, user_id, project_id, goal_id).await?;
    let items = if goal.criterion_type == "ai_judgment" {
        sqlx::query_as::<_, GoalAiEvaluation>(
            "SELECT id, project_id, goal_id, evidence, estimated_percent, confidence, \
             summary, status, model, created_at, decided_at FROM goal_ai_evaluations \
             WHERE user_id = $1 AND project_id = $2 AND goal_id = $3 \
             ORDER BY created_at DESC, id DESC",
        )
        .bind(user_id)
        .bind(project_id)
        .bind(goal_id)
        .fetch_all(pool)
        .await?
    } else {
        Vec::new()
    };
    Ok(GoalAiEvaluationList { items })
}

pub async fn create_evaluation(
    pool: &PgPool,
    config: &AiProviderConfig,
    user_id: Uuid,
    project_id: Uuid,
    goal_id: Uuid,
    request: CreateGoalEvaluationRequest,
) -> Result<GoalAiEvaluation, ServiceError> {
    let goal = require_goal(pool, user_id, project_id, goal_id).await?;
    if goal.criterion_type != "ai_judgment" {
        return Err(ServiceError::validation(
            "criterionType",
            "AI 评估仅适用于 AI 判定型目标",
        ));
    }
    if goal.completed_at.is_some() {
        return Err(ServiceError::conflict(
            "goal_already_completed",
            "目标已经完成",
        ));
    }
    if !provider::is_configured(config) {
        return Err(ServiceError::AiNotConfigured);
    }
    let external = matches!(config, AiProviderConfig::OpenAi { .. });
    privacy::ensure_ai_allowed(pool, user_id, project_id, external).await?;

    let evidence = request.evidence.unwrap_or_default().trim().to_owned();
    if evidence.is_empty() || evidence.chars().count() > EVIDENCE_MAX_CHARS {
        return Err(ServiceError::validation(
            "evidence",
            format!("evidence 长度需为 1–{EVIDENCE_MAX_CHARS} 个字符"),
        ));
    }

    let (estimated_percent, confidence, summary, model) = match config {
        AiProviderConfig::Mock => (
            50,
            0.5,
            "（模拟评估）已收到证据，请用户结合证据确认 AI 估计进度。".to_owned(),
            "mock/learna-mock".to_owned(),
        ),
        AiProviderConfig::OpenAi { .. } => {
            let prompt = format!(
                "你正在评估一个学习目标的 AI 判定标准。只输出 JSON：\
                 {{\"estimatedPercent\":0-100,\"confidence\":0-1,\"summary\":\"不超过200字的中文评估说明\"}}。\
                 如果证据不足，请降低 confidence，不要编造未提供的事实。\n\
                 目标标题：{}\n目标描述：{}\n证据：\n{}",
                goal.title, goal.description, evidence
            );
            let reply = provider::complete_json(
                config,
                &[ProviderMessage {
                    role: "user".to_owned(),
                    content: prompt,
                }],
            )
            .await?;
            parse_evaluation(&reply.content, &reply.model)?
        }
        AiProviderConfig::Unconfigured => return Err(ServiceError::AiNotConfigured),
    };

    let id = Uuid::now_v7();
    let now = Utc::now();
    let row = sqlx::query_as::<_, GoalAiEvaluation>(
        "INSERT INTO goal_ai_evaluations \
            (id, user_id, project_id, goal_id, evidence, estimated_percent, confidence, summary, \
             status, model, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'pending', $9, $10) \
         RETURNING id, project_id, goal_id, evidence, estimated_percent, confidence, \
             summary, status, model, created_at, decided_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(goal_id)
    .bind(&evidence)
    .bind(estimated_percent)
    .bind(confidence)
    .bind(&summary)
    .bind(&model)
    .bind(now)
    .fetch_one(pool)
    .await?;

    let _ = privacy::log_audit(
        pool,
        user_id,
        Some(project_id),
        "ai_goal_evaluated",
        Some("goal"),
        Some(goal_id),
        "ai",
        json!({
            "evaluationId": row.id,
            "estimatedPercent": row.estimated_percent,
            "confidence": row.confidence,
            "status": "pending",
        }),
    )
    .await;
    Ok(row)
}

pub async fn decide_evaluation(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    evaluation_id: Uuid,
    request: DecideGoalEvaluationRequest,
) -> Result<GoalAiEvaluation, ServiceError> {
    let accept = request.accept.unwrap_or(false);
    let now = Utc::now();
    let row = sqlx::query_as::<_, GoalAiEvaluation>(
        "UPDATE goal_ai_evaluations \
         SET status = $2, decided_at = $3 \
         WHERE id = $1 AND user_id = $4 AND project_id = $5 AND status = 'pending' \
         RETURNING id, project_id, goal_id, evidence, estimated_percent, confidence, \
             summary, status, model, created_at, decided_at",
    )
    .bind(evaluation_id)
    .bind(if accept { "accepted" } else { "rejected" })
    .bind(now)
    .bind(user_id)
    .bind(project_id)
    .fetch_optional(pool)
    .await?;
    let row = match row {
        Some(row) => row,
        None => {
            let exists: Option<String> = sqlx::query_scalar(
                "SELECT status FROM goal_ai_evaluations \
                 WHERE id = $1 AND user_id = $2 AND project_id = $3",
            )
            .bind(evaluation_id)
            .bind(user_id)
            .bind(project_id)
            .fetch_optional(pool)
            .await?;
            return match exists {
                Some(status) => Err(ServiceError::conflict(
                    "goal_evaluation_not_pending",
                    format!("评估当前状态为 {status}，无法再次确认"),
                )),
                None => Err(ServiceError::NotFound),
            };
        }
    };
    let _ = privacy::log_audit(
        pool,
        user_id,
        Some(project_id),
        if accept {
            "ai_goal_evaluation_accepted"
        } else {
            "ai_goal_evaluation_rejected"
        },
        Some("goal"),
        Some(row.goal_id),
        "user",
        json!({ "evaluationId": row.id, "estimatedPercent": row.estimated_percent }),
    )
    .await;
    Ok(row)
}

fn parse_evaluation(
    content: &str,
    model: &str,
) -> Result<(i32, f64, String, String), ServiceError> {
    let start = content.find('{');
    let end = content.rfind('}');
    let json_text = match (start, end) {
        (Some(start), Some(end)) if start <= end => &content[start..=end],
        _ => content,
    };
    let parsed: serde_json::Value = serde_json::from_str(json_text)
        .map_err(|_| ServiceError::AiProviderError("无法解析 AI 评估结果".to_owned()))?;
    let percent = parsed
        .get("estimatedPercent")
        .and_then(serde_json::Value::as_f64)
        .ok_or_else(|| ServiceError::AiProviderError("AI 评估缺少 estimatedPercent".to_owned()))?
        .round()
        .clamp(0.0, 100.0) as i32;
    let confidence = parsed
        .get("confidence")
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(0.5)
        .clamp(0.0, 1.0);
    let summary: String = parsed
        .get("summary")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("")
        .chars()
        .take(SUMMARY_MAX_CHARS)
        .collect();
    Ok((percent, confidence, summary, model.to_owned()))
}
