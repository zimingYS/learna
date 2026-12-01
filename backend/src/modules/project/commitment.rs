//! M02 Phase 2：项目投入保障规则与周期进度（派生值，不落表）。
//!
//! 周期口径（ADR-021 D-114）：Asia/Shanghai、周一为周起始、自然月；
//! `learning_days` 首期为原始学习天数（`raw_activity_days`），不是 AI 有效学习日。

use sqlx::types::chrono::Utc;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::project::event;
use crate::modules::project::priority;
use crate::modules::project::scheduling_dto::{
    CommitmentProgressItem, CommitmentRuleItem, CommitmentRuleListData, CommitmentRuleQuery,
    CommitmentRuleRow, CommitmentStatusData, CreateCommitmentRuleRequest,
    UpdateCommitmentRuleRequest,
};
use crate::modules::project::scheduling_rules::{self, ActiveRule};
use crate::shared::{AppError, AppResult, CommitmentMetricType, ProjectEventType};

const RULE_COLUMNS: &str = r#"
    id, project_id, period_type, metric_type, target_value,
    effective_from, effective_until, enabled, note, created_at, updated_at
"#;

/// 规则列表；按创建时间倒序，包含停用规则。
pub async fn list(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    query: &CommitmentRuleQuery,
    limit: i64,
    offset: i64,
) -> AppResult<CommitmentRuleListData> {
    super::service::ensure_owned(pool, owner_id, project_id).await?;

    let sql = format!(
        r#"
        SELECT {RULE_COLUMNS}
        FROM project_commitment_rules
        WHERE owner_id = $1 AND project_id = $2
          AND ($3::bool IS NULL OR enabled = $3)
        ORDER BY created_at DESC, id DESC
        LIMIT $4 OFFSET $5
        "#
    );

    let rows = sqlx::query_as::<_, CommitmentRuleRow>(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(project_id)
        .bind(query.enabled)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    let total = sqlx::query_scalar::<_, i64>(
        r#"
        SELECT COUNT(*)
        FROM project_commitment_rules
        WHERE owner_id = $1 AND project_id = $2
          AND ($3::bool IS NULL OR enabled = $3)
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(query.enabled)
    .fetch_one(pool)
    .await?;

    let items = rows
        .into_iter()
        .map(CommitmentRuleItem::try_from)
        .collect::<AppResult<Vec<_>>>()?;

    Ok(CommitmentRuleListData { items, total })
}

/// 创建投入保障规则。规则独立统计，不设唯一约束。
pub async fn create(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    payload: CreateCommitmentRuleRequest,
) -> AppResult<CommitmentRuleItem> {
    let period_type = scheduling_rules::parse_period_type(&payload.period_type)?;
    let metric_type = scheduling_rules::parse_metric_type(&payload.metric_type)?;
    scheduling_rules::ensure_commitment_target(period_type, metric_type, payload.target_value)?;
    scheduling_rules::ensure_commitment_window(payload.effective_from, payload.effective_until)?;
    let note = scheduling_rules::normalize_note(payload.note.as_deref())?;

    let mut tx = pool.begin().await?;
    super::service::ensure_owned(&mut *tx, owner_id, project_id).await?;

    let sql = format!(
        r#"
        INSERT INTO project_commitment_rules (
            owner_id, project_id, period_type, metric_type, target_value,
            effective_from, effective_until, note
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING {RULE_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, CommitmentRuleRow>(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(project_id)
        .bind(period_type.as_str())
        .bind(metric_type.as_str())
        .bind(payload.target_value)
        .bind(payload.effective_from)
        .bind(payload.effective_until)
        .bind(&note)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| AppError::Internal(format!("insert commitment rule: {e}")))?;

    let item = CommitmentRuleItem::try_from(row)?;

    event::record(
        &mut tx,
        owner_id,
        project_id,
        ProjectEventType::CommitmentRuleChanged,
        None,
        serde_json::to_value(&item).ok(),
        Some("创建投入保障规则"),
    )
    .await?;

    tx.commit().await?;

    Ok(item)
}

/// 修改规则的目标值 / 有效期 / 启停 / 备注；系统不会自动改动这些字段。
pub async fn update(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    rule_id: Uuid,
    payload: UpdateCommitmentRuleRequest,
) -> AppResult<CommitmentRuleItem> {
    if payload.target_value.is_none()
        && payload.effective_until.is_none()
        && payload.enabled.is_none()
        && payload.note.is_none()
    {
        return Err(AppError::Validation("没有可更新的字段".to_string()));
    }

    let mut tx = pool.begin().await?;
    super::service::ensure_owned(&mut *tx, owner_id, project_id).await?;

    let current = fetch_for_update(&mut tx, owner_id, project_id, rule_id).await?;
    let current_item = CommitmentRuleItem::try_from(current)?;

    let next_target = payload.target_value.unwrap_or(current_item.target_value);
    let next_until = match payload.effective_until {
        Some(value) => value,
        None => current_item.effective_until,
    };
    let next_enabled = payload.enabled.unwrap_or(current_item.enabled);
    let next_note = match payload.note {
        Some(value) => scheduling_rules::normalize_note(value.as_deref())?,
        None => current_item.note.clone(),
    };

    scheduling_rules::ensure_commitment_target(
        current_item.period_type,
        current_item.metric_type,
        next_target,
    )?;
    scheduling_rules::ensure_commitment_window(current_item.effective_from, next_until)?;

    let sql = format!(
        r#"
        UPDATE project_commitment_rules
        SET target_value = $1, effective_until = $2, enabled = $3, note = $4, updated_at = now()
        WHERE id = $5 AND owner_id = $6 AND project_id = $7
        RETURNING {RULE_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, CommitmentRuleRow>(sqlx::AssertSqlSafe(sql))
        .bind(next_target)
        .bind(next_until)
        .bind(next_enabled)
        .bind(&next_note)
        .bind(rule_id)
        .bind(owner_id)
        .bind(project_id)
        .fetch_one(&mut *tx)
        .await?;

    let item = CommitmentRuleItem::try_from(row)?;

    event::record(
        &mut tx,
        owner_id,
        project_id,
        ProjectEventType::CommitmentRuleChanged,
        serde_json::to_value(&current_item).ok(),
        serde_json::to_value(&item).ok(),
        Some("修改投入保障规则"),
    )
    .await?;

    tx.commit().await?;

    Ok(item)
}

/// 删除规则（用户显式操作）；事件保留规则快照。
pub async fn delete(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    rule_id: Uuid,
) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    super::service::ensure_owned(&mut *tx, owner_id, project_id).await?;

    let current = fetch_for_update(&mut tx, owner_id, project_id, rule_id).await?;
    let current_item = CommitmentRuleItem::try_from(current)?;

    sqlx::query(
        "DELETE FROM project_commitment_rules WHERE id = $1 AND owner_id = $2 AND project_id = $3",
    )
    .bind(rule_id)
    .bind(owner_id)
    .bind(project_id)
    .execute(&mut *tx)
    .await?;

    event::record(
        &mut tx,
        owner_id,
        project_id,
        ProjectEventType::CommitmentRuleChanged,
        serde_json::to_value(&current_item).ok(),
        None,
        Some("删除投入保障规则"),
    )
    .await?;

    tx.commit().await?;

    Ok(())
}

/// 当前周期进度：只统计当前生效（enabled + 日期范围内）的规则。
pub async fn status(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<CommitmentStatusData> {
    super::service::ensure_owned(pool, owner_id, project_id).await?;

    let today = scheduling_rules::china_today();
    let rows = sqlx::query_as::<_, CommitmentRuleRow>(
        r#"
        SELECT id, project_id, period_type, metric_type, target_value,
               effective_from, effective_until, enabled, note, created_at, updated_at
        FROM project_commitment_rules
        WHERE owner_id = $1 AND project_id = $2
          AND enabled = true
          AND effective_from <= $3
          AND (effective_until IS NULL OR effective_until >= $3)
        ORDER BY created_at DESC, id DESC
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(today)
    .fetch_all(pool)
    .await?;

    let mut items = Vec::with_capacity(rows.len());
    let mut active_rules = Vec::with_capacity(rows.len());

    for row in rows {
        let item = CommitmentRuleItem::try_from(row)?;
        let (period_start, period_end) = scheduling_rules::period_bounds(item.period_type, today);

        let (minutes, days) =
            aggregate_sessions(pool, owner_id, project_id, period_start, period_end).await?;

        let (achieved_value, metric_basis) = match item.metric_type {
            CommitmentMetricType::LearningMinutes => (minutes, "learning_minutes"),
            CommitmentMetricType::LearningDays => (days, "raw_activity_days"),
        };

        let progress = scheduling_rules::evaluate_progress(
            period_start,
            period_end,
            item.target_value,
            achieved_value,
            today,
        );

        items.push(CommitmentProgressItem {
            rule_id: item.id,
            period_type: item.period_type,
            metric_type: item.metric_type,
            target_value: item.target_value,
            achieved_value,
            remaining_value: (i64::from(item.target_value) - achieved_value).max(0),
            period_start,
            period_end,
            elapsed_days: progress.elapsed_days,
            total_days: progress.total_days,
            metric_basis,
            risk: progress.risk,
        });
        active_rules.push(ActiveRule { id: item.id });
    }

    let markers = priority::active_markers_after_reconcile(pool, owner_id, project_id).await?;
    let conflicts = priority::conflicts_from_state(&markers, &active_rules);

    Ok(CommitmentStatusData {
        items,
        conflicts,
        computed_at: Utc::now(),
    })
}

/// 只统计主要项目（关联项目不重复计时），并排除软删记录。
async fn aggregate_sessions(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    period_start: chrono::NaiveDate,
    period_end: chrono::NaiveDate,
) -> AppResult<(i64, i64)> {
    sqlx::query_as::<_, (i64, i64)>(
        r#"
        SELECT
            COALESCE(SUM(duration_minutes), 0)::bigint AS minutes,
            COUNT(DISTINCT (started_at AT TIME ZONE 'Asia/Shanghai')::date)::bigint AS days
        FROM learning_sessions
        WHERE owner_id = $1
          AND primary_project_id = $2
          AND deleted_at IS NULL
          AND started_at >= ($3::date::timestamp AT TIME ZONE 'Asia/Shanghai')
          AND started_at < (($4::date + 1)::timestamp AT TIME ZONE 'Asia/Shanghai')
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(period_start)
    .bind(period_end)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::Internal(format!("aggregate commitment sessions: {e}")))
}

async fn fetch_for_update(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    project_id: Uuid,
    rule_id: Uuid,
) -> AppResult<CommitmentRuleRow> {
    let sql = format!(
        r#"
        SELECT {RULE_COLUMNS}
        FROM project_commitment_rules
        WHERE id = $1 AND owner_id = $2 AND project_id = $3
        FOR UPDATE
        "#
    );

    sqlx::query_as::<_, CommitmentRuleRow>(sqlx::AssertSqlSafe(sql))
        .bind(rule_id)
        .bind(owner_id)
        .bind(project_id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| AppError::NotFound("投入保障规则不存在".to_string()))
}
