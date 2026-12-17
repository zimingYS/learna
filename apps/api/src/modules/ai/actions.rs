use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Datelike, Duration, NaiveDate, TimeZone, Timelike, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::{availability, planning, privacy, projects, tags};
use crate::shared::clock::current_learning_date;
use crate::shared::error::ServiceError;
use crate::shared::id::new_id;
use crate::shared::parse::parse_learning_date;

use super::provider::{self, ProviderMessage};
use super::repo;

pub const CHAT_RECENT_MESSAGE_LIMIT: i64 = 30;
const MEMORY_MAX_CHARS: usize = 500;
pub const PREAUTH_TYPES: [&str; 3] = ["b1_planning", "b2_tagging", "b3_goal_progress"];

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct MemoryRow {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub content: String,
    pub source_session_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryList {
    pub items: Vec<MemoryRow>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMemoryRequest {
    pub content: Option<String>,
    pub project_id: Option<Uuid>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMemoryRequest {
    pub content: Option<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ChangeSetRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub session_id: Option<Uuid>,
    pub change_type: String,
    pub risk_level: String,
    pub status: String,
    pub payload: Value,
    pub result: Option<Value>,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub applied_at: Option<DateTime<Utc>>,
    pub rejected_at: Option<DateTime<Utc>>,
    pub undone_at: Option<DateTime<Utc>>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeSetList {
    pub items: Vec<ChangeSetRow>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreauthItem {
    pub action_type: String,
    pub enabled: bool,
    pub config: Value,
    pub last_run_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreauthList {
    pub items: Vec<PreauthItem>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePreauthRequest {
    pub enabled: Option<bool>,
    pub config: Option<Value>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposalRequest {
    pub max_items: Option<i64>,
    pub session_id: Option<Uuid>,
}

fn validate_memory_content(raw: Option<&str>) -> Result<String, ServiceError> {
    let content = raw.unwrap_or_default().trim();
    let length = content.chars().count();
    if length == 0 || length > MEMORY_MAX_CHARS {
        return Err(ServiceError::validation(
            "content",
            format!("content 长度需为 1–{MEMORY_MAX_CHARS} 个字符"),
        ));
    }
    Ok(content.to_owned())
}

pub async fn list_memories(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Option<Uuid>,
) -> Result<MemoryList, ServiceError> {
    let items = sqlx::query_as::<_, MemoryRow>(
        "SELECT id, project_id, content, source_session_id, created_at, updated_at \
         FROM ai_memories WHERE user_id = $1 AND ($2::uuid IS NULL OR project_id = $2) \
         ORDER BY project_id NULLS FIRST, updated_at DESC, id ASC",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    Ok(MemoryList { items })
}

pub async fn create_memory(
    pool: &PgPool,
    user_id: Uuid,
    request: CreateMemoryRequest,
) -> Result<MemoryRow, ServiceError> {
    let content = validate_memory_content(request.content.as_deref())?;
    if let Some(project_id) = request.project_id
        && projects::fetch_project_ref(pool, user_id, project_id)
            .await?
            .is_none()
    {
        return Err(ServiceError::NotFound);
    }
    let now = Utc::now();
    let row = sqlx::query_as::<_, MemoryRow>(
        "INSERT INTO ai_memories (id, user_id, project_id, content, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $5) \
         RETURNING id, project_id, content, source_session_id, created_at, updated_at",
    )
    .bind(new_id())
    .bind(user_id)
    .bind(request.project_id)
    .bind(&content)
    .bind(now)
    .fetch_one(pool)
    .await?;
    Ok(row)
}

pub async fn update_memory(
    pool: &PgPool,
    user_id: Uuid,
    memory_id: Uuid,
    request: UpdateMemoryRequest,
) -> Result<MemoryRow, ServiceError> {
    let content = validate_memory_content(request.content.as_deref())?;
    let now = Utc::now();
    let row = sqlx::query_as::<_, MemoryRow>(
        "UPDATE ai_memories SET content = $3, updated_at = $4 \
         WHERE id = $1 AND user_id = $2 \
         RETURNING id, project_id, content, source_session_id, created_at, updated_at",
    )
    .bind(memory_id)
    .bind(user_id)
    .bind(&content)
    .bind(now)
    .fetch_optional(pool)
    .await?
    .ok_or(ServiceError::NotFound)?;
    Ok(row)
}

pub async fn delete_memory(
    pool: &PgPool,
    user_id: Uuid,
    memory_id: Uuid,
) -> Result<(), ServiceError> {
    let result = sqlx::query("DELETE FROM ai_memories WHERE id = $1 AND user_id = $2")
        .bind(memory_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(ServiceError::NotFound);
    }
    Ok(())
}

pub async fn prompt_memories(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<String>, ServiceError> {
    let rows = sqlx::query_scalar::<_, String>(
        "SELECT content FROM ai_memories \
         WHERE user_id = $1 AND (project_id IS NULL OR project_id = $2) \
         ORDER BY updated_at DESC, id ASC LIMIT 20",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn session_summary(
    pool: &PgPool,
    session_id: Uuid,
) -> Result<Option<String>, ServiceError> {
    let summary = sqlx::query_scalar::<_, String>(
        "SELECT summary FROM ai_chat_summaries WHERE session_id = $1",
    )
    .bind(session_id)
    .fetch_optional(pool)
    .await?;
    Ok(summary)
}

/// Summarize messages older than the 30-message window. Raw messages are deleted
/// only after the provider returns a summary, so a failed summary never loses text.
pub async fn compact_history(
    pool: &PgPool,
    config: &crate::config::AiProviderConfig,
    session_id: Uuid,
) -> Result<(), ServiceError> {
    let messages = repo::list_messages(pool, session_id).await?;
    if messages.len() <= CHAT_RECENT_MESSAGE_LIMIT as usize {
        return Ok(());
    }
    let split = messages.len() - CHAT_RECENT_MESSAGE_LIMIT as usize;
    let older = &messages[..split];
    let existing = session_summary(pool, session_id).await?.unwrap_or_default();
    let transcript = older
        .iter()
        .map(|message| format!("{}: {}", message.role, message.content))
        .collect::<Vec<_>>()
        .join("\n");
    let prompt = format!(
        "请把下面较旧的对话压缩为不超过 500 字的非事实摘要，只记录讨论话题、用户意图和未决问题，不要补充新事实或结论。已有摘要：{}。\n对话片段：\n{}",
        existing, transcript
    );
    let reply = provider::complete_chat(
        config,
        &[ProviderMessage {
            role: "user".to_owned(),
            content: prompt,
        }],
        0,
    )
    .await?;
    let summary = reply.content.trim();
    if summary.is_empty() {
        return Ok(());
    }
    let ids = older.iter().map(|message| message.id).collect::<Vec<_>>();
    let now = Utc::now();
    let mut transaction = pool.begin().await?;
    sqlx::query(
        "INSERT INTO ai_chat_summaries (session_id, summary, covered_count, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $4) \
         ON CONFLICT (session_id) DO UPDATE \
         SET summary = $2, updated_at = $4, covered_count = ai_chat_summaries.covered_count + $3",
    )
    .bind(session_id)
    .bind(summary)
    .bind(ids.len() as i32)
    .bind(now)
    .execute(&mut *transaction)
    .await?;
    sqlx::query("DELETE FROM ai_chat_messages WHERE session_id = $1 AND id = ANY($2)")
        .bind(session_id)
        .bind(&ids)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(())
}

#[derive(Debug, Clone)]
struct AppliedTagLink {
    entity_type: String,
    entity_id: Uuid,
    tag_id: Uuid,
}

#[derive(Debug)]
struct Applied {
    plan_item_ids: Vec<Uuid>,
    goal_ids: Vec<Uuid>,
    tag_links: Vec<AppliedTagLink>,
}

async fn execute_action(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    project_id: Uuid,
    action: &Value,
    source: &str,
    source_ref: Uuid,
) -> Result<String, ServiceError> {
    match action.get("type").and_then(Value::as_str) {
        Some("plan_item") => {
            let task_id = action
                .get("taskId")
                .and_then(Value::as_str)
                .ok_or_else(|| ServiceError::validation("taskId", "变更动作缺少 taskId"))?;
            let task_id = super::super::super::shared::parse::parse_uuid(task_id, "taskId")?;
            let planned_for = action
                .get("plannedFor")
                .and_then(Value::as_str)
                .ok_or_else(|| ServiceError::validation("plannedFor", "变更动作缺少 plannedFor"))?;
            let item = planning::create_plan_item(
                pool,
                user_id,
                timezone,
                planning::CreatePlanItemRequest {
                    task_id: Some(task_id),
                    planned_for: Some(planned_for.to_owned()),
                },
            )
            .await?;
            sqlx::query(
                "UPDATE plan_items SET source = $1, source_ref = $2 \
                 WHERE id = $3 AND user_id = $4",
            )
            .bind(source)
            .bind(source_ref)
            .bind(item.id)
            .bind(user_id)
            .execute(pool)
            .await?;
            Ok(format!("plan:{}", item.id))
        }
        Some("complete_goal") => {
            let goal_id = action
                .get("goalId")
                .and_then(Value::as_str)
                .ok_or_else(|| ServiceError::validation("goalId", "变更动作缺少 goalId"))?;
            let goal_id = super::super::super::shared::parse::parse_uuid(goal_id, "goalId")?;
            let owner_project: Option<Uuid> =
                sqlx::query_scalar("SELECT project_id FROM goals WHERE id = $1 AND user_id = $2")
                    .bind(goal_id)
                    .bind(user_id)
                    .fetch_optional(pool)
                    .await?;
            if owner_project != Some(project_id) {
                return Err(ServiceError::NotFound);
            }
            projects::complete_goal(pool, user_id, goal_id).await?;
            Ok(format!("goal:{goal_id}"))
        }
        Some("tag_entity") => {
            let entity_type = action
                .get("entityType")
                .and_then(Value::as_str)
                .filter(|value| matches!(*value, "goal" | "task"))
                .ok_or_else(|| ServiceError::validation("entityType", "变更动作缺少实体类型"))?;
            let entity_id = action
                .get("entityId")
                .and_then(Value::as_str)
                .ok_or_else(|| ServiceError::validation("entityId", "变更动作缺少 entityId"))?;
            let tag_id = action
                .get("tagId")
                .and_then(Value::as_str)
                .ok_or_else(|| ServiceError::validation("tagId", "变更动作缺少 tagId"))?;
            let entity_id = super::super::super::shared::parse::parse_uuid(entity_id, "entityId")?;
            let tag_id = super::super::super::shared::parse::parse_uuid(tag_id, "tagId")?;
            tags::attach_tag(
                pool,
                user_id,
                entity_type,
                entity_id,
                tags::AttachTagRequest {
                    tag_id: Some(tag_id),
                },
            )
            .await?;
            Ok(format!("tag:{entity_type}:{entity_id}:{tag_id}"))
        }
        _ => Err(ServiceError::validation("actions", "不支持的变更动作类型")),
    }
}

async fn execute_actions(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    project_id: Uuid,
    actions: &[Value],
    source: &str,
    source_ref: Uuid,
) -> Result<Applied, (ServiceError, Applied)> {
    let mut applied = Applied {
        plan_item_ids: Vec::new(),
        goal_ids: Vec::new(),
        tag_links: Vec::new(),
    };
    for action in actions {
        match execute_action(
            pool, user_id, timezone, project_id, action, source, source_ref,
        )
        .await
        {
            Ok(marker) => {
                if let Some(id) = marker.strip_prefix("plan:")
                    && let Ok(id) = Uuid::parse_str(id)
                {
                    applied.plan_item_ids.push(id);
                } else if let Some(id) = marker.strip_prefix("goal:")
                    && let Ok(id) = Uuid::parse_str(id)
                {
                    applied.goal_ids.push(id);
                } else if let Some(rest) = marker.strip_prefix("tag:") {
                    let parts: Vec<&str> = rest.split(':').collect();
                    if let [entity_type, entity_id, tag_id] = parts.as_slice()
                        && let (Ok(entity_id), Ok(tag_id)) =
                            (Uuid::parse_str(entity_id), Uuid::parse_str(tag_id))
                    {
                        applied.tag_links.push(AppliedTagLink {
                            entity_type: (*entity_type).to_owned(),
                            entity_id,
                            tag_id,
                        });
                    }
                }
            }
            Err(error) => return Err((error, applied)),
        }
    }
    Ok(applied)
}

async fn rollback_applied(pool: &PgPool, user_id: Uuid, applied: &Applied) {
    for plan_item_id in &applied.plan_item_ids {
        let _ = planning::cancel_plan_item(pool, user_id, *plan_item_id).await;
    }
    for goal_id in &applied.goal_ids {
        let _ = projects::reopen_goal(pool, user_id, *goal_id).await;
    }
    for link in &applied.tag_links {
        let _ = tags::detach_tag(
            pool,
            user_id,
            &link.entity_type,
            link.entity_id,
            link.tag_id,
        )
        .await;
    }
}

fn applied_to_value(applied: &Applied) -> Value {
    json!({
        "planItemIds": applied.plan_item_ids,
        "goalIds": applied.goal_ids,
        "tagLinks": applied.tag_links.iter().map(|link| json!({
            "entityType": link.entity_type,
            "entityId": link.entity_id,
            "tagId": link.tag_id,
        })).collect::<Vec<_>>(),
    })
}

fn validate_action_payload(payload: &Value) -> Result<Vec<Value>, ServiceError> {
    let actions = payload
        .as_array()
        .ok_or_else(|| ServiceError::validation("actions", "变更集 payload 必须是数组"))?
        .clone();
    if actions.is_empty() || actions.len() > 100 {
        return Err(ServiceError::validation(
            "actions",
            "一次变更集需包含 1–100 个动作",
        ));
    }
    for action in &actions {
        match action.get("type").and_then(Value::as_str) {
            Some("plan_item") => {
                action
                    .get("taskId")
                    .and_then(Value::as_str)
                    .ok_or_else(|| ServiceError::validation("taskId", "缺少 taskId"))?;
                let planned = action
                    .get("plannedFor")
                    .and_then(Value::as_str)
                    .ok_or_else(|| ServiceError::validation("plannedFor", "缺少 plannedFor"))?;
                parse_learning_date(planned, "plannedFor")?;
            }
            Some("complete_goal") => {
                action
                    .get("goalId")
                    .and_then(Value::as_str)
                    .ok_or_else(|| ServiceError::validation("goalId", "缺少 goalId"))?;
            }
            Some("tag_entity") => {
                let entity_type = action
                    .get("entityType")
                    .and_then(Value::as_str)
                    .ok_or_else(|| ServiceError::validation("entityType", "缺少 entityType"))?;
                if !matches!(entity_type, "goal" | "task") {
                    return Err(ServiceError::validation(
                        "entityType",
                        "entityType 必须为 goal 或 task",
                    ));
                }
                for field in ["entityId", "tagId"] {
                    action
                        .get(field)
                        .and_then(Value::as_str)
                        .ok_or_else(|| ServiceError::validation(field, format!("缺少 {field}")))?;
                }
            }
            _ => {
                return Err(ServiceError::validation("actions", "不支持的变更动作类型"));
            }
        }
    }
    Ok(actions)
}

async fn find_change_set(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    change_set_id: Uuid,
) -> Result<Option<ChangeSetRow>, sqlx::Error> {
    sqlx::query_as::<_, ChangeSetRow>(
        "SELECT id, project_id, session_id, change_type, risk_level, status, payload, result, \
                error, created_at, updated_at, applied_at, rejected_at, undone_at, expires_at \
         FROM ai_change_sets WHERE id = $1 AND user_id = $2 AND project_id = $3",
    )
    .bind(change_set_id)
    .bind(user_id)
    .bind(project_id)
    .fetch_optional(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
async fn insert_change_set(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    session_id: Option<Uuid>,
    change_type: &str,
    risk_level: &str,
    payload: Value,
    now: DateTime<Utc>,
    expires_at: DateTime<Utc>,
) -> Result<ChangeSetRow, ServiceError> {
    let id = new_id();
    let row = sqlx::query_as::<_, ChangeSetRow>(
        "INSERT INTO ai_change_sets \
         (id, user_id, project_id, session_id, change_type, risk_level, status, payload, created_at, updated_at, expires_at) \
         VALUES ($1, $2, $3, $4, $5, $6, 'pending', $7, $8, $8, $9) \
         RETURNING id, project_id, session_id, change_type, risk_level, status, payload, result, \
                   error, created_at, updated_at, applied_at, rejected_at, undone_at, expires_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(session_id)
    .bind(change_type)
    .bind(risk_level)
    .bind(payload)
    .bind(now)
    .bind(expires_at)
    .fetch_one(pool)
    .await?;
    Ok(row)
}

pub async fn list_change_sets(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    status: Option<&str>,
) -> Result<ChangeSetList, ServiceError> {
    if projects::fetch_project_ref(pool, user_id, project_id)
        .await?
        .is_none()
    {
        return Err(ServiceError::NotFound);
    }
    let status = match status {
        Some(raw) if raw != "all" => {
            if ![
                "pending", "applied", "rejected", "expired", "failed", "undone",
            ]
            .contains(&raw)
            {
                return Err(ServiceError::validation("status", "无效的变更集状态"));
            }
            Some(raw)
        }
        _ => None,
    };
    let rows = sqlx::query_as::<_, ChangeSetRow>(
        "SELECT id, project_id, session_id, change_type, risk_level, status, payload, result, \
                error, created_at, updated_at, applied_at, rejected_at, undone_at, expires_at \
         FROM ai_change_sets WHERE user_id = $1 AND project_id = $2 \
           AND ($3::text IS NULL OR status = $3) \
         ORDER BY created_at DESC, id DESC LIMIT 100",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(status)
    .fetch_all(pool)
    .await?;
    Ok(ChangeSetList { items: rows })
}

async fn apply_change_set_internal(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    project_id: Uuid,
    row: ChangeSetRow,
    actor: &str,
    now: DateTime<Utc>,
) -> Result<ChangeSetRow, ServiceError> {
    if row.status != "pending" {
        return Err(ServiceError::conflict(
            "change_set_not_pending",
            "变更集不是待确认状态",
        ));
    }
    if now > row.expires_at {
        sqlx::query("UPDATE ai_change_sets SET status = 'expired', updated_at = $2 WHERE id = $1")
            .bind(row.id)
            .bind(now)
            .execute(pool)
            .await?;
        return Err(ServiceError::conflict(
            "change_set_expired",
            "变更集已过期，请重新生成",
        ));
    }
    let actions = validate_action_payload(&row.payload)?;
    let source = if row.risk_level == "B" {
        "ai_preauth"
    } else {
        "ai_change"
    };
    let applied = match execute_actions(
        pool, user_id, timezone, project_id, &actions, source, row.id,
    )
    .await
    {
        Ok(applied) => applied,
        Err((error, partial)) => {
            rollback_applied(pool, user_id, &partial).await;
            sqlx::query(
                "UPDATE ai_change_sets SET status = 'failed', error = $2, updated_at = $3 WHERE id = $1",
            )
            .bind(row.id)
            .bind(error.to_string())
            .bind(now)
            .execute(pool)
            .await?;
            return Err(error);
        }
    };
    let result = applied_to_value(&applied);
    let updated = sqlx::query_as::<_, ChangeSetRow>(
        "UPDATE ai_change_sets SET status = 'applied', result = $2, error = NULL, \
                updated_at = $3, applied_at = $3 WHERE id = $1 \
         RETURNING id, project_id, session_id, change_type, risk_level, status, payload, result, \
                   error, created_at, updated_at, applied_at, rejected_at, undone_at, expires_at",
    )
    .bind(row.id)
    .bind(&result)
    .bind(now)
    .fetch_one(pool)
    .await?;
    let _ = privacy::log_audit(
        pool,
        user_id,
        Some(project_id),
        "ai_change_applied",
        Some("change_set"),
        Some(row.id),
        actor,
        json!({
            "changeType": row.change_type,
            "riskLevel": row.risk_level,
            "planItemIds": applied.plan_item_ids,
            "goalIds": applied.goal_ids,
            "tagLinks": applied.tag_links.len(),
        }),
    )
    .await;
    Ok(updated)
}

pub async fn apply_change_set(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    project_id: Uuid,
    change_set_id: Uuid,
) -> Result<ChangeSetRow, ServiceError> {
    let row = find_change_set(pool, user_id, project_id, change_set_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    apply_change_set_internal(pool, user_id, timezone, project_id, row, "user", Utc::now()).await
}

pub async fn reject_change_set(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    change_set_id: Uuid,
) -> Result<ChangeSetRow, ServiceError> {
    let now = Utc::now();
    let row = sqlx::query_as::<_, ChangeSetRow>(
        "UPDATE ai_change_sets SET status = 'rejected', rejected_at = $2, updated_at = $2 \
         WHERE id = $1 AND user_id = $3 AND project_id = $4 AND status = 'pending' \
         RETURNING id, project_id, session_id, change_type, risk_level, status, payload, result, \
                   error, created_at, updated_at, applied_at, rejected_at, undone_at, expires_at",
    )
    .bind(change_set_id)
    .bind(now)
    .bind(user_id)
    .bind(project_id)
    .fetch_optional(pool)
    .await?;
    let row = match row {
        Some(row) => row,
        None => {
            let existing = find_change_set(pool, user_id, project_id, change_set_id)
                .await?
                .ok_or(ServiceError::NotFound)?;
            return Err(ServiceError::conflict(
                "change_set_not_pending",
                format!("变更集当前状态为 {}，无法拒绝", existing.status),
            ));
        }
    };
    let _ = privacy::log_audit(
        pool,
        user_id,
        Some(project_id),
        "ai_change_rejected",
        Some("change_set"),
        Some(change_set_id),
        "user",
        json!({}),
    )
    .await;
    Ok(row)
}

pub async fn undo_change_set(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    change_set_id: Uuid,
) -> Result<ChangeSetRow, ServiceError> {
    let now = Utc::now();
    let row = find_change_set(pool, user_id, project_id, change_set_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if row.status != "applied" {
        return Err(ServiceError::conflict(
            "change_set_not_applied",
            "只有已应用的变更集可以撤销",
        ));
    }
    if let Some(applied_at) = row.applied_at
        && now - applied_at > Duration::days(30)
    {
        return Err(ServiceError::conflict(
            "change_set_undo_expired",
            "已超过 30 天撤销期限",
        ));
    }
    let result = row.result.clone().unwrap_or(Value::Null);
    let plan_ids = result
        .get("planItemIds")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for value in plan_ids {
        if let Some(id) = value.as_str().and_then(|raw| Uuid::parse_str(raw).ok()) {
            let _ = planning::cancel_plan_item(pool, user_id, id).await;
        }
    }
    let goal_ids = result
        .get("goalIds")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for value in goal_ids {
        if let Some(id) = value.as_str().and_then(|raw| Uuid::parse_str(raw).ok()) {
            let _ = projects::reopen_goal(pool, user_id, id).await;
        }
    }
    let tag_links = result
        .get("tagLinks")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for value in tag_links {
        let entity_type = value.get("entityType").and_then(Value::as_str);
        let entity_id = value
            .get("entityId")
            .and_then(Value::as_str)
            .and_then(|raw| Uuid::parse_str(raw).ok());
        let tag_id = value
            .get("tagId")
            .and_then(Value::as_str)
            .and_then(|raw| Uuid::parse_str(raw).ok());
        if let (Some(entity_type), Some(entity_id), Some(tag_id)) = (entity_type, entity_id, tag_id)
        {
            let _ = tags::detach_tag(pool, user_id, entity_type, entity_id, tag_id).await;
        }
    }
    let updated = sqlx::query_as::<_, ChangeSetRow>(
        "UPDATE ai_change_sets SET status = 'undone', undone_at = $2, updated_at = $2 \
         WHERE id = $1 \
         RETURNING id, project_id, session_id, change_type, risk_level, status, payload, result, \
                   error, created_at, updated_at, applied_at, rejected_at, undone_at, expires_at",
    )
    .bind(row.id)
    .bind(now)
    .fetch_one(pool)
    .await?;
    let _ = privacy::log_audit(
        pool,
        user_id,
        Some(project_id),
        "ai_change_undone",
        Some("change_set"),
        Some(change_set_id),
        "user",
        json!({}),
    )
    .await;
    Ok(updated)
}

async fn planned_dates(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<HashMap<Uuid, NaiveDate>, sqlx::Error> {
    let rows: Vec<(Uuid, NaiveDate)> = sqlx::query_as(
        "SELECT task_id, planned_for FROM plan_items \
         WHERE user_id = $1 AND status = 'planned'",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().collect())
}

async fn daily_planned_minutes(
    pool: &PgPool,
    user_id: Uuid,
    date: NaiveDate,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COALESCE(SUM(COALESCE(t.estimated_minutes, 0) + t.buffer_minutes), 0)::bigint \
         FROM plan_items pi \
         JOIN tasks t ON t.id = pi.task_id AND t.user_id = pi.user_id \
         WHERE pi.user_id = $1 AND pi.planned_for = $2 AND pi.status <> 'cancelled'",
    )
    .bind(user_id)
    .bind(date)
    .fetch_one(pool)
    .await
}

async fn build_plan_actions(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    project_id: Uuid,
    days: i64,
    max_items: usize,
) -> Result<Vec<Value>, ServiceError> {
    let detail = projects::get_project_detail(pool, user_id, project_id).await?;
    let today_text = current_learning_date(timezone, Utc::now())
        .map_err(|error| ServiceError::internal(error.to_string()))?;
    let today = parse_learning_date(&today_text, "date")?;
    let mut planned = planned_dates(pool, user_id).await?;
    let mut scheduled = planned.clone();
    let completed: HashSet<Uuid> = detail
        .tasks
        .iter()
        .filter(|task| task.completed_at.is_some())
        .map(|task| task.id)
        .collect();
    let mut tasks: Vec<_> = detail
        .tasks
        .iter()
        .filter(|task| task.completed_at.is_none() && task.split_at.is_none())
        .collect();
    tasks.sort_by_key(|task| (task.effective_priority, task.created_at, task.id));
    let mut actions = Vec::new();
    for offset in 0..days {
        let date = today + Duration::days(offset);
        if actions.len() >= max_items {
            break;
        }
        if planning::date_in_vacation(pool, user_id, date).await? {
            continue;
        }
        let available = availability::capacity_minutes(
            pool,
            user_id,
            date.weekday().num_days_from_monday() as i16,
        )
        .await?;
        let planned_minutes = daily_planned_minutes(pool, user_id, date).await?;
        let configured = available.is_some();
        let mut remaining = available
            .map(|minutes| i64::from(minutes) - planned_minutes)
            .unwrap_or(i64::MAX);
        let mut per_day = 0;
        loop {
            if actions.len() >= max_items || per_day >= 20 {
                break;
            }
            if !configured && per_day >= 5 {
                break;
            }
            let mut picked = None;
            for task in &tasks {
                if actions.len() >= max_items {
                    break;
                }
                if scheduled.contains_key(&task.id) {
                    continue;
                }
                let dependencies_ready = task.depends_on_task_ids.iter().all(|dep| {
                    completed.contains(dep)
                        || scheduled
                            .get(dep)
                            .is_some_and(|scheduled_for| *scheduled_for < date)
                });
                if !dependencies_ready {
                    continue;
                }
                let cost =
                    i64::from(task.estimated_minutes.unwrap_or(0)) + i64::from(task.buffer_minutes);
                if configured && cost > remaining {
                    continue;
                }
                picked = Some((task.id, cost));
                break;
            }
            let Some((task_id, cost)) = picked else {
                break;
            };
            scheduled.insert(task_id, date);
            planned.entry(task_id).or_insert(date);
            remaining -= cost;
            per_day += 1;
            let title = detail
                .tasks
                .iter()
                .find(|task| task.id == task_id)
                .map(|task| task.title.clone())
                .unwrap_or_default();
            actions.push(json!({
                "type": "plan_item",
                "taskId": task_id,
                "plannedFor": date.format("%Y-%m-%d").to_string(),
                "title": title,
            }));
        }
    }
    Ok(actions)
}

/// Build B2 auto-tag actions for newly created goals/tasks. Only existing
/// project/public tags whose names appear in the entity text are attached;
/// user-edited fields are never rewritten.
async fn build_tag_actions(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    since: DateTime<Utc>,
    max_items: usize,
) -> Result<Vec<Value>, ServiceError> {
    let rows: Vec<(String, Uuid, String, Uuid, String)> = sqlx::query_as(
        "SELECT 'goal', g.id, g.title, t.id, t.name \
         FROM goals g \
         JOIN tags t ON t.user_id = g.user_id AND (t.project_id = g.project_id OR t.scope = 'public') \
         WHERE g.user_id = $1 AND g.project_id = $2 AND g.created_at >= $3 \
           AND position(lower(t.name) in lower(g.title || ' ' || g.description)) > 0 \
           AND NOT EXISTS (SELECT 1 FROM tag_links l WHERE l.user_id = $1 \
               AND l.tag_id = t.id AND l.entity_type = 'goal' AND l.entity_id = g.id) \
         UNION ALL \
         SELECT 'task', tk.id, tk.title, t.id, t.name \
         FROM tasks tk \
         JOIN tags t ON t.user_id = tk.user_id AND (t.project_id = tk.project_id OR t.scope = 'public') \
         WHERE tk.user_id = $1 AND tk.project_id = $2 AND tk.created_at >= $3 \
           AND position(lower(t.name) in lower(tk.title || ' ' || tk.notes)) > 0 \
           AND NOT EXISTS (SELECT 1 FROM tag_links l WHERE l.user_id = $1 \
               AND l.tag_id = t.id AND l.entity_type = 'task' AND l.entity_id = tk.id) \
         ORDER BY 1, 2, 4 LIMIT $4",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(since)
    .bind(max_items as i64)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(entity_type, entity_id, title, tag_id, tag_name)| {
            json!({
                "type": "tag_entity",
                "entityType": entity_type,
                "entityId": entity_id,
                "title": title,
                "tagId": tag_id,
                "tagName": tag_name,
            })
        })
        .collect())
}

pub async fn create_plan_proposal(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    project_id: Uuid,
    request: ProposalRequest,
) -> Result<ChangeSetRow, ServiceError> {
    privacy::ensure_ai_allowed(pool, user_id, project_id, false).await?;
    let limit = request.max_items.unwrap_or(10).clamp(1, 20) as usize;
    let actions = build_plan_actions(pool, user_id, timezone, project_id, 7, limit).await?;
    if actions.is_empty() {
        return Err(ServiceError::conflict(
            "no_plannable_tasks",
            "当前没有可安排的未完成任务",
        ));
    }
    let _ = validate_action_payload(&Value::Array(actions.clone()))?;
    let now = Utc::now();
    insert_change_set(
        pool,
        user_id,
        project_id,
        request.session_id,
        "plan_items",
        "C",
        Value::Array(actions),
        now,
        now + Duration::hours(24),
    )
    .await
}

pub async fn list_preauthorizations(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<PreauthList, ServiceError> {
    if projects::fetch_project_ref(pool, user_id, project_id)
        .await?
        .is_none()
    {
        return Err(ServiceError::NotFound);
    }
    let rows: Vec<(String, bool, Value, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT action_type, enabled, config, last_run_at FROM ai_preauthorizations \
         WHERE user_id = $1 AND project_id = $2",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    let mut items = Vec::new();
    for action_type in PREAUTH_TYPES {
        if let Some((_, enabled, config, last_run_at)) =
            rows.iter().find(|(kind, _, _, _)| kind == action_type)
        {
            items.push(PreauthItem {
                action_type: action_type.to_owned(),
                enabled: *enabled,
                config: config.clone(),
                last_run_at: *last_run_at,
            });
        } else {
            items.push(PreauthItem {
                action_type: action_type.to_owned(),
                enabled: false,
                config: json!({}),
                last_run_at: None,
            });
        }
    }
    Ok(PreauthList { items })
}

fn validate_preauth_type(action_type: &str) -> Result<&'static str, ServiceError> {
    PREAUTH_TYPES
        .iter()
        .find(|kind| **kind == action_type)
        .copied()
        .ok_or_else(|| ServiceError::validation("actionType", "不支持的预授权类型"))
}

pub async fn update_preauthorization(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    action_type: &str,
    request: UpdatePreauthRequest,
) -> Result<PreauthItem, ServiceError> {
    privacy::ensure_ai_allowed(pool, user_id, project_id, false).await?;
    let action_type = validate_preauth_type(action_type)?;
    let enabled = request.enabled.unwrap_or(false);
    let config = request.config.unwrap_or_else(|| json!({}));
    let now = Utc::now();
    let (action_type, enabled, config, last_run_at): (String, bool, Value, Option<DateTime<Utc>>) =
        sqlx::query_as(
            "INSERT INTO ai_preauthorizations \
             (id, user_id, project_id, action_type, enabled, config, created_at, updated_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $7) \
             ON CONFLICT (user_id, project_id, action_type) DO UPDATE \
             SET enabled = $5, config = $6, updated_at = $7 \
             RETURNING action_type, enabled, config, last_run_at",
        )
        .bind(new_id())
        .bind(user_id)
        .bind(project_id)
        .bind(action_type)
        .bind(enabled)
        .bind(&config)
        .bind(now)
        .fetch_one(pool)
        .await?;
    let _ = privacy::log_audit(
        pool,
        user_id,
        Some(project_id),
        "ai_preauth_updated",
        Some("preauthorization"),
        None,
        "user",
        json!({ "actionType": action_type, "enabled": enabled }),
    )
    .await;
    Ok(PreauthItem {
        action_type,
        enabled,
        config,
        last_run_at,
    })
}

pub async fn pause_preauthorizations(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<PreauthList, ServiceError> {
    if projects::fetch_project_ref(pool, user_id, project_id)
        .await?
        .is_none()
    {
        return Err(ServiceError::NotFound);
    }
    sqlx::query(
        "UPDATE ai_preauthorizations SET enabled = FALSE, updated_at = $3 \
         WHERE user_id = $1 AND project_id = $2",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(Utc::now())
    .execute(pool)
    .await?;
    let _ = privacy::log_audit(
        pool,
        user_id,
        Some(project_id),
        "ai_preauth_paused_all",
        Some("preauthorization"),
        None,
        "user",
        json!({}),
    )
    .await;
    list_preauthorizations(pool, user_id, project_id).await
}

async fn preauth_config(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    action_type: &str,
) -> Result<Option<(bool, Value)>, ServiceError> {
    let row: Option<(bool, Value)> = sqlx::query_as(
        "SELECT enabled, config FROM ai_preauthorizations \
         WHERE user_id = $1 AND project_id = $2 AND action_type = $3",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(action_type)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn run_preauthorization(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    project_id: Uuid,
    action_type: &str,
    now: DateTime<Utc>,
    manual: bool,
) -> Result<Option<ChangeSetRow>, ServiceError> {
    let action_type = validate_preauth_type(action_type)?;
    let Some((enabled, config)) = preauth_config(pool, user_id, project_id, action_type).await?
    else {
        return Err(ServiceError::conflict(
            "preauth_not_found",
            "请先启用该预授权项",
        ));
    };
    if !manual && !enabled {
        return Ok(None);
    }
    if manual && !enabled {
        return Err(ServiceError::conflict(
            "preauth_disabled",
            "预授权未启用，请先开启再运行",
        ));
    }
    privacy::ensure_ai_allowed(pool, user_id, project_id, false).await?;
    let actions = match action_type {
        "b1_planning" => {
            let days = config
                .get("days")
                .and_then(Value::as_i64)
                .unwrap_or(14)
                .clamp(1, 14);
            let limit = config
                .get("maxItems")
                .and_then(Value::as_i64)
                .unwrap_or(20)
                .clamp(1, 20) as usize;
            build_plan_actions(pool, user_id, timezone, project_id, days, limit).await?
        }
        "b2_tagging" => {
            let since: DateTime<Utc> = sqlx::query_scalar(
                "SELECT COALESCE(last_run_at, created_at) FROM ai_preauthorizations \
                 WHERE user_id = $1 AND project_id = $2 AND action_type = $3",
            )
            .bind(user_id)
            .bind(project_id)
            .bind(action_type)
            .fetch_one(pool)
            .await?;
            build_tag_actions(pool, user_id, project_id, since, 20).await?
        }
        "b3_goal_progress" => {
            let selected: HashSet<Uuid> = config
                .get("goalIds")
                .and_then(Value::as_array)
                .map(|values| {
                    values
                        .iter()
                        .filter_map(Value::as_str)
                        .filter_map(|raw| Uuid::parse_str(raw).ok())
                        .collect()
                })
                .unwrap_or_default();
            if selected.is_empty() {
                Vec::new()
            } else {
                let detail = projects::get_project_detail(pool, user_id, project_id).await?;
                detail
                    .goals
                    .iter()
                    .filter(|goal| {
                        selected.contains(&goal.id)
                            && !matches!(goal.criterion_type.as_str(), "mastery" | "ai_judgment")
                            && goal.completed_at.is_none()
                            && goal.progress.achieved
                    })
                    .map(|goal| {
                        json!({
                            "type": "complete_goal",
                            "goalId": goal.id,
                            "title": goal.title,
                        })
                    })
                    .collect()
            }
        }
        _ => Vec::new(),
    };
    let now_text = now;
    sqlx::query(
        "UPDATE ai_preauthorizations SET last_run_at = $4, updated_at = $4 \
         WHERE user_id = $1 AND project_id = $2 AND action_type = $3",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(action_type)
    .bind(now_text)
    .execute(pool)
    .await?;
    if actions.is_empty() {
        return Ok(None);
    }
    validate_action_payload(&Value::Array(actions.clone()))?;
    let change_type = match action_type {
        "b3_goal_progress" => "complete_goals",
        "b2_tagging" => "tags",
        _ => "plan_items",
    };
    let row = insert_change_set(
        pool,
        user_id,
        project_id,
        None,
        change_type,
        "B",
        Value::Array(actions),
        now_text,
        now_text + Duration::hours(24),
    )
    .await?;
    let row = apply_change_set_internal(
        pool,
        user_id,
        timezone,
        project_id,
        row,
        "ai_preauth",
        now_text,
    )
    .await?;
    Ok(Some(row))
}

/// Run B-class preauthorizations that are due after 04:00 local time.
#[allow(clippy::type_complexity)]
pub async fn run_due_preauthorizations(
    pool: &PgPool,
    now: DateTime<Utc>,
) -> Result<(), ServiceError> {
    let rows: Vec<(Uuid, Uuid, String, Option<DateTime<Utc>>, String)> = sqlx::query_as(
        "SELECT p.user_id, p.project_id, p.action_type, p.last_run_at, u.timezone \
         FROM ai_preauthorizations p JOIN users u ON u.id = p.user_id \
         WHERE p.enabled = TRUE",
    )
    .fetch_all(pool)
    .await?;
    for (user_id, project_id, action_type, last_run_at, timezone) in rows {
        let Ok(tz) = timezone.parse::<chrono_tz::Tz>() else {
            continue;
        };
        let local = now.with_timezone(&tz);
        if local.hour() < 4 {
            continue;
        }
        let boundary = chrono::NaiveDateTime::new(
            local.date_naive(),
            chrono::NaiveTime::from_hms_opt(4, 0, 0).expect("valid time"),
        );
        let Some(boundary_utc) = tz.from_local_datetime(&boundary).earliest() else {
            continue;
        };
        if last_run_at.is_some_and(|last| last >= boundary_utc.with_timezone(&Utc)) {
            continue;
        }
        if let Err(error) = run_preauthorization(
            pool,
            user_id,
            &timezone,
            project_id,
            &action_type,
            now,
            false,
        )
        .await
        {
            tracing::warn!(%error, %project_id, %action_type, "preauthorization run failed");
        }
    }
    Ok(())
}
