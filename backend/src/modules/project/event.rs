//! M02 Phase 2：项目业务事件的写入与查询。
//!
//! 事件与业务变更必须同一事务（ADR-021 D-116）；本模块只负责 INSERT 与只读查询，
//! 业务侧在事务内调用 [`record`]。

use serde_json::Value;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::project::scheduling_dto::{
    ProjectEventItem, ProjectEventListData, ProjectEventQuery, ProjectEventRow,
};
use crate::modules::project::scheduling_rules;
use crate::shared::{AppError, AppResult, ProjectEventType};

/// 在业务事务内追加一条项目事件。
#[allow(clippy::too_many_arguments)]
pub async fn record(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    project_id: Uuid,
    event_type: ProjectEventType,
    from_value: Option<Value>,
    to_value: Option<Value>,
    reason: Option<&str>,
) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO project_events (
            owner_id, project_id, event_type, from_value, to_value, reason, actor
        ) VALUES ($1, $2, $3, $4, $5, $6, 'user')
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(event_type.as_str())
    .bind(from_value.map(sqlx::types::Json))
    .bind(to_value.map(sqlx::types::Json))
    .bind(reason)
    .execute(&mut **tx)
    .await
    .map_err(|e| AppError::Internal(format!("insert project event: {e}")))?;

    Ok(())
}

/// 项目事件时间线：只读、分页、按类型与时间区间过滤。
pub async fn list(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    query: &ProjectEventQuery,
    limit: i64,
    offset: i64,
) -> AppResult<ProjectEventListData> {
    super::service::ensure_owned(pool, owner_id, project_id).await?;

    let event_type = query
        .event_type
        .as_deref()
        .map(scheduling_rules::parse_event_type)
        .transpose()?
        .map(|value| value.as_str().to_string());

    let from = query
        .from
        .as_deref()
        .map(scheduling_rules::parse_datetime)
        .transpose()?;
    let to = query
        .to
        .as_deref()
        .map(scheduling_rules::parse_datetime)
        .transpose()?;
    if let (Some(from), Some(to)) = (from, to)
        && from > to
    {
        return Err(AppError::Validation("起始时间不能晚于结束时间".to_string()));
    }

    let rows = sqlx::query_as::<_, ProjectEventRow>(
        r#"
        SELECT id, event_type, from_value, to_value, reason, actor, occurred_at
        FROM project_events
        WHERE owner_id = $1
          AND project_id = $2
          AND ($3::text IS NULL OR event_type = $3)
          AND ($4::timestamptz IS NULL OR occurred_at >= $4)
          AND ($5::timestamptz IS NULL OR occurred_at <= $5)
        ORDER BY occurred_at DESC, id DESC
        LIMIT $6 OFFSET $7
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(&event_type)
    .bind(from)
    .bind(to)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    let total = sqlx::query_scalar::<_, i64>(
        r#"
        SELECT COUNT(*)
        FROM project_events
        WHERE owner_id = $1
          AND project_id = $2
          AND ($3::text IS NULL OR event_type = $3)
          AND ($4::timestamptz IS NULL OR occurred_at >= $4)
          AND ($5::timestamptz IS NULL OR occurred_at <= $5)
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(&event_type)
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await?;

    let items = rows
        .into_iter()
        .map(ProjectEventItem::try_from)
        .collect::<AppResult<Vec<_>>>()?;

    Ok(ProjectEventListData { items, total })
}
