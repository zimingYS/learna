//! M02 Phase 2：项目临时标记（ProjectPriorityOverride）的持久化与冲突提示。
//!
//! 冲突是软警告：创建 / 修改成功，响应带 `conflicts` 提示用户自行调整（ADR-021 D-113）。

use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::project::event;
use crate::modules::project::scheduling_dto::{
    CreatePriorityOverrideRequest, PriorityOverrideItem, PriorityOverrideListData,
    PriorityOverrideQuery, PriorityOverrideResult, PriorityOverrideRow, SchedulingConflict,
    UpdatePriorityOverrideRequest,
};
use crate::modules::project::scheduling_rules::{self, ActiveMarker, ActiveRule};
use crate::shared::{
    AppError, AppResult, PriorityMarkerType, PriorityOverrideStatus, ProjectEventType,
};

const PRIORITY_COLUMNS: &str = r#"
    id, project_id, marker_type, effective_from, effective_until, status, note, created_at, updated_at
"#;

/// 临时标记列表；读取前把已到期但仍为 active 的行追平为 expired。
pub async fn list(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    query: &PriorityOverrideQuery,
    limit: i64,
    offset: i64,
) -> AppResult<PriorityOverrideListData> {
    super::service::ensure_owned(pool, owner_id, project_id).await?;
    reconcile_expired(pool, owner_id, project_id).await?;

    let status = query
        .status
        .as_deref()
        .map(scheduling_rules::parse_override_status)
        .transpose()?;
    let status_filter = status.map(|value| value.as_str().to_string());

    let sql = format!(
        r#"
        SELECT {PRIORITY_COLUMNS}
        FROM project_priority_overrides
        WHERE owner_id = $1 AND project_id = $2
          AND ($3::text IS NULL OR status = $3)
        ORDER BY created_at DESC, id DESC
        LIMIT $4 OFFSET $5
        "#
    );

    let rows = sqlx::query_as::<_, PriorityOverrideRow>(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(project_id)
        .bind(&status_filter)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    let total = sqlx::query_scalar::<_, i64>(
        r#"
        SELECT COUNT(*)
        FROM project_priority_overrides
        WHERE owner_id = $1 AND project_id = $2
          AND ($3::text IS NULL OR status = $3)
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(&status_filter)
    .fetch_one(pool)
    .await?;

    let items = rows
        .into_iter()
        .map(PriorityOverrideItem::try_from)
        .collect::<AppResult<Vec<_>>>()?;

    let markers = load_active_markers(pool, owner_id, project_id).await?;
    let rules = load_active_rules(pool, owner_id, project_id).await?;
    let conflicts = scheduling_rules::current_conflicts(&markers, &rules);

    Ok(PriorityOverrideListData {
        items,
        total,
        conflicts,
    })
}

/// 创建临时标记：同类型 active 冲突由部分唯一索引兜底并映射为 409。
pub async fn create(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    payload: CreatePriorityOverrideRequest,
) -> AppResult<PriorityOverrideResult> {
    let marker_type = scheduling_rules::parse_marker_type(&payload.marker_type)?;
    scheduling_rules::ensure_marker_window(payload.effective_from, payload.effective_until)?;
    let note = scheduling_rules::normalize_note(payload.note.as_deref())?;

    let mut tx = pool.begin().await?;
    super::service::ensure_owned(&mut *tx, owner_id, project_id).await?;
    reconcile_expired(&mut *tx, owner_id, project_id).await?;

    let sql = format!(
        r#"
        INSERT INTO project_priority_overrides (
            owner_id, project_id, marker_type, effective_from, effective_until, status, note
        ) VALUES (
            $1, $2, $3, $4, $5,
            CASE WHEN $5::timestamptz IS NOT NULL AND $5 <= now() THEN 'expired' ELSE 'active' END,
            $6
        )
        RETURNING {PRIORITY_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, PriorityOverrideRow>(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(project_id)
        .bind(marker_type.as_str())
        .bind(payload.effective_from)
        .bind(payload.effective_until)
        .bind(&note)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| {
            if is_unique_violation(&e) {
                return AppError::Conflict("该项目已存在同类型的生效标记".to_string());
            }
            AppError::Internal(format!("insert priority override: {e}"))
        })?;

    let item = PriorityOverrideItem::try_from(row)?;
    let markers = load_active_markers(&mut *tx, owner_id, project_id).await?;
    let rules = load_active_rules(&mut *tx, owner_id, project_id).await?;
    let conflicts =
        scheduling_rules::conflicts_for_marker(marker_type, Some(item.id), &markers, &rules);

    event::record(
        &mut tx,
        owner_id,
        project_id,
        ProjectEventType::PriorityOverrideChanged,
        None,
        serde_json::to_value(&item).ok(),
        Some("创建临时标记"),
    )
    .await?;

    tx.commit().await?;

    Ok(PriorityOverrideResult { item, conflicts })
}

/// 修改临时标记的生效截止时间与备注；仅 active 可改。
pub async fn update(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    override_id: Uuid,
    payload: UpdatePriorityOverrideRequest,
) -> AppResult<PriorityOverrideResult> {
    if payload.effective_until.is_none() && payload.note.is_none() {
        return Err(AppError::Validation("没有可更新的字段".to_string()));
    }

    let mut tx = pool.begin().await?;
    super::service::ensure_owned(&mut *tx, owner_id, project_id).await?;
    reconcile_expired(&mut *tx, owner_id, project_id).await?;

    let current = fetch_for_update(&mut tx, owner_id, project_id, override_id).await?;
    let current_item = PriorityOverrideItem::try_from(current)?;
    if current_item.status != PriorityOverrideStatus::Active {
        return Err(AppError::Conflict(
            "只有生效中的临时标记可以修改".to_string(),
        ));
    }

    let next_until = match payload.effective_until {
        Some(value) => value,
        None => current_item.effective_until,
    };
    let next_note = match payload.note {
        Some(value) => scheduling_rules::normalize_note(value.as_deref())?,
        None => current_item.note.clone(),
    };
    scheduling_rules::ensure_marker_window(current_item.effective_from, next_until)?;

    let sql = format!(
        r#"
        UPDATE project_priority_overrides
        SET effective_until = $1,
            note = $2,
            status = CASE WHEN $1::timestamptz IS NOT NULL AND $1 <= now() THEN 'expired' ELSE status END,
            updated_at = now()
        WHERE id = $3 AND owner_id = $4 AND project_id = $5
        RETURNING {PRIORITY_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, PriorityOverrideRow>(sqlx::AssertSqlSafe(sql))
        .bind(next_until)
        .bind(&next_note)
        .bind(override_id)
        .bind(owner_id)
        .bind(project_id)
        .fetch_one(&mut *tx)
        .await?;

    let item = PriorityOverrideItem::try_from(row)?;
    let markers = load_active_markers(&mut *tx, owner_id, project_id).await?;
    let rules = load_active_rules(&mut *tx, owner_id, project_id).await?;
    let conflicts =
        scheduling_rules::conflicts_for_marker(item.marker_type, Some(item.id), &markers, &rules);

    event::record(
        &mut tx,
        owner_id,
        project_id,
        ProjectEventType::PriorityOverrideChanged,
        serde_json::to_value(&current_item).ok(),
        serde_json::to_value(&item).ok(),
        Some("修改临时标记"),
    )
    .await?;

    tx.commit().await?;

    Ok(PriorityOverrideResult { item, conflicts })
}

/// 取消临时标记（幂等）；历史保留，不物理删除。
pub async fn cancel(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    override_id: Uuid,
) -> AppResult<PriorityOverrideResult> {
    let mut tx = pool.begin().await?;
    super::service::ensure_owned(&mut *tx, owner_id, project_id).await?;
    reconcile_expired(&mut *tx, owner_id, project_id).await?;

    let current = fetch_for_update(&mut tx, owner_id, project_id, override_id).await?;
    let current_item = PriorityOverrideItem::try_from(current)?;

    if current_item.status == PriorityOverrideStatus::Cancelled {
        let markers = load_active_markers(&mut *tx, owner_id, project_id).await?;
        let rules = load_active_rules(&mut *tx, owner_id, project_id).await?;
        let conflicts = scheduling_rules::conflicts_for_marker(
            current_item.marker_type,
            Some(override_id),
            &markers,
            &rules,
        );
        tx.commit().await?;
        return Ok(PriorityOverrideResult {
            item: current_item,
            conflicts,
        });
    }

    let sql = format!(
        r#"
        UPDATE project_priority_overrides
        SET status = 'cancelled', updated_at = now()
        WHERE id = $1 AND owner_id = $2 AND project_id = $3
        RETURNING {PRIORITY_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, PriorityOverrideRow>(sqlx::AssertSqlSafe(sql))
        .bind(override_id)
        .bind(owner_id)
        .bind(project_id)
        .fetch_one(&mut *tx)
        .await?;
    let item = PriorityOverrideItem::try_from(row)?;

    event::record(
        &mut tx,
        owner_id,
        project_id,
        ProjectEventType::PriorityOverrideChanged,
        serde_json::to_value(&current_item).ok(),
        serde_json::to_value(&item).ok(),
        Some("取消临时标记"),
    )
    .await?;

    tx.commit().await?;

    Ok(PriorityOverrideResult {
        item,
        conflicts: Vec::new(),
    })
}

/// 到期标记实时判定 + 读时追平，避免「库里 active、API 说过期」。
pub(crate) async fn reconcile_expired<'e, E>(
    executor: E,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<()>
where
    E: sqlx::Executor<'e, Database = Postgres>,
{
    sqlx::query(
        r#"
        UPDATE project_priority_overrides
        SET status = 'expired', updated_at = now()
        WHERE owner_id = $1 AND project_id = $2
          AND status = 'active'
          AND effective_until IS NOT NULL
          AND effective_until <= now()
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub(crate) async fn load_active_markers<'e, E>(
    executor: E,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<Vec<ActiveMarker>>
where
    E: sqlx::Executor<'e, Database = Postgres>,
{
    let rows = sqlx::query_as::<_, (Uuid, String)>(
        r#"
        SELECT id, marker_type
        FROM project_priority_overrides
        WHERE owner_id = $1 AND project_id = $2 AND status = 'active'
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .fetch_all(executor)
    .await?;

    rows.into_iter()
        .map(|(id, marker_type)| {
            Ok(ActiveMarker {
                id,
                marker_type: PriorityMarkerType::parse(&marker_type)?,
            })
        })
        .collect()
}

pub(crate) async fn load_active_rules<'e, E>(
    executor: E,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<Vec<ActiveRule>>
where
    E: sqlx::Executor<'e, Database = Postgres>,
{
    let rows = sqlx::query_as::<_, (Uuid,)>(
        r#"
        SELECT id
        FROM project_commitment_rules
        WHERE owner_id = $1 AND project_id = $2 AND enabled = true
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .fetch_all(executor)
    .await?;

    Ok(rows.into_iter().map(|(id,)| ActiveRule { id }).collect())
}

async fn fetch_for_update(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    project_id: Uuid,
    override_id: Uuid,
) -> AppResult<PriorityOverrideRow> {
    let sql = format!(
        r#"
        SELECT {PRIORITY_COLUMNS}
        FROM project_priority_overrides
        WHERE id = $1 AND owner_id = $2 AND project_id = $3
        FOR UPDATE
        "#
    );

    sqlx::query_as::<_, PriorityOverrideRow>(sqlx::AssertSqlSafe(sql))
        .bind(override_id)
        .bind(owner_id)
        .bind(project_id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| AppError::NotFound("临时标记不存在".to_string()))
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    matches!(
        error,
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505")
    )
}

/// 供 commitment 模块复用：当前生效标记（读取前先追平过期状态）。
pub(crate) async fn active_markers_after_reconcile(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<Vec<ActiveMarker>> {
    reconcile_expired(pool, owner_id, project_id).await?;
    load_active_markers(pool, owner_id, project_id).await
}

/// 冲突列表的公开别名，避免 commitment 直接依赖 scheduling_rules 的细节。
pub(crate) fn conflicts_from_state(
    markers: &[ActiveMarker],
    rules: &[ActiveRule],
) -> Vec<SchedulingConflict> {
    scheduling_rules::current_conflicts(markers, rules)
}
