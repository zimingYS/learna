//! 复习域服务层：队列 CRUD、提交复习（单事务 + 行锁）、暂停/恢复/归档。

use chrono::{Duration, Utc};
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::dto::{
    AcceptProposalRequest, CreateReviewItemRequest, RescheduleHistoryDto, RescheduleRequest,
    ReviewItemDto, ReviewItemListData, ReviewItemQuery, ReviewItemRow, ReviewPolicyDto,
    ReviewRecordDto, ReviewRecordListData, SubmitReviewRequest, UpsertPolicyRequest,
};
use super::scheduler::{self, SchedulerState};
use crate::shared::enums::{
    ContentType, RescheduleOperationSource, ReviewItemStatus, ReviewPerformance,
    ReviewPolicyScopeType, ReviewScopeType, ReviewType,
};
use crate::shared::error::{AppError, AppResult};

const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 100;
const ROW_COLUMNS: &str = "id, owner_id, project_content_id, content_id, scope_type, review_type, \
    status, next_review_at, interval_seconds, ease_factor::float8 AS ease_factor, \
    algorithm_version, auto_review_enabled, repetition_count, created_at, updated_at";

// ==================== 列表查询 ====================

pub async fn list(
    conn: &mut PgConnection,
    owner_id: Uuid,
    query: &ReviewItemQuery,
) -> AppResult<ReviewItemListData> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query
        .page_size
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let offset = (page - 1) * page_size;

    let now = Utc::now();
    // 与报表一致采用 Asia/Shanghai（中国无夏令时，固定 +8）的“今天”边界，
    // 避免服务端 UTC 日界与前端展示的本地日界错开。
    let shanghai_offset = Duration::hours(8);
    let end_of_today = ((now + shanghai_offset)
        .date_naive()
        .and_hms_opt(23, 59, 59)
        .unwrap()
        - shanghai_offset)
        .and_utc();

    let mut conditions = vec!["ri.owner_id = $1".to_string()];
    let mut binds: Vec<String> = vec![];

    match query.due.as_deref() {
        Some("today") => {
            conditions.push(
                "ri.next_review_at IS NOT NULL AND ri.next_review_at <= $2::timestamptz".into(),
            );
            binds.push(end_of_today.to_rfc3339());
            conditions.push("ri.status = 'active'".into());
        }
        Some("overdue") => {
            conditions.push(
                "ri.next_review_at IS NOT NULL AND ri.next_review_at < $2::timestamptz".into(),
            );
            binds.push(now.to_rfc3339());
            conditions.push("ri.status = 'active'".into());
        }
        Some("upcoming") => {
            conditions.push(
                "ri.next_review_at IS NOT NULL AND ri.next_review_at > $2::timestamptz".into(),
            );
            binds.push(end_of_today.to_rfc3339());
            conditions.push("ri.status = 'active'".into());
        }
        _ => {}
    }

    if let Some(status) = &query.status
        && query.due.is_none()
    {
        conditions.push(format!("ri.status = '{}'", status.as_str()));
    }

    if let Some(project_id) = query.project_id {
        let parameter = binds.len() + 2;
        conditions.push(format!(
            "ri.project_content_id IN (SELECT id FROM project_contents WHERE project_id = ${parameter}::uuid)"
        ));
        binds.push(project_id.to_string());
    }

    if let Some(content_type) = query.content_type {
        conditions.push(format!("lc.content_type = '{}'", content_type.as_str()));
    }

    let where_clause = conditions.join(" AND ");

    let count_sql = format!(
        "SELECT COUNT(*) FROM review_items ri \
         JOIN learning_contents lc ON lc.id = ri.content_id \
         WHERE {where_clause}"
    );
    let mut count_q = sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(count_sql)).bind(owner_id);
    for b in &binds {
        count_q = count_q.bind(b.as_str());
    }
    let total: i64 = count_q.fetch_one(&mut *conn).await?;

    let list_sql = format!(
        "SELECT ri.{cols}, lc.title AS content_title, lc.content_type AS content_type_str, \
         (SELECT COUNT(*) FROM review_records rr WHERE rr.review_item_id = ri.id) AS record_count \
         FROM review_items ri \
         JOIN learning_contents lc ON lc.id = ri.content_id \
         WHERE {where_clause} \
         ORDER BY ri.next_review_at ASC NULLS LAST, ri.created_at DESC \
         LIMIT {page_size} OFFSET {offset}",
        cols = ROW_COLUMNS.replace(", ", ", ri."),
    );
    let mut list_q = sqlx::query(sqlx::AssertSqlSafe(list_sql)).bind(owner_id);
    for b in &binds {
        list_q = list_q.bind(b.as_str());
    }
    let rows = list_q.fetch_all(&mut *conn).await?;

    let items = rows.iter().map(row_to_item_dto).collect();
    Ok(ReviewItemListData { items, total })
}

pub async fn fetch(conn: &mut PgConnection, owner_id: Uuid, id: Uuid) -> AppResult<ReviewItemDto> {
    let sql = format!(
        "SELECT ri.{cols}, lc.title AS content_title, lc.content_type AS content_type_str, \
         (SELECT COUNT(*) FROM review_records rr WHERE rr.review_item_id = ri.id) AS record_count \
         FROM review_items ri \
         JOIN learning_contents lc ON lc.id = ri.content_id \
         WHERE ri.id = $1 AND ri.owner_id = $2",
        cols = ROW_COLUMNS.replace(", ", ", ri."),
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(owner_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| AppError::NotFound("复习队列项不存在".to_string()))?;

    Ok(row_to_item_dto(&row))
}

// ==================== 创建队列项 ====================

pub async fn create(
    conn: &mut PgConnection,
    owner_id: Uuid,
    req: &CreateReviewItemRequest,
) -> AppResult<ReviewItemDto> {
    let review_type = req.review_type.unwrap_or(ReviewType::SpacedRepetition);

    let (scope_type, project_content_id, content_id) = if let Some(pc_id) = req.project_content_id {
        let pc_row =
            sqlx::query(
                "SELECT pc.content_id FROM project_contents pc                  JOIN learning_projects p ON p.id = pc.project_id                  WHERE pc.id = $1 AND p.owner_id = $2",
            )
            .bind(pc_id)
            .bind(owner_id)
                .fetch_optional(&mut *conn)
                .await?
                .ok_or_else(|| AppError::NotFound("项目内容关联不存在".to_string()))?;

        let content_id: Uuid = pc_row.get("content_id");
        (ReviewScopeType::ProjectContent, Some(pc_id), content_id)
    } else if let Some(c_id) = req.content_id {
        let exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM learning_contents WHERE id = $1 AND owner_id = $2)",
        )
        .bind(c_id)
        .bind(owner_id)
        .fetch_one(&mut *conn)
        .await?;

        if !exists {
            return Err(AppError::NotFound("学习内容不存在".to_string()));
        }
        (ReviewScopeType::PersonalContent, None, c_id)
    } else {
        return Err(AppError::Validation(
            "project_content_id 或 content_id 必须提供一个".to_string(),
        ));
    };

    let dup = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM review_items \
         WHERE owner_id = $1 AND scope_type = $2 \
         AND COALESCE(project_content_id, '00000000-0000-0000-0000-000000000000'::uuid) \
             = COALESCE($3, '00000000-0000-0000-0000-000000000000'::uuid) \
         AND content_id = $4 AND review_type = $5 \
         AND status IN ('active', 'paused'))",
    )
    .bind(owner_id)
    .bind(scope_type.as_str())
    .bind(project_content_id)
    .bind(content_id)
    .bind(review_type.as_str())
    .fetch_one(&mut *conn)
    .await?;

    if dup {
        return Err(AppError::Conflict(
            "同一内容同类型已有有效复习队列项".to_string(),
        ));
    }

    let init = scheduler::initial_state();
    let next_review_at = Utc::now() + Duration::seconds(86_400);

    let row = sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO review_items \
         (owner_id, project_content_id, content_id, scope_type, review_type, status, \
          next_review_at, interval_seconds, ease_factor, algorithm_version, repetition_count) \
         VALUES ($1, $2, $3, $4, $5, 'active', $6, $7, CAST($8 AS NUMERIC), $9, $10) \
         RETURNING {ROW_COLUMNS}"
    )))
    .bind(owner_id)
    .bind(project_content_id)
    .bind(content_id)
    .bind(scope_type.as_str())
    .bind(review_type.as_str())
    .bind(next_review_at)
    .bind(init.interval_seconds)
    .bind(init.ease_factor)
    .bind(scheduler::ALGORITHM_VERSION)
    .bind(init.repetition_count)
    .fetch_one(&mut *conn)
    .await?;

    let new_id: Uuid = row.get("id");
    fetch(conn, owner_id, new_id).await
}

// ==================== 提交复习（单事务 + 行锁） ====================

pub async fn submit(
    pool: &sqlx::PgPool,
    owner_id: Uuid,
    item_id: Uuid,
    req: &SubmitReviewRequest,
) -> AppResult<ReviewRecordDto> {
    let mut tx = pool.begin().await?;

    let item_row = sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT {ROW_COLUMNS} FROM review_items WHERE id = $1 AND owner_id = $2 FOR UPDATE"
    )))
    .bind(item_id)
    .bind(owner_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("复习队列项不存在".to_string()))?;

    let item = row_to_item(&item_row);
    let status = ReviewItemStatus::parse(&item.status)?;

    if status == ReviewItemStatus::Disabled {
        return Err(AppError::Conflict(
            "已归档的复习队列项不能提交复习".to_string(),
        ));
    }

    if let Some(sid) = req.learning_session_id {
        let ok = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM learning_sessions WHERE id = $1 AND owner_id = $2 AND deleted_at IS NULL)",
        )
        .bind(sid)
        .bind(owner_id)
        .fetch_one(&mut *tx)
        .await?;

        if !ok {
            return Err(AppError::Validation(
                "learning_session_id 不存在或不属于当前用户".to_string(),
            ));
        }
    }

    let current = SchedulerState {
        repetition_count: item.repetition_count,
        ease_factor: item.ease_factor.unwrap_or(2.5),
        interval_seconds: item.interval_seconds,
    };
    let output = scheduler::next(&current, req.performance);
    let now = Utc::now();
    let next_review_at = now + Duration::seconds(output.next_interval_seconds);

    let feedback = req
        .user_feedback
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let snapshot = serde_json::json!({
        "algorithm_version": scheduler::ALGORITHM_VERSION,
        "input_state": {
            "repetition_count": current.repetition_count,
            "ease_factor": current.ease_factor,
            "interval_seconds": current.interval_seconds,
        },
        "feedback": req.performance.as_str(),
        "output_state": {
            "repetition_count": output.new_state.repetition_count,
            "ease_factor": output.new_state.ease_factor,
            "interval_seconds": output.new_state.interval_seconds,
        },
        "next_interval_seconds": output.next_interval_seconds,
    });

    let record_row = sqlx::query(
        "INSERT INTO review_records \
         (review_item_id, learning_session_id, reviewed_at, performance, user_feedback, \
          error_count, duration_minutes, scheduler_snapshot) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
         RETURNING id, review_item_id, learning_session_id, reviewed_at, performance, \
         user_feedback, error_count, duration_minutes, resulting_level, scheduler_snapshot, created_at",
    )
    .bind(item_id)
    .bind(req.learning_session_id)
    .bind(now)
    .bind(req.performance.as_str())
    .bind(feedback)
    .bind(req.error_count)
    .bind(req.duration_minutes)
    .bind(&snapshot)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE review_items SET \
         next_review_at = $1, interval_seconds = $2, ease_factor = CAST($3 AS NUMERIC), \
         repetition_count = $4, updated_at = now() \
         WHERE id = $5",
    )
    .bind(next_review_at)
    .bind(output.new_state.interval_seconds)
    .bind(output.new_state.ease_factor)
    .bind(output.new_state.repetition_count)
    .bind(item_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(row_to_record_dto(&record_row))
}

// ==================== 暂停 / 恢复 / 归档 ====================

pub async fn pause(conn: &mut PgConnection, owner_id: Uuid, id: Uuid) -> AppResult<ReviewItemDto> {
    let row = sqlx::query(
        "UPDATE review_items SET status = 'paused', auto_review_enabled = false, updated_at = now() \
         WHERE id = $1 AND owner_id = $2 AND status = 'active' RETURNING id",
    )
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&mut *conn)
    .await?;

    if row.is_none() {
        return Err(AppError::Conflict(
            "只能暂停 active 状态的复习队列项".to_string(),
        ));
    }

    fetch(conn, owner_id, id).await
}

pub async fn resume(conn: &mut PgConnection, owner_id: Uuid, id: Uuid) -> AppResult<ReviewItemDto> {
    let item_row = sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT {ROW_COLUMNS} FROM review_items WHERE id = $1 AND owner_id = $2"
    )))
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| AppError::NotFound("复习队列项不存在".to_string()))?;

    let item = row_to_item(&item_row);
    let status = ReviewItemStatus::parse(&item.status)?;

    if status != ReviewItemStatus::Paused {
        return Err(AppError::Conflict(
            "只能恢复 paused 状态的复习队列项".to_string(),
        ));
    }

    let next_review_at = Utc::now() + Duration::seconds(item.interval_seconds.max(86_400));

    sqlx::query(
        "UPDATE review_items SET status = 'active', auto_review_enabled = true, \
         next_review_at = $1, updated_at = now() \
         WHERE id = $2 AND owner_id = $3",
    )
    .bind(next_review_at)
    .bind(id)
    .bind(owner_id)
    .execute(&mut *conn)
    .await?;

    fetch(conn, owner_id, id).await
}

pub async fn archive(
    conn: &mut PgConnection,
    owner_id: Uuid,
    id: Uuid,
) -> AppResult<ReviewItemDto> {
    let row = sqlx::query(
        "UPDATE review_items SET status = 'disabled', auto_review_enabled = false, updated_at = now() \
         WHERE id = $1 AND owner_id = $2 AND status IN ('active', 'paused', 'completed') \
         RETURNING id",
    )
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&mut *conn)
    .await?;

    if row.is_none() {
        return Err(AppError::NotFound("复习队列项不存在".to_string()));
    }

    fetch(conn, owner_id, id).await
}

// ==================== 复习历史 ====================

pub async fn list_records(
    conn: &mut PgConnection,
    owner_id: Uuid,
    item_id: Uuid,
    page: i64,
    page_size: i64,
) -> AppResult<ReviewRecordListData> {
    let exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM review_items WHERE id = $1 AND owner_id = $2)",
    )
    .bind(item_id)
    .bind(owner_id)
    .fetch_one(&mut *conn)
    .await?;

    if !exists {
        return Err(AppError::NotFound("复习队列项不存在".to_string()));
    }

    let page = page.max(1);
    let page_size = page_size.clamp(1, MAX_PAGE_SIZE);
    let offset = (page - 1) * page_size;

    let total: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM review_records WHERE review_item_id = $1")
            .bind(item_id)
            .fetch_one(&mut *conn)
            .await?;

    let rows = sqlx::query(
        "SELECT id, review_item_id, learning_session_id, reviewed_at, performance, \
         user_feedback, error_count, duration_minutes, resulting_level, scheduler_snapshot, created_at \
         FROM review_records WHERE review_item_id = $1 \
         ORDER BY reviewed_at DESC, id DESC LIMIT $2 OFFSET $3",
    )
    .bind(item_id)
    .bind(page_size)
    .bind(offset)
    .fetch_all(&mut *conn)
    .await?;

    let items = rows.iter().map(row_to_record_dto).collect();
    Ok(ReviewRecordListData { items, total })
}

// ==================== 内部转换 ====================

fn row_to_item(row: &sqlx::postgres::PgRow) -> ReviewItemRow {
    ReviewItemRow {
        id: row.get("id"),
        owner_id: row.get("owner_id"),
        project_content_id: row.get("project_content_id"),
        content_id: row.get("content_id"),
        scope_type: row.get("scope_type"),
        review_type: row.get("review_type"),
        status: row.get("status"),
        next_review_at: row.get("next_review_at"),
        interval_seconds: row.get("interval_seconds"),
        ease_factor: row.get("ease_factor"),
        algorithm_version: row.get("algorithm_version"),
        auto_review_enabled: row.get("auto_review_enabled"),
        repetition_count: row.get("repetition_count"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

fn row_to_item_dto(row: &sqlx::postgres::PgRow) -> ReviewItemDto {
    let content_type_str: Option<String> = row.try_get("content_type_str").ok().flatten();
    let record_count: i64 = row.try_get("record_count").unwrap_or(0);

    ReviewItemDto {
        id: row.get("id"),
        project_content_id: row.get("project_content_id"),
        content_id: row.get("content_id"),
        content_title: row.get("content_title"),
        content_type: content_type_str.and_then(|s| ContentType::parse(&s).ok()),
        scope_type: ReviewScopeType::parse(&row.get::<String, _>("scope_type"))
            .unwrap_or(ReviewScopeType::PersonalContent),
        review_type: ReviewType::parse(&row.get::<String, _>("review_type"))
            .unwrap_or(ReviewType::Manual),
        status: ReviewItemStatus::parse(&row.get::<String, _>("status"))
            .unwrap_or(ReviewItemStatus::Active),
        next_review_at: row.get("next_review_at"),
        interval_seconds: row.get("interval_seconds"),
        ease_factor: row.get("ease_factor"),
        algorithm_version: row.get("algorithm_version"),
        auto_review_enabled: row.get("auto_review_enabled"),
        repetition_count: row.get("repetition_count"),
        record_count,
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

fn row_to_record_dto(row: &sqlx::postgres::PgRow) -> ReviewRecordDto {
    ReviewRecordDto {
        id: row.get("id"),
        review_item_id: row.get("review_item_id"),
        learning_session_id: row.get("learning_session_id"),
        reviewed_at: row.get("reviewed_at"),
        performance: ReviewPerformance::parse(&row.get::<String, _>("performance"))
            .unwrap_or(ReviewPerformance::Good),
        user_feedback: row.get("user_feedback"),
        error_count: row.get("error_count"),
        duration_minutes: row.get("duration_minutes"),
        resulting_level: row.get("resulting_level"),
        scheduler_snapshot: row.get("scheduler_snapshot"),
    }
}

// ==================== Phase 2: 策略管理 ====================

/// 查询用户的所有复习策略。
pub async fn list_policies(
    conn: &mut PgConnection,
    owner_id: Uuid,
) -> AppResult<Vec<ReviewPolicyDto>> {
    let rows = sqlx::query(
        "SELECT id, scope_type, project_id, content_id, content_type, enabled, \
         algorithm_type, policy_config, created_at, updated_at \
         FROM review_policies WHERE owner_id = $1 \
         ORDER BY scope_type, created_at",
    )
    .bind(owner_id)
    .fetch_all(&mut *conn)
    .await?;

    Ok(rows.iter().map(row_to_policy_dto).collect())
}

/// 创建或更新策略（upsert：同作用域只允许一条）。
pub async fn upsert_policy(
    conn: &mut PgConnection,
    owner_id: Uuid,
    req: &UpsertPolicyRequest,
) -> AppResult<ReviewPolicyDto> {
    // 校验作用域一致性
    match req.scope_type {
        ReviewPolicyScopeType::Global => {
            if req.project_id.is_some() || req.content_id.is_some() {
                return Err(AppError::Validation(
                    "global 作用域不能指定 project_id 或 content_id".to_string(),
                ));
            }
        }
        ReviewPolicyScopeType::Project => {
            if req.project_id.is_none() || req.content_id.is_some() {
                return Err(AppError::Validation(
                    "project 作用域必须指定 project_id 且不能指定 content_id".to_string(),
                ));
            }
            // 校验项目归属
            let ok = sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS(SELECT 1 FROM learning_projects WHERE id = $1 AND owner_id = $2)",
            )
            .bind(req.project_id.unwrap())
            .bind(owner_id)
            .fetch_one(&mut *conn)
            .await?;
            if !ok {
                return Err(AppError::NotFound("项目不存在".to_string()));
            }
        }
        ReviewPolicyScopeType::Content => {
            if req.content_id.is_none() || req.project_id.is_some() {
                return Err(AppError::Validation(
                    "content 作用域必须指定 content_id 且不能指定 project_id".to_string(),
                ));
            }
            let ok = sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS(SELECT 1 FROM learning_contents WHERE id = $1 AND owner_id = $2)",
            )
            .bind(req.content_id.unwrap())
            .bind(owner_id)
            .fetch_one(&mut *conn)
            .await?;
            if !ok {
                return Err(AppError::NotFound("学习内容不存在".to_string()));
            }
        }
    }

    let row = sqlx::query(
        "INSERT INTO review_policies \
         (owner_id, scope_type, project_id, content_id, content_type, enabled, algorithm_type, policy_config) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
         ON CONFLICT DO NOTHING \
         RETURNING id, scope_type, project_id, content_id, content_type, enabled, \
         algorithm_type, policy_config, created_at, updated_at",
    )
    .bind(owner_id)
    .bind(req.scope_type.as_str())
    .bind(req.project_id)
    .bind(req.content_id)
    .bind(req.content_type.map(|c| c.as_str().to_string()))
    .bind(req.enabled.unwrap_or(true))
    .bind(req.algorithm_type.as_deref().unwrap_or("sm2-lite-v1"))
    .bind(req.policy_config.as_ref().unwrap_or(&serde_json::json!({})))
    .fetch_optional(&mut *conn)
    .await?;

    if let Some(row) = row {
        return Ok(row_to_policy_dto(&row));
    }

    // 已存在 → 更新
    let row = sqlx::query(
        "UPDATE review_policies SET \
         enabled = COALESCE($1, enabled), \
         algorithm_type = COALESCE($2, algorithm_type), \
         policy_config = COALESCE($3, policy_config), \
         content_type = COALESCE($4, content_type), \
         updated_at = now() \
         WHERE owner_id = $5 AND scope_type = $6 \
         AND COALESCE(project_id, '00000000-0000-0000-0000-000000000000'::uuid) \
             = COALESCE($7, '00000000-0000-0000-0000-000000000000'::uuid) \
         AND COALESCE(content_id, '00000000-0000-0000-0000-000000000000'::uuid) \
             = COALESCE($8, '00000000-0000-0000-0000-000000000000'::uuid) \
         RETURNING id, scope_type, project_id, content_id, content_type, enabled, \
         algorithm_type, policy_config, created_at, updated_at",
    )
    .bind(req.enabled)
    .bind(req.algorithm_type.as_deref())
    .bind(req.policy_config.as_ref())
    .bind(req.content_type.map(|c| c.as_str().to_string()))
    .bind(owner_id)
    .bind(req.scope_type.as_str())
    .bind(req.project_id)
    .bind(req.content_id)
    .fetch_one(&mut *conn)
    .await?;

    Ok(row_to_policy_dto(&row))
}

// ==================== Phase 2: 延期管理 ====================

/// 手动延期：用户指定新日期，写延期历史 + 更新 next_review_at（单事务）。
pub async fn reschedule(
    pool: &sqlx::PgPool,
    owner_id: Uuid,
    item_id: Uuid,
    req: &RescheduleRequest,
) -> AppResult<ReviewItemDto> {
    let mut tx = pool.begin().await?;

    let item_row = sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT {ROW_COLUMNS} FROM review_items WHERE id = $1 AND owner_id = $2 FOR UPDATE"
    )))
    .bind(item_id)
    .bind(owner_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("复习队列项不存在".to_string()))?;

    let original_next: Option<chrono::DateTime<Utc>> = item_row.get("next_review_at");
    let original = original_next
        .ok_or_else(|| AppError::Validation("该队列项尚未设置下次复习日期".to_string()))?;

    // 写延期历史
    sqlx::query(
        "INSERT INTO review_reschedule_histories \
         (review_item_id, original_next_review_at, confirmed_next_review_at, postpone_reason, operation_source) \
         VALUES ($1, $2, $3, $4, 'user')",
    )
    .bind(item_id)
    .bind(original)
    .bind(req.new_next_review_at)
    .bind(req.reason.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .execute(&mut *tx)
    .await?;

    // 更新 next_review_at
    sqlx::query("UPDATE review_items SET next_review_at = $1, updated_at = now() WHERE id = $2")
        .bind(req.new_next_review_at)
        .bind(item_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    let mut conn = pool.acquire().await.expect("db");
    fetch(&mut conn, owner_id, item_id).await
}

/// 接受系统重排建议：写延期历史 + 更新 next_review_at（单事务）。
pub async fn accept_proposal(
    pool: &sqlx::PgPool,
    owner_id: Uuid,
    item_id: Uuid,
    req: &AcceptProposalRequest,
) -> AppResult<ReviewItemDto> {
    let mut tx = pool.begin().await?;

    let item_row = sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT {ROW_COLUMNS} FROM review_items WHERE id = $1 AND owner_id = $2 FOR UPDATE"
    )))
    .bind(item_id)
    .bind(owner_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("复习队列项不存在".to_string()))?;

    let original_next: Option<chrono::DateTime<Utc>> = item_row.get("next_review_at");
    let original = original_next
        .ok_or_else(|| AppError::Validation("该队列项尚未设置下次复习日期".to_string()))?;

    sqlx::query(
        "INSERT INTO review_reschedule_histories \
         (review_item_id, original_next_review_at, suggested_next_review_at, confirmed_next_review_at, postpone_reason, operation_source) \
         VALUES ($1, $2, $3, $3, $4, 'user')",
    )
    .bind(item_id)
    .bind(original)
    .bind(req.suggested_next_review_at)
    .bind(req.reason.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .execute(&mut *tx)
    .await?;

    sqlx::query("UPDATE review_items SET next_review_at = $1, updated_at = now() WHERE id = $2")
        .bind(req.suggested_next_review_at)
        .bind(item_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    let mut conn = pool.acquire().await.expect("db");
    fetch(&mut conn, owner_id, item_id).await
}

/// 查询延期历史。
pub async fn list_reschedule_history(
    conn: &mut PgConnection,
    owner_id: Uuid,
    item_id: Uuid,
) -> AppResult<Vec<RescheduleHistoryDto>> {
    // 校验归属
    let exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM review_items WHERE id = $1 AND owner_id = $2)",
    )
    .bind(item_id)
    .bind(owner_id)
    .fetch_one(&mut *conn)
    .await?;

    if !exists {
        return Err(AppError::NotFound("复习队列项不存在".to_string()));
    }

    let rows = sqlx::query(
        "SELECT id, review_item_id, original_next_review_at, suggested_next_review_at, \
         confirmed_next_review_at, postpone_reason, operation_source, created_at \
         FROM review_reschedule_histories WHERE review_item_id = $1 \
         ORDER BY created_at DESC",
    )
    .bind(item_id)
    .fetch_all(&mut *conn)
    .await?;

    Ok(rows.iter().map(row_to_reschedule_dto).collect())
}

// ==================== Phase 2 内部转换 ====================

fn row_to_policy_dto(row: &sqlx::postgres::PgRow) -> ReviewPolicyDto {
    let content_type_str: Option<String> = row.get("content_type");
    ReviewPolicyDto {
        id: row.get("id"),
        scope_type: ReviewPolicyScopeType::parse(&row.get::<String, _>("scope_type"))
            .unwrap_or(ReviewPolicyScopeType::Global),
        project_id: row.get("project_id"),
        content_id: row.get("content_id"),
        content_type: content_type_str.and_then(|s| ContentType::parse(&s).ok()),
        enabled: row.get("enabled"),
        algorithm_type: row.get("algorithm_type"),
        policy_config: row.get("policy_config"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

fn row_to_reschedule_dto(row: &sqlx::postgres::PgRow) -> RescheduleHistoryDto {
    RescheduleHistoryDto {
        id: row.get("id"),
        review_item_id: row.get("review_item_id"),
        original_next_review_at: row.get("original_next_review_at"),
        suggested_next_review_at: row.get("suggested_next_review_at"),
        confirmed_next_review_at: row.get("confirmed_next_review_at"),
        postpone_reason: row.get("postpone_reason"),
        operation_source: RescheduleOperationSource::parse(
            &row.get::<String, _>("operation_source"),
        )
        .unwrap_or(RescheduleOperationSource::User),
        created_at: row.get("created_at"),
    }
}

// ==================== Phase 3: 共享 ====================

/// 共享复习证据到另一个项目内容。默认 `evidence_only`，不改目标项目复习状态。
pub async fn share(
    conn: &mut PgConnection,
    owner_id: Uuid,
    req: &super::dto::ShareReviewRequest,
) -> AppResult<super::dto::ReviewShareDto> {
    // 校验来源复习记录归属
    let record_ok = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM review_records rr \
         JOIN review_items ri ON ri.id = rr.review_item_id \
         WHERE rr.id = $1 AND ri.owner_id = $2)",
    )
    .bind(req.source_review_record_id)
    .bind(owner_id)
    .fetch_one(&mut *conn)
    .await?;

    if !record_ok {
        return Err(AppError::NotFound("复习记录不存在".to_string()));
    }

    // 校验目标 project_content 归属
    let target_ok = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM project_contents WHERE id = $1 AND owner_id = $2)",
    )
    .bind(req.target_project_content_id)
    .bind(owner_id)
    .fetch_one(&mut *conn)
    .await?;

    if !target_ok {
        return Err(AppError::NotFound("目标项目内容关联不存在".to_string()));
    }

    let share_type = req.share_type.as_deref().unwrap_or("evidence_only");
    if !matches!(share_type, "evidence_only" | "propose_schedule_update") {
        return Err(AppError::Validation(
            "share_type 必须是 evidence_only 或 propose_schedule_update".to_string(),
        ));
    }

    let row = sqlx::query(
        "INSERT INTO review_shares \
         (source_review_record_id, target_project_content_id, share_type) \
         VALUES ($1, $2, $3) \
         RETURNING id, source_review_record_id, target_project_content_id, \
         share_type, created_at, accepted_at",
    )
    .bind(req.source_review_record_id)
    .bind(req.target_project_content_id)
    .bind(share_type)
    .fetch_one(&mut *conn)
    .await?;

    Ok(super::dto::ReviewShareDto {
        id: row.get("id"),
        source_review_record_id: row.get("source_review_record_id"),
        target_project_content_id: row.get("target_project_content_id"),
        share_type: row.get("share_type"),
        created_at: row.get("created_at"),
        accepted_at: row.get("accepted_at"),
    })
}

/// 查询目标项目内容收到的共享记录。
pub async fn list_shares(
    conn: &mut PgConnection,
    owner_id: Uuid,
    target_project_content_id: Uuid,
) -> AppResult<Vec<super::dto::ReviewShareDto>> {
    // 校验目标归属
    let ok = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM project_contents WHERE id = $1 AND owner_id = $2)",
    )
    .bind(target_project_content_id)
    .bind(owner_id)
    .fetch_one(&mut *conn)
    .await?;

    if !ok {
        return Err(AppError::NotFound("目标项目内容关联不存在".to_string()));
    }

    let rows = sqlx::query(
        "SELECT id, source_review_record_id, target_project_content_id, \
         share_type, created_at, accepted_at \
         FROM review_shares WHERE target_project_content_id = $1 \
         ORDER BY created_at DESC",
    )
    .bind(target_project_content_id)
    .fetch_all(&mut *conn)
    .await?;

    Ok(rows
        .iter()
        .map(|row| super::dto::ReviewShareDto {
            id: row.get("id"),
            source_review_record_id: row.get("source_review_record_id"),
            target_project_content_id: row.get("target_project_content_id"),
            share_type: row.get("share_type"),
            created_at: row.get("created_at"),
            accepted_at: row.get("accepted_at"),
        })
        .collect())
}
