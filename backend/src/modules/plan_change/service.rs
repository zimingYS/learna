//! 提案服务：生成、列表、接受、拒绝。
//!
//! 生成只写 `change_proposals(pending)`；接受在单事务内完成领域校验与变更（ADR-020 D-106）。
//! 外部 HTTP（ai-service）在事务外调用，长事务不持锁。应用细节见 `apply.rs`。

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::dto::{
    ProposalContext, ProposalContextDto, ProposalItem, ProposalListData, ProposalQuery,
    ProposalRow, ProposeRequest, ProposeResult, PythonProposalDraft, PythonProposalEnvelope,
    PythonProposeRequest,
};
use super::payload::{self, ProposalPayload};
use super::{apply, context, rules};
use crate::app_state::AppState;
use crate::modules::audit::{self, AuditEvent};
use crate::shared::enums::{ProposalStatus, ProposalType};
use crate::shared::{AppError, AppResult};

const PROPOSAL_COLUMNS: &str = r#"
    id, proposal_type, target_type, target_id, payload, reason, status,
    created_at, reviewed_at, applied_at
"#;

// 项目筛选只使用可验证的目标关联：schedule_change → 计划活动，
// roadmap_change → 路线或 payload 中的项目；其它类型在指定项目时不命中。
// 项目归属由 owner_id 条件共同保证。
const PROJECT_SCOPE_CONDITION: &str = r#"
    ($3::uuid IS NULL OR (
        proposal_type = 'schedule_change' AND EXISTS (
            SELECT 1 FROM scheduled_activities sa
            WHERE sa.id = change_proposals.target_id
              AND sa.owner_id = change_proposals.owner_id
              AND sa.project_id = $3
        )
    ) OR (
        proposal_type = 'roadmap_change' AND (
            EXISTS (
                SELECT 1 FROM roadmaps r
                WHERE r.id = change_proposals.target_id AND r.project_id = $3
            ) OR EXISTS (
                SELECT 1 FROM learning_projects p
                WHERE p.id = $3
                  AND p.owner_id = change_proposals.owner_id
                  AND p.id::text = change_proposals.payload->>'project_id'
            )
        )
    ))
"#;

pub async fn generate(
    state: &AppState,
    owner_id: Uuid,
    req: &ProposeRequest,
) -> AppResult<ProposeResult> {
    let period_days = rules::resolve_period_days(req.period_days)?;
    if let Some(project_id) = req.project_id {
        ensure_project_owned(&state.db, owner_id, project_id).await?;
    }

    let now = Utc::now();
    let collected = context::collect(&state.db, owner_id, now, period_days, req.project_id).await?;
    rules::ensure_has_planning_data(collected.planned_count, collected.task_count)?;

    let body = PythonProposeRequest {
        period_days,
        project_id: req.project_id,
        context: ProposalContext {
            period_days,
            project_id: req.project_id,
            planned_activities: collected.planned_activities,
            tasks: collected.tasks,
            recent_sessions: collected.recent_sessions,
        },
    };

    let llm = crate::modules::ai_config::service::load_override(state, owner_id).await?;
    let envelope: PythonProposalEnvelope = state
        .ai_client
        .post_internal_with_llm("/internal/plans/propose-adjustment", &body, llm.as_ref())
        .await?;
    let data = envelope
        .data
        .ok_or_else(|| AppError::Upstream("ai-service 未返回提案".to_string()))?;

    let context_dto = ProposalContextDto {
        period_days,
        project_id: req.project_id,
        planned_count: collected.planned_count,
        task_count: collected.task_count,
        session_count: collected.session_count,
        truncated: collected.truncated,
    };

    if data.proposals.is_empty() {
        return Ok(ProposeResult {
            items: Vec::new(),
            model: data.model,
            generated_at: now,
            context: context_dto,
        });
    }

    let mut drafts = Vec::with_capacity(data.proposals.len());
    for draft in &data.proposals {
        drafts.push(validate_draft(&state.db, owner_id, draft).await?);
    }

    let mut tx = state.db.begin().await?;
    let mut rows = Vec::with_capacity(drafts.len());
    for draft in drafts {
        let row = sqlx::query_as::<_, ProposalRow>(sqlx::AssertSqlSafe(format!(
            "INSERT INTO change_proposals \
             (owner_id, proposal_type, target_type, target_id, payload, reason, status) \
             VALUES ($1, $2, $3, $4, $5, $6, 'pending') \
             RETURNING {PROPOSAL_COLUMNS}"
        )))
        .bind(owner_id)
        .bind(draft.proposal_type.as_str())
        .bind(&draft.target_type)
        .bind(draft.target_id)
        .bind(sqlx::types::Json(&draft.payload))
        .bind(&draft.reason)
        .fetch_one(&mut *tx)
        .await?;
        rows.push(row);
    }
    tx.commit().await?;

    let generated_at = Utc::now();
    let items = rows
        .into_iter()
        .map(|row| row_to_item(row, generated_at))
        .collect::<AppResult<Vec<_>>>()?;

    Ok(ProposeResult {
        items,
        model: data.model,
        generated_at,
        context: context_dto,
    })
}

struct ValidatedDraft {
    proposal_type: ProposalType,
    target_type: String,
    target_id: Option<Uuid>,
    payload: serde_json::Value,
    reason: String,
}

async fn validate_draft(
    db: &PgPool,
    owner_id: Uuid,
    draft: &PythonProposalDraft,
) -> AppResult<ValidatedDraft> {
    let proposal_type = rules::parse_proposal_type(&draft.proposal_type)
        .map_err(|_| AppError::Upstream("ai-service 返回了未知提案类型".to_string()))?;
    if !matches!(
        proposal_type,
        ProposalType::ScheduleChange | ProposalType::RoadmapChange
    ) {
        return Err(AppError::Upstream(
            "ai-service 返回了 Phase 1 不支持的提案类型".to_string(),
        ));
    }
    let reason = payload::normalize_reason(&draft.reason)?;
    let parsed = payload::parse_for_type(proposal_type, &draft.payload)?;

    let target_type = match proposal_type {
        ProposalType::ScheduleChange => "scheduled_activity",
        _ => "learning_task",
    };
    if draft.target_type.trim() != target_type {
        return Err(AppError::Validation(format!(
            "提案 target_type 必须为 {target_type}"
        )));
    }

    match &parsed {
        ProposalPayload::Schedule(payload) => {
            if draft.target_id != Some(payload.scheduled_activity_id) {
                return Err(AppError::Validation(
                    "提案 target_id 必须等于 payload.scheduled_activity_id".to_string(),
                ));
            }
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM scheduled_activities \
                 WHERE id = $1 AND owner_id = $2)",
            )
            .bind(payload.scheduled_activity_id)
            .bind(owner_id)
            .fetch_one(db)
            .await?;
            if !exists {
                return Err(AppError::NotFound("计划活动不存在".to_string()));
            }
        }
        ProposalPayload::Roadmap(payload) => {
            if draft.target_id.is_some() {
                return Err(AppError::Validation(
                    "create_task 提案的 target_id 必须为空".to_string(),
                ));
            }
            ensure_project_owned(db, owner_id, payload.project_id).await?;
        }
    }

    Ok(ValidatedDraft {
        proposal_type,
        target_type: target_type.to_string(),
        target_id: draft.target_id,
        payload: draft.payload.clone(),
        reason,
    })
}

pub async fn create_single(
    db: &PgPool,
    owner_id: Uuid,
    draft: &PythonProposalDraft,
) -> AppResult<ProposalItem> {
    let validated = validate_draft(db, owner_id, draft).await?;
    let row = sqlx::query_as::<_, ProposalRow>(sqlx::AssertSqlSafe(format!(
        "INSERT INTO change_proposals          (owner_id, proposal_type, target_type, target_id, payload, reason, status)          VALUES ($1, $2, $3, $4, $5, $6, 'pending')          RETURNING {PROPOSAL_COLUMNS}"
    )))
    .bind(owner_id)
    .bind(validated.proposal_type.as_str())
    .bind(&validated.target_type)
    .bind(validated.target_id)
    .bind(sqlx::types::Json(&validated.payload))
    .bind(&validated.reason)
    .fetch_one(db)
    .await?;
    row_to_item(row, Utc::now())
}

pub async fn list(
    conn: &mut PgConnection,
    owner_id: Uuid,
    query: &ProposalQuery,
) -> AppResult<ProposalListData> {
    let status = query
        .status
        .as_deref()
        .map(rules::parse_status)
        .transpose()?
        .map(|value| value.as_str().to_string());
    let (limit, offset) = rules::resolve_window(query.page, query.page_size);

    let total = sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!(
        "SELECT COUNT(*)::BIGINT FROM change_proposals \
         WHERE owner_id = $1 AND ($2::text IS NULL OR status = $2) \
           AND {PROJECT_SCOPE_CONDITION}"
    )))
    .bind(owner_id)
    .bind(status.as_deref())
    .bind(query.project_id)
    .fetch_one(&mut *conn)
    .await?;

    let rows = sqlx::query_as::<_, ProposalRow>(sqlx::AssertSqlSafe(format!(
        "SELECT {PROPOSAL_COLUMNS} FROM change_proposals \
         WHERE owner_id = $1 AND ($2::text IS NULL OR status = $2) \
           AND {PROJECT_SCOPE_CONDITION} \
         ORDER BY created_at DESC, id DESC LIMIT $4 OFFSET $5"
    )))
    .bind(owner_id)
    .bind(status.as_deref())
    .bind(query.project_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(&mut *conn)
    .await?;

    let now = Utc::now();
    let items = rows
        .into_iter()
        .map(|row| row_to_item(row, now))
        .collect::<AppResult<Vec<_>>>()?;
    Ok(ProposalListData { items, total })
}

pub async fn fetch(conn: &mut PgConnection, owner_id: Uuid, id: Uuid) -> AppResult<ProposalItem> {
    let row = sqlx::query_as::<_, ProposalRow>(sqlx::AssertSqlSafe(format!(
        "SELECT {PROPOSAL_COLUMNS} FROM change_proposals WHERE id = $1 AND owner_id = $2"
    )))
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| AppError::NotFound("提案不存在".to_string()))?;

    row_to_item(row, Utc::now())
}

pub async fn accept(
    pool: &PgPool,
    owner_id: Uuid,
    id: Uuid,
    request_id: &str,
) -> AppResult<ProposalItem> {
    let now = Utc::now();
    let mut tx = pool.begin().await?;

    let row = sqlx::query_as::<_, ProposalRow>(sqlx::AssertSqlSafe(format!(
        "SELECT {PROPOSAL_COLUMNS} FROM change_proposals \
         WHERE id = $1 AND owner_id = $2 FOR UPDATE"
    )))
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("提案不存在".to_string()))?;

    let status = ProposalStatus::parse(&row.status)?;
    rules::ensure_pending(status)?;
    rules::ensure_not_expired(rules::is_expired(status, row.created_at, now))?;

    let proposal_type = ProposalType::parse(&row.proposal_type)?;
    let parsed = payload::parse_for_type(proposal_type, &row.payload.0)?;

    let applied_target_id = match parsed {
        ProposalPayload::Schedule(payload) => {
            apply::schedule(&mut tx, owner_id, id, &payload).await?;
            Some(payload.scheduled_activity_id)
        }
        ProposalPayload::Roadmap(payload) => {
            let task_id = apply::roadmap(&mut tx, owner_id, &payload).await?;
            Some(task_id)
        }
    };

    sqlx::query(
        "UPDATE change_proposals SET status = 'applied', reviewed_at = now(), \
         applied_at = now(), target_id = COALESCE($2, target_id) \
         WHERE id = $1",
    )
    .bind(id)
    .bind(applied_target_id)
    .execute(&mut *tx)
    .await?;

    audit::record(
        &mut tx,
        AuditEvent {
            actor_id: owner_id,
            action: audit::ACTION_PROPOSAL_APPLY,
            target_type: "change_proposal",
            target_id: Some(id),
            metadata: serde_json::json!({
                "proposal_type": row.proposal_type.as_str(),
                "applied_target_id": applied_target_id,
            }),
            request_id,
        },
    )
    .await?;

    tx.commit().await?;

    tracing::warn!(
        owner_id = %owner_id,
        proposal_id = %id,
        proposal_type = row.proposal_type.as_str(),
        target_id = ?applied_target_id,
        "proposal.apply"
    );

    let mut conn = pool.acquire().await?;
    fetch(&mut conn, owner_id, id).await
}

pub async fn reject(conn: &mut PgConnection, owner_id: Uuid, id: Uuid) -> AppResult<ProposalItem> {
    let status: Option<String> =
        sqlx::query_scalar("SELECT status FROM change_proposals WHERE id = $1 AND owner_id = $2")
            .bind(id)
            .bind(owner_id)
            .fetch_optional(&mut *conn)
            .await?;

    let status = status.ok_or_else(|| AppError::NotFound("提案不存在".to_string()))?;
    rules::ensure_pending(rules::parse_status(&status)?)?;

    sqlx::query(
        "UPDATE change_proposals SET status = 'rejected', reviewed_at = now() \
         WHERE id = $1 AND owner_id = $2",
    )
    .bind(id)
    .bind(owner_id)
    .execute(&mut *conn)
    .await?;

    fetch(conn, owner_id, id).await
}

async fn ensure_project_owned(db: &PgPool, owner_id: Uuid, project_id: Uuid) -> AppResult<()> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM learning_projects WHERE id = $1 AND owner_id = $2)",
    )
    .bind(project_id)
    .bind(owner_id)
    .fetch_one(db)
    .await?;
    if exists {
        Ok(())
    } else {
        Err(AppError::NotFound("项目不存在".to_string()))
    }
}

fn row_to_item(row: ProposalRow, now: DateTime<Utc>) -> AppResult<ProposalItem> {
    let proposal_type = ProposalType::parse(&row.proposal_type)?;
    let status = ProposalStatus::parse(&row.status)?;
    Ok(ProposalItem {
        id: row.id,
        proposal_type,
        target_type: row.target_type,
        target_id: row.target_id,
        payload: row.payload.0,
        reason: row.reason,
        status,
        is_expired: rules::is_expired(status, row.created_at, now),
        created_at: row.created_at,
        reviewed_at: row.reviewed_at,
        applied_at: row.applied_at,
    })
}
