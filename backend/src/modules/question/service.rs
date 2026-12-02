//! 题库域服务层：题目 CRUD、版本追加、审核状态机。
//!
//! 归属校验一律写进 SQL 的 `WHERE … owner_id = $n`：越权与不存在同为 404。
//! 答案结构由 `grading` 纯函数解析，服务层只负责映射错误与落库。

use std::collections::HashMap;

use sqlx::{PgConnection, PgPool, Postgres, Row, Transaction};
use uuid::Uuid;

use super::dto::{
    CreateQuestionRequest, KnowledgePointRefDto, QuestionDetailDto, QuestionListData,
    QuestionListRow, QuestionOptionDto, QuestionOptionRow, QuestionQuery, QuestionRow,
    QuestionSummaryDto, QuestionVersionDto, QuestionVersionListData, QuestionVersionRow,
    ReviewQuestionRequest, UpdateQuestionRequest,
};
use super::grading;
use super::rules::{self, NormalizedOption, ReviewAction};
use crate::shared::enums::{QuestionActor, QuestionReviewStatus, QuestionSource, QuestionType};
use crate::shared::{AppError, AppResult};

const DEFAULT_PAGE_SIZE: i64 = 10;
const MAX_PAGE_SIZE: i64 = 100;

const QUESTION_COLUMNS: &str = "id, owner_id, question_type, source, review_status, difficulty, \
    archived_at, created_at, updated_at";
const VERSION_COLUMNS: &str = "id, question_id, version_no, stem, answer_payload, \
    answer_schema_version, analysis, created_by, created_at";

/// 列表筛选条件；参数顺序固定为 `$1..$7`。
const LIST_WHERE: &str = r#"
WHERE q.owner_id = $1
  AND ($2::boolean OR q.archived_at IS NULL)
  AND ($3::text IS NULL OR q.question_type = $3)
  AND ($4::text IS NULL OR q.review_status = $4)
  AND ($5::text IS NULL OR q.source = $5)
  AND ($6::text IS NULL OR v.stem ILIKE '%' || $6 || '%')
  AND ($7::uuid IS NULL OR EXISTS (
      SELECT 1 FROM question_knowledge_points qkp
      WHERE qkp.question_id = q.id AND qkp.content_id = $7
  ))
"#;

#[derive(Debug, sqlx::FromRow)]
struct StatsRow {
    attempt_count: i64,
    correct_count: i64,
}

// ==================== 列表 ====================

pub async fn list(
    conn: &mut PgConnection,
    owner_id: Uuid,
    query: &QuestionQuery,
) -> AppResult<QuestionListData> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query
        .page_size
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let offset = (page - 1) * page_size;
    let include_archived = query.include_archived.unwrap_or(false);

    let question_type = query
        .question_type
        .as_deref()
        .map(rules::parse_question_type)
        .transpose()?
        .map(|value| value.as_str().to_string());
    let review_status = query
        .review_status
        .as_deref()
        .map(rules::parse_review_status)
        .transpose()?
        .map(|value| value.as_str().to_string());
    let source = query
        .source
        .as_deref()
        .map(rules::parse_source)
        .transpose()?
        .map(|value| value.as_str().to_string());
    let keyword = rules::normalize_keyword(query.keyword.as_deref())?;

    let count_sql = format!(
        "SELECT COUNT(*) FROM questions q \
         JOIN LATERAL ( \
             SELECT version_no, stem FROM question_versions \
             WHERE question_id = q.id ORDER BY version_no DESC LIMIT 1 \
         ) v ON true {LIST_WHERE}"
    );
    let total: i64 = bind_list_filters(
        sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql)),
        owner_id,
        include_archived,
        question_type.as_deref(),
        review_status.as_deref(),
        source.as_deref(),
        keyword.as_deref(),
        query.content_id,
    )
    .fetch_one(&mut *conn)
    .await?;

    let list_sql = format!(
        "SELECT q.id, q.question_type, q.source, q.review_status, q.difficulty, q.archived_at, \
         q.created_at, q.updated_at, v.version_no, v.stem, \
         stats.attempt_count, stats.correct_count \
         FROM questions q \
         JOIN LATERAL ( \
             SELECT version_no, stem FROM question_versions \
             WHERE question_id = q.id ORDER BY version_no DESC LIMIT 1 \
         ) v ON true \
         LEFT JOIN LATERAL ( \
             SELECT COUNT(*) AS attempt_count, \
                    COUNT(*) FILTER (WHERE pa.is_correct) AS correct_count \
             FROM practice_answers pa \
             JOIN practice_sessions ps ON ps.id = pa.practice_session_id \
             WHERE pa.question_id = q.id AND ps.status = 'completed' \
         ) stats ON true {LIST_WHERE} \
         ORDER BY q.updated_at DESC, q.id DESC \
         LIMIT {page_size} OFFSET {offset}"
    );
    let rows: Vec<QuestionListRow> = bind_list_rows(
        sqlx::query_as(sqlx::AssertSqlSafe(list_sql)),
        owner_id,
        include_archived,
        question_type.as_deref(),
        review_status.as_deref(),
        source.as_deref(),
        keyword.as_deref(),
        query.content_id,
    )
    .fetch_all(&mut *conn)
    .await?;

    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let knowledge_points = load_knowledge_points(conn, &ids).await?;
    let items = rows
        .into_iter()
        .map(|row| {
            let id = row.id;
            row_to_summary(row, knowledge_points.get(&id))
        })
        .collect::<AppResult<Vec<_>>>()?;

    Ok(QuestionListData { items, total })
}

#[allow(clippy::too_many_arguments)]
fn bind_list_filters<'q>(
    query: sqlx::query::QueryScalar<'q, Postgres, i64, sqlx::postgres::PgArguments>,
    owner_id: Uuid,
    include_archived: bool,
    question_type: Option<&'q str>,
    review_status: Option<&'q str>,
    source: Option<&'q str>,
    keyword: Option<&'q str>,
    content_id: Option<Uuid>,
) -> sqlx::query::QueryScalar<'q, Postgres, i64, sqlx::postgres::PgArguments> {
    query
        .bind(owner_id)
        .bind(include_archived)
        .bind(question_type)
        .bind(review_status)
        .bind(source)
        .bind(keyword)
        .bind(content_id)
}

/// 列表查询使用 `query_as`，返回类型与 count 不同，单独绑定参数。
#[allow(clippy::too_many_arguments)]
fn bind_list_rows<'q>(
    query: sqlx::query::QueryAs<'q, Postgres, QuestionListRow, sqlx::postgres::PgArguments>,
    owner_id: Uuid,
    include_archived: bool,
    question_type: Option<&'q str>,
    review_status: Option<&'q str>,
    source: Option<&'q str>,
    keyword: Option<&'q str>,
    content_id: Option<Uuid>,
) -> sqlx::query::QueryAs<'q, Postgres, QuestionListRow, sqlx::postgres::PgArguments> {
    query
        .bind(owner_id)
        .bind(include_archived)
        .bind(question_type)
        .bind(review_status)
        .bind(source)
        .bind(keyword)
        .bind(content_id)
}

// ==================== 详情 ====================

pub async fn fetch(
    conn: &mut PgConnection,
    owner_id: Uuid,
    id: Uuid,
) -> AppResult<QuestionDetailDto> {
    let question = fetch_question(conn, owner_id, id).await?;
    detail_from_rows(conn, &question).await
}

async fn fetch_question(
    conn: &mut PgConnection,
    owner_id: Uuid,
    id: Uuid,
) -> AppResult<QuestionRow> {
    let sql = format!("SELECT {QUESTION_COLUMNS} FROM questions WHERE id = $1 AND owner_id = $2");
    sqlx::query_as::<_, QuestionRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(owner_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| AppError::NotFound("题目不存在".to_string()))
}

async fn detail_from_rows(
    conn: &mut PgConnection,
    question: &QuestionRow,
) -> AppResult<QuestionDetailDto> {
    let question_type = QuestionType::parse(&question.question_type)?;
    let version = load_current_version(conn, question.id).await?;
    let options = load_options(conn, version.id).await?;
    let knowledge_points = load_knowledge_points(conn, &[question.id]).await?;
    let stats = load_stats(conn, question.id).await?;

    Ok(QuestionDetailDto {
        id: question.id,
        question_type,
        source: QuestionSource::parse(&question.source)?,
        review_status: QuestionReviewStatus::parse(&question.review_status)?,
        difficulty: question.difficulty,
        stem: version.stem.clone(),
        version_no: version.version_no,
        answer_payload: version.answer_payload.clone(),
        answer_schema_version: version.answer_schema_version.clone(),
        analysis: version.analysis.clone(),
        options: options.iter().map(option_to_dto).collect(),
        knowledge_points: knowledge_points
            .get(&question.id)
            .cloned()
            .unwrap_or_default(),
        attempt_count: stats.attempt_count,
        correct_count: stats.correct_count,
        archived_at: question.archived_at,
        created_at: question.created_at,
        updated_at: question.updated_at,
    })
}

// ==================== 创建 ====================

pub async fn create(
    pool: &PgPool,
    owner_id: Uuid,
    req: &CreateQuestionRequest,
) -> AppResult<QuestionDetailDto> {
    if req.source.is_some() {
        return Err(AppError::Validation("source 不可由客户端指定".to_string()));
    }

    let question_type = rules::parse_question_type(&req.question_type)?;
    rules::ensure_supported_type(question_type)?;
    let stem = rules::normalize_stem(&req.stem)?;
    let analysis = rules::normalize_analysis(req.analysis.as_deref())?;
    let difficulty = req
        .difficulty
        .map(rules::normalize_difficulty)
        .transpose()?;
    let options = rules::normalize_options(question_type, req.options.as_deref())?;
    rules::validate_answer_payload(question_type, &req.answer_payload, &options)?;

    let review_status = match req.review_status.as_deref() {
        None => QuestionReviewStatus::Approved,
        Some(value) => {
            let status = rules::parse_review_status(value)?;
            if !matches!(
                status,
                QuestionReviewStatus::Draft | QuestionReviewStatus::Approved
            ) {
                return Err(AppError::Validation(
                    "创建时 review_status 只允许 draft 或 approved".to_string(),
                ));
            }
            status
        }
    };

    let knowledge_point_ids =
        rules::normalize_knowledge_point_ids(req.knowledge_point_ids.as_deref().unwrap_or(&[]))?;

    let mut tx = pool.begin().await?;
    if !knowledge_point_ids.is_empty() {
        ensure_contents_owned(&mut tx, owner_id, &knowledge_point_ids).await?;
    }

    let question_id: Uuid = sqlx::query_scalar(
        "INSERT INTO questions (owner_id, question_type, source, review_status, difficulty) \
         VALUES ($1, $2, 'user_created', $3, $4) RETURNING id",
    )
    .bind(owner_id)
    .bind(question_type.as_str())
    .bind(review_status.as_str())
    .bind(difficulty)
    .fetch_one(&mut *tx)
    .await?;

    let version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO question_versions \
         (question_id, version_no, stem, answer_payload, answer_schema_version, analysis, created_by) \
         VALUES ($1, 1, $2, $3, $4, $5, 'user') RETURNING id",
    )
    .bind(question_id)
    .bind(&stem)
    .bind(&req.answer_payload)
    .bind(grading::ANSWER_SCHEMA_VERSION)
    .bind(&analysis)
    .fetch_one(&mut *tx)
    .await?;

    insert_options(&mut tx, version_id, &options).await?;
    if !knowledge_point_ids.is_empty() {
        insert_knowledge_points(&mut tx, question_id, &knowledge_point_ids).await?;
    }

    // 用户手建直接 approved 也要留痕：这是「用户确认」的最小证据（PRD §9.4）
    if review_status == QuestionReviewStatus::Approved {
        insert_review_history(
            &mut tx,
            question_id,
            Some(version_id),
            None,
            review_status,
            QuestionActor::User,
            None,
        )
        .await?;
    }

    tx.commit().await?;

    let mut conn = pool.acquire().await?;
    fetch(&mut conn, owner_id, question_id).await
}

// ==================== 修订 ====================

pub async fn update(
    pool: &PgPool,
    owner_id: Uuid,
    id: Uuid,
    req: &UpdateQuestionRequest,
) -> AppResult<QuestionDetailDto> {
    for (field, present) in [
        ("question_type", req.question_type.is_some()),
        ("source", req.source.is_some()),
        ("review_status", req.review_status.is_some()),
    ] {
        if present {
            return Err(AppError::Validation(format!(
                "{field} 不可通过修订接口修改"
            )));
        }
    }
    if req.stem.is_none()
        && req.answer_payload.is_none()
        && req.options.is_none()
        && req.analysis.is_none()
        && req.difficulty.is_none()
        && req.knowledge_point_ids.is_none()
    {
        return Err(AppError::Validation("至少提供一个可修订字段".to_string()));
    }

    let mut tx = pool.begin().await?;
    let question = sqlx::query_as::<_, QuestionRow>(sqlx::AssertSqlSafe(format!(
        "SELECT {QUESTION_COLUMNS} FROM questions WHERE id = $1 AND owner_id = $2 FOR UPDATE"
    )))
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("题目不存在".to_string()))?;

    let question_type = QuestionType::parse(&question.question_type)?;
    let current = load_current_version(&mut tx, id).await?;
    let current_options = load_options(&mut tx, current.id).await?;

    let new_stem = match req.stem.as_deref() {
        Some(value) => rules::normalize_stem(value)?,
        None => current.stem.clone(),
    };
    let new_analysis = match &req.analysis {
        Some(value) => rules::normalize_analysis(value.as_deref())?,
        None => current.analysis.clone(),
    };
    let new_payload = req
        .answer_payload
        .clone()
        .unwrap_or_else(|| current.answer_payload.clone());
    let new_options = match req.options.as_deref() {
        Some(options) => rules::normalize_options(question_type, Some(options))?,
        None => current_options
            .iter()
            .map(|option| NormalizedOption {
                option_key: option.option_key.clone(),
                content: option.content.clone(),
                is_correct: option.is_correct,
            })
            .collect(),
    };
    rules::validate_answer_payload(question_type, &new_payload, &new_options)?;

    let content_changed = new_stem != current.stem
        || new_payload != current.answer_payload
        || new_analysis != current.analysis
        || !same_options(&current_options, &new_options);

    let difficulty = match req.difficulty {
        Some(value) => Some(value.map(rules::normalize_difficulty).transpose()?),
        None => None,
    };
    let knowledge_point_ids = match &req.knowledge_point_ids {
        Some(ids) => Some(rules::normalize_knowledge_point_ids(ids)?),
        None => None,
    };

    if let Some(ids) = &knowledge_point_ids
        && !ids.is_empty()
    {
        ensure_contents_owned(&mut tx, owner_id, ids).await?;
    }

    if content_changed {
        let next_version = current.version_no + 1;
        let version_id: Uuid = sqlx::query_scalar(
            "INSERT INTO question_versions \
             (question_id, version_no, stem, answer_payload, answer_schema_version, analysis, created_by) \
             VALUES ($1, $2, $3, $4, $5, $6, 'user') RETURNING id",
        )
        .bind(id)
        .bind(next_version)
        .bind(&new_stem)
        .bind(&new_payload)
        .bind(grading::ANSWER_SCHEMA_VERSION)
        .bind(&new_analysis)
        .fetch_one(&mut *tx)
        .await?;
        insert_options(&mut tx, version_id, &new_options).await?;
    }

    let difficulty_changed = difficulty.is_some();
    if let Some(value) = difficulty {
        sqlx::query("UPDATE questions SET difficulty = $1, updated_at = now() WHERE id = $2")
            .bind(value)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }

    if let Some(ids) = &knowledge_point_ids {
        sqlx::query("DELETE FROM question_knowledge_points WHERE question_id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        if !ids.is_empty() {
            insert_knowledge_points(&mut tx, id, ids).await?;
        }
    }

    let knowledge_points_changed = knowledge_point_ids.is_some();
    if (content_changed || difficulty_changed || knowledge_points_changed) && !difficulty_changed {
        sqlx::query("UPDATE questions SET updated_at = now() WHERE id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;

    let mut conn = pool.acquire().await?;
    fetch(&mut conn, owner_id, id).await
}

// ==================== 归档 ====================

pub async fn archive(
    conn: &mut PgConnection,
    owner_id: Uuid,
    id: Uuid,
) -> AppResult<QuestionDetailDto> {
    let archived: Option<Uuid> = sqlx::query_scalar(
        "UPDATE questions SET archived_at = COALESCE(archived_at, now()), updated_at = now() \
         WHERE id = $1 AND owner_id = $2 RETURNING id",
    )
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&mut *conn)
    .await?;

    if archived.is_none() {
        return Err(AppError::NotFound("题目不存在".to_string()));
    }

    fetch(conn, owner_id, id).await
}

// ==================== 版本历史 ====================

pub async fn list_versions(
    conn: &mut PgConnection,
    owner_id: Uuid,
    id: Uuid,
) -> AppResult<QuestionVersionListData> {
    fetch_question(conn, owner_id, id).await?;

    let sql = format!(
        "SELECT {VERSION_COLUMNS} FROM question_versions \
         WHERE question_id = $1 ORDER BY version_no DESC"
    );
    let versions: Vec<QuestionVersionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_all(&mut *conn)
        .await?;

    let version_ids: Vec<Uuid> = versions.iter().map(|version| version.id).collect();
    let mut options_by_version = load_options_many(conn, &version_ids).await?;

    let items = versions
        .into_iter()
        .map(|version| {
            let options = options_by_version.remove(&version.id).unwrap_or_default();
            Ok(QuestionVersionDto {
                id: version.id,
                version_no: version.version_no,
                stem: version.stem,
                answer_payload: version.answer_payload,
                answer_schema_version: version.answer_schema_version,
                analysis: version.analysis,
                created_by: QuestionActor::parse(&version.created_by)?,
                options: options.iter().map(option_to_dto).collect(),
                created_at: version.created_at,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;

    Ok(QuestionVersionListData {
        total: items.len() as i64,
        items,
    })
}

// ==================== 审核 ====================

pub async fn review(
    pool: &PgPool,
    owner_id: Uuid,
    id: Uuid,
    req: &ReviewQuestionRequest,
) -> AppResult<QuestionDetailDto> {
    let action = rules::parse_review_action(&req.action)?;
    let reason = rules::normalize_review_reason(req.reason.as_deref())?;

    let mut tx = pool.begin().await?;
    let question = sqlx::query_as::<_, QuestionRow>(sqlx::AssertSqlSafe(format!(
        "SELECT {QUESTION_COLUMNS} FROM questions WHERE id = $1 AND owner_id = $2 FOR UPDATE"
    )))
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("题目不存在".to_string()))?;

    let current = QuestionReviewStatus::parse(&question.review_status)?;
    let next = match action {
        ReviewAction::Submit if current == QuestionReviewStatus::Draft => {
            QuestionReviewStatus::PendingReview
        }
        ReviewAction::Approve if current == QuestionReviewStatus::PendingReview => {
            QuestionReviewStatus::Approved
        }
        ReviewAction::Reject if current == QuestionReviewStatus::PendingReview => {
            if reason.is_none() {
                return Err(AppError::Validation("驳回必须填写理由".to_string()));
            }
            QuestionReviewStatus::Rejected
        }
        ReviewAction::Submit => {
            return Err(AppError::Conflict(
                "只有 draft 题目可以提交审核".to_string(),
            ));
        }
        ReviewAction::Approve => {
            return Err(AppError::Conflict(
                "只有 pending_review 题目可以审核通过".to_string(),
            ));
        }
        ReviewAction::Reject => {
            return Err(AppError::Conflict(
                "只有 pending_review 题目可以驳回".to_string(),
            ));
        }
    };

    sqlx::query("UPDATE questions SET review_status = $1, updated_at = now() WHERE id = $2")
        .bind(next.as_str())
        .bind(id)
        .execute(&mut *tx)
        .await?;

    let version = load_current_version(&mut tx, id).await?;
    insert_review_history(
        &mut tx,
        id,
        Some(version.id),
        Some(current),
        next,
        QuestionActor::User,
        reason.as_deref(),
    )
    .await?;

    tx.commit().await?;

    let mut conn = pool.acquire().await?;
    fetch(&mut conn, owner_id, id).await
}

// ==================== 读取辅助 ====================

async fn load_current_version(
    conn: &mut PgConnection,
    question_id: Uuid,
) -> AppResult<QuestionVersionRow> {
    let sql = format!(
        "SELECT {VERSION_COLUMNS} FROM question_versions \
         WHERE question_id = $1 ORDER BY version_no DESC LIMIT 1"
    );
    sqlx::query_as::<_, QuestionVersionRow>(sqlx::AssertSqlSafe(sql))
        .bind(question_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| AppError::Internal("题目缺少版本记录".to_string()))
}

async fn load_options(
    conn: &mut PgConnection,
    version_id: Uuid,
) -> AppResult<Vec<QuestionOptionRow>> {
    sqlx::query_as::<_, QuestionOptionRow>(
        "SELECT id, question_version_id, option_key, content, is_correct, sequence_no \
         FROM question_options WHERE question_version_id = $1 ORDER BY sequence_no",
    )
    .bind(version_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(AppError::from)
}

async fn load_options_many(
    conn: &mut PgConnection,
    version_ids: &[Uuid],
) -> AppResult<HashMap<Uuid, Vec<QuestionOptionRow>>> {
    if version_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, QuestionOptionRow>(
        "SELECT id, question_version_id, option_key, content, is_correct, sequence_no \
         FROM question_options WHERE question_version_id = ANY($1) \
         ORDER BY question_version_id, sequence_no",
    )
    .bind(version_ids)
    .fetch_all(&mut *conn)
    .await?;

    let mut grouped: HashMap<Uuid, Vec<QuestionOptionRow>> = HashMap::new();
    for row in rows {
        grouped
            .entry(row.question_version_id)
            .or_default()
            .push(row);
    }
    Ok(grouped)
}

pub(crate) async fn load_knowledge_points(
    conn: &mut PgConnection,
    question_ids: &[Uuid],
) -> AppResult<HashMap<Uuid, Vec<KnowledgePointRefDto>>> {
    if question_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query(
        "SELECT qkp.question_id, qkp.content_id, lc.title, qkp.is_primary \
         FROM question_knowledge_points qkp \
         JOIN learning_contents lc ON lc.id = qkp.content_id \
         WHERE qkp.question_id = ANY($1) \
         ORDER BY qkp.is_primary DESC, qkp.created_at ASC",
    )
    .bind(question_ids)
    .fetch_all(&mut *conn)
    .await?;

    let mut grouped: HashMap<Uuid, Vec<KnowledgePointRefDto>> = HashMap::new();
    for row in rows {
        grouped
            .entry(row.get("question_id"))
            .or_default()
            .push(KnowledgePointRefDto {
                content_id: row.get("content_id"),
                title: row.get("title"),
                is_primary: row.get("is_primary"),
            });
    }
    Ok(grouped)
}

async fn load_stats(conn: &mut PgConnection, question_id: Uuid) -> AppResult<StatsRow> {
    sqlx::query_as::<_, StatsRow>(
        "SELECT COUNT(*) AS attempt_count, \
                COUNT(*) FILTER (WHERE pa.is_correct) AS correct_count \
         FROM practice_answers pa \
         JOIN practice_sessions ps ON ps.id = pa.practice_session_id \
         WHERE pa.question_id = $1 AND ps.status = 'completed'",
    )
    .bind(question_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(AppError::from)
}

// ==================== 写入辅助 ====================

pub(super) async fn ensure_contents_owned(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    content_ids: &[Uuid],
) -> AppResult<()> {
    let found: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM learning_contents WHERE id = ANY($1) AND owner_id = $2",
    )
    .bind(content_ids)
    .bind(owner_id)
    .fetch_one(&mut **tx)
    .await?;

    if found != content_ids.len() as i64 {
        return Err(AppError::NotFound(
            "知识点不存在或不属于当前用户".to_string(),
        ));
    }
    Ok(())
}

pub(super) async fn insert_options(
    tx: &mut Transaction<'_, Postgres>,
    version_id: Uuid,
    options: &[NormalizedOption],
) -> AppResult<()> {
    for (index, option) in options.iter().enumerate() {
        sqlx::query(
            "INSERT INTO question_options \
             (question_version_id, option_key, content, is_correct, sequence_no) \
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(version_id)
        .bind(&option.option_key)
        .bind(&option.content)
        .bind(option.is_correct)
        .bind((index + 1) as i16)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

pub(super) async fn insert_knowledge_points(
    tx: &mut Transaction<'_, Postgres>,
    question_id: Uuid,
    content_ids: &[Uuid],
) -> AppResult<()> {
    for (index, content_id) in content_ids.iter().enumerate() {
        sqlx::query(
            "INSERT INTO question_knowledge_points (question_id, content_id, is_primary) \
             VALUES ($1, $2, $3)",
        )
        .bind(question_id)
        .bind(content_id)
        .bind(index == 0)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) async fn insert_review_history(
    tx: &mut Transaction<'_, Postgres>,
    question_id: Uuid,
    version_id: Option<Uuid>,
    from_status: Option<QuestionReviewStatus>,
    to_status: QuestionReviewStatus,
    actor: QuestionActor,
    reason: Option<&str>,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO question_review_histories \
         (question_id, question_version_id, from_status, to_status, actor, reason) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(question_id)
    .bind(version_id)
    .bind(from_status.map(|status| status.as_str()))
    .bind(to_status.as_str())
    .bind(actor.as_str())
    .bind(reason)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

// ==================== 行转换 ====================

fn row_to_summary(
    row: QuestionListRow,
    knowledge_points: Option<&Vec<KnowledgePointRefDto>>,
) -> AppResult<QuestionSummaryDto> {
    Ok(QuestionSummaryDto {
        id: row.id,
        question_type: QuestionType::parse(&row.question_type)?,
        source: QuestionSource::parse(&row.source)?,
        review_status: QuestionReviewStatus::parse(&row.review_status)?,
        difficulty: row.difficulty,
        stem: row.stem,
        version_no: row.version_no,
        knowledge_points: knowledge_points.cloned().unwrap_or_default(),
        attempt_count: row.attempt_count,
        correct_count: row.correct_count,
        archived_at: row.archived_at,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

fn option_to_dto(row: &QuestionOptionRow) -> QuestionOptionDto {
    QuestionOptionDto {
        option_key: row.option_key.clone(),
        content: row.content.clone(),
        is_correct: row.is_correct,
        sequence_no: row.sequence_no,
    }
}

fn same_options(current: &[QuestionOptionRow], next: &[NormalizedOption]) -> bool {
    current.len() == next.len()
        && current.iter().zip(next.iter()).all(|(left, right)| {
            left.option_key == right.option_key
                && left.content == right.content
                && left.is_correct == right.is_correct
        })
}
