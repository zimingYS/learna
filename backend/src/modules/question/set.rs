//! M08 Phase 2：题组（有序试卷）的 CRUD 与成员整体替换。
//!
//! 归属校验写进 SQL；`set_type` 只允许手动创建 `manual`——`wrong_book` 是
//! 错题动态视图，不落 `question_set_items`（ADR-013 D-54）。

use std::collections::HashSet;

use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::set_dto::{
    CreateQuestionSetRequest, QuestionSetDetailDto, QuestionSetItemDto, QuestionSetItemRow,
    QuestionSetListData, QuestionSetQuery, QuestionSetRow, QuestionSetSummaryDto,
    QuestionSetSummaryRow, ReplaceQuestionSetItemsRequest, UpdateQuestionSetRequest,
};
use crate::shared::enums::{QuestionSetType, QuestionType};
use crate::shared::{AppError, AppResult};

pub const DEFAULT_PAGE_SIZE: i64 = 10;
pub const MAX_PAGE_SIZE: i64 = 100;
pub const MAX_TITLE_CHARS: usize = 160;
pub const MAX_DESCRIPTION_CHARS: usize = 5000;
pub const MAX_ITEMS: usize = 200;

const SET_COLUMNS: &str = "id, project_id, title, description, set_type, created_at, updated_at";

/// 题组列表：只读摘要，`item_count` 一次聚合，不做 N+1。
pub async fn list(
    conn: &mut PgConnection,
    owner_id: Uuid,
    query: &QuestionSetQuery,
) -> AppResult<QuestionSetListData> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query
        .page_size
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let offset = (page - 1) * page_size;

    let set_type = query
        .set_type
        .as_deref()
        .map(parse_set_type)
        .transpose()?
        .map(|value| value.as_str().to_string());

    const WHERE: &str = "WHERE qs.owner_id = $1 \
        AND ($2::uuid IS NULL OR qs.project_id = $2) \
        AND ($3::text IS NULL OR qs.set_type = $3)";

    let count_sql = format!("SELECT COUNT(*) FROM question_sets qs {WHERE}");
    let total: i64 = bind_filters(
        sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql)),
        owner_id,
        query.project_id,
        set_type.as_deref(),
    )
    .fetch_one(&mut *conn)
    .await?;

    let list_sql = format!(
        "SELECT qs.id, qs.project_id, qs.title, qs.description, qs.set_type, \
                qs.created_at, qs.updated_at, \
                COALESCE(stats.item_count, 0) AS item_count \
         FROM question_sets qs \
         LEFT JOIN LATERAL ( \
             SELECT COUNT(*) AS item_count FROM question_set_items WHERE question_set_id = qs.id \
         ) stats ON true {WHERE} \
         ORDER BY qs.updated_at DESC, qs.id DESC \
         LIMIT {page_size} OFFSET {offset}"
    );

    let rows = bind_row_filters(
        sqlx::query_as(sqlx::AssertSqlSafe(list_sql)),
        owner_id,
        query.project_id,
        set_type.as_deref(),
    )
    .fetch_all(&mut *conn)
    .await?;

    let items = rows
        .into_iter()
        .map(summary_from_row)
        .collect::<AppResult<Vec<_>>>()?;

    Ok(QuestionSetListData { items, total })
}

/// 创建题组；`question_ids` 提供时按数组顺序写入成员。
pub async fn create(
    pool: &PgPool,
    owner_id: Uuid,
    req: &CreateQuestionSetRequest,
) -> AppResult<QuestionSetDetailDto> {
    let title = normalize_title(&req.title)?;
    let description = normalize_description(req.description.as_deref())?;
    if let Some(ids) = &req.question_ids {
        normalize_question_ids(ids)?;
    }

    let mut tx = pool.begin().await?;
    if let Some(project_id) = req.project_id {
        ensure_project_owned(&mut tx, owner_id, project_id).await?;
    }
    if let Some(ids) = &req.question_ids {
        ensure_questions_owned(&mut tx, owner_id, ids).await?;
    }

    let set_id: Uuid = sqlx::query_scalar(
        "INSERT INTO question_sets (owner_id, project_id, title, description, set_type) \
         VALUES ($1, $2, $3, $4, 'manual') RETURNING id",
    )
    .bind(owner_id)
    .bind(req.project_id)
    .bind(&title)
    .bind(&description)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(format!("insert question set: {e}")))?;

    if let Some(ids) = &req.question_ids {
        insert_items(&mut tx, set_id, ids).await?;
    }

    tx.commit().await?;

    let mut conn = pool.acquire().await?;
    detail(&mut conn, owner_id, set_id).await
}

/// 题组详情（成员按 sequence_no 排序）。
pub async fn detail(
    conn: &mut PgConnection,
    owner_id: Uuid,
    set_id: Uuid,
) -> AppResult<QuestionSetDetailDto> {
    let row = fetch_set(conn, owner_id, set_id).await?;
    let items = load_items(conn, set_id).await?;
    Ok(QuestionSetDetailDto {
        id: row.id,
        project_id: row.project_id,
        title: row.title,
        description: row.description,
        set_type: QuestionSetType::parse(&row.set_type)?,
        items,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

/// 修改题组标题 / 描述 / 关联项目。
pub async fn update(
    pool: &PgPool,
    owner_id: Uuid,
    set_id: Uuid,
    req: &UpdateQuestionSetRequest,
) -> AppResult<QuestionSetDetailDto> {
    if req.title.is_none() && req.description.is_none() && req.project_id.is_none() {
        return Err(AppError::Validation("没有可更新的字段".to_string()));
    }

    let mut tx = pool.begin().await?;
    let current = fetch_set_tx(&mut tx, owner_id, set_id).await?;

    let title = match req.title.as_deref() {
        Some(value) => normalize_title(value)?,
        None => current.title,
    };
    let description = match &req.description {
        Some(value) => normalize_description(value.as_deref())?,
        None => current.description,
    };
    let project_id = match req.project_id {
        Some(value) => value,
        None => current.project_id,
    };
    if let Some(project_id) = project_id {
        ensure_project_owned(&mut tx, owner_id, project_id).await?;
    }

    sqlx::query(
        "UPDATE question_sets SET title = $1, description = $2, project_id = $3, updated_at = now() \
         WHERE id = $4 AND owner_id = $5",
    )
    .bind(&title)
    .bind(&description)
    .bind(project_id)
    .bind(set_id)
    .bind(owner_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    let mut conn = pool.acquire().await?;
    detail(&mut conn, owner_id, set_id).await
}

/// 删除题组；成员行级联删除，历史练习的 `question_set_id` 置 NULL。
pub async fn delete(pool: &PgPool, owner_id: Uuid, set_id: Uuid) -> AppResult<()> {
    let affected = sqlx::query("DELETE FROM question_sets WHERE id = $1 AND owner_id = $2")
        .bind(set_id)
        .bind(owner_id)
        .execute(pool)
        .await?
        .rows_affected();

    if affected == 0 {
        return Err(AppError::NotFound("题组不存在".to_string()));
    }
    Ok(())
}

/// 整体替换题组成员（空数组即清空），顺序即试卷顺序。
pub async fn replace_items(
    pool: &PgPool,
    owner_id: Uuid,
    set_id: Uuid,
    req: &ReplaceQuestionSetItemsRequest,
) -> AppResult<QuestionSetDetailDto> {
    normalize_question_ids(&req.question_ids)?;

    let mut tx = pool.begin().await?;
    fetch_set_tx(&mut tx, owner_id, set_id).await?;
    ensure_questions_owned(&mut tx, owner_id, &req.question_ids).await?;

    sqlx::query("DELETE FROM question_set_items WHERE question_set_id = $1")
        .bind(set_id)
        .execute(&mut *tx)
        .await?;

    insert_items(&mut tx, set_id, &req.question_ids).await?;
    sqlx::query("UPDATE question_sets SET updated_at = now() WHERE id = $1")
        .bind(set_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    let mut conn = pool.acquire().await?;
    detail(&mut conn, owner_id, set_id).await
}

fn parse_set_type(value: &str) -> AppResult<QuestionSetType> {
    QuestionSetType::parse(value.trim())
        .map_err(|_| AppError::Validation(format!("未知题组类型: {}", value.trim())))
}

fn normalize_title(value: &str) -> AppResult<String> {
    let title = value.trim();
    if title.is_empty() {
        return Err(AppError::Validation("题组标题不能为空".to_string()));
    }
    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(AppError::Validation(format!(
            "题组标题不能超过 {MAX_TITLE_CHARS} 字"
        )));
    }
    Ok(title.to_string())
}

fn normalize_description(value: Option<&str>) -> AppResult<Option<String>> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let text = raw.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if text.chars().count() > MAX_DESCRIPTION_CHARS {
        return Err(AppError::Validation(format!(
            "题组描述不能超过 {MAX_DESCRIPTION_CHARS} 字"
        )));
    }
    Ok(Some(text.to_string()))
}

fn normalize_question_ids(ids: &[Uuid]) -> AppResult<()> {
    if ids.len() > MAX_ITEMS {
        return Err(AppError::Validation(format!(
            "题组成员不能超过 {MAX_ITEMS} 道"
        )));
    }
    let mut seen = HashSet::with_capacity(ids.len());
    for id in ids {
        if !seen.insert(*id) {
            return Err(AppError::Validation("题组成员不能重复".to_string()));
        }
    }
    Ok(())
}

async fn ensure_project_owned(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<()> {
    let exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM learning_projects WHERE id = $1 AND owner_id = $2)",
    )
    .bind(project_id)
    .bind(owner_id)
    .fetch_one(&mut **tx)
    .await?;
    if !exists {
        return Err(AppError::NotFound("项目不存在".to_string()));
    }
    Ok(())
}

async fn ensure_questions_owned(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    ids: &[Uuid],
) -> AppResult<()> {
    if ids.is_empty() {
        return Ok(());
    }
    let rows = sqlx::query_as::<_, (Uuid, Option<chrono::DateTime<chrono::Utc>>)>(
        "SELECT id, archived_at FROM questions WHERE owner_id = $1 AND id = ANY($2)",
    )
    .bind(owner_id)
    .bind(ids)
    .fetch_all(&mut **tx)
    .await?;

    if rows.len() != ids.len() {
        return Err(AppError::NotFound(
            "部分题目不存在或不属于当前用户".to_string(),
        ));
    }
    if rows.iter().any(|(_, archived_at)| archived_at.is_some()) {
        return Err(AppError::Validation("已归档题目不能加入题组".to_string()));
    }
    Ok(())
}

async fn insert_items(
    tx: &mut Transaction<'_, Postgres>,
    set_id: Uuid,
    ids: &[Uuid],
) -> AppResult<()> {
    for (index, question_id) in ids.iter().enumerate() {
        sqlx::query(
            "INSERT INTO question_set_items (question_set_id, question_id, sequence_no) \
             VALUES ($1, $2, $3)",
        )
        .bind(set_id)
        .bind(question_id)
        .bind((index + 1) as i16)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

async fn fetch_set(
    conn: &mut PgConnection,
    owner_id: Uuid,
    set_id: Uuid,
) -> AppResult<QuestionSetRow> {
    let sql = format!("SELECT {SET_COLUMNS} FROM question_sets WHERE id = $1 AND owner_id = $2");
    sqlx::query_as::<_, QuestionSetRow>(sqlx::AssertSqlSafe(sql))
        .bind(set_id)
        .bind(owner_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| AppError::NotFound("题组不存在".to_string()))
}

async fn fetch_set_tx(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    set_id: Uuid,
) -> AppResult<QuestionSetRow> {
    let sql = format!(
        "SELECT {SET_COLUMNS} FROM question_sets WHERE id = $1 AND owner_id = $2 FOR UPDATE"
    );
    sqlx::query_as::<_, QuestionSetRow>(sqlx::AssertSqlSafe(sql))
        .bind(set_id)
        .bind(owner_id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| AppError::NotFound("题组不存在".to_string()))
}

async fn load_items(conn: &mut PgConnection, set_id: Uuid) -> AppResult<Vec<QuestionSetItemDto>> {
    let rows = sqlx::query_as::<_, QuestionSetItemRow>(
        "SELECT qsi.question_id, q.question_type, v.stem, qsi.sequence_no \
         FROM question_set_items qsi \
         JOIN questions q ON q.id = qsi.question_id \
         JOIN LATERAL ( \
             SELECT stem FROM question_versions \
             WHERE question_id = q.id ORDER BY version_no DESC LIMIT 1 \
         ) v ON true \
         WHERE qsi.question_set_id = $1 \
         ORDER BY qsi.sequence_no",
    )
    .bind(set_id)
    .fetch_all(&mut *conn)
    .await?;

    rows.into_iter()
        .map(|row| {
            Ok(QuestionSetItemDto {
                question_id: row.question_id,
                question_type: QuestionType::parse(&row.question_type)?,
                stem: row.stem,
                sequence_no: row.sequence_no,
            })
        })
        .collect()
}

fn summary_from_row(row: QuestionSetSummaryRow) -> AppResult<QuestionSetSummaryDto> {
    Ok(QuestionSetSummaryDto {
        id: row.id,
        project_id: row.project_id,
        title: row.title,
        description: row.description,
        set_type: QuestionSetType::parse(&row.set_type)?,
        item_count: row.item_count,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

fn bind_filters<'q>(
    query: sqlx::query::QueryScalar<'q, Postgres, i64, sqlx::postgres::PgArguments>,
    owner_id: Uuid,
    project_id: Option<Uuid>,
    set_type: Option<&'q str>,
) -> sqlx::query::QueryScalar<'q, Postgres, i64, sqlx::postgres::PgArguments> {
    query.bind(owner_id).bind(project_id).bind(set_type)
}

fn bind_row_filters<'q>(
    query: sqlx::query::QueryAs<'q, Postgres, QuestionSetSummaryRow, sqlx::postgres::PgArguments>,
    owner_id: Uuid,
    project_id: Option<Uuid>,
    set_type: Option<&'q str>,
) -> sqlx::query::QueryAs<'q, Postgres, QuestionSetSummaryRow, sqlx::postgres::PgArguments> {
    query.bind(owner_id).bind(project_id).bind(set_type)
}
