//! 错题本：列表、手动加入、状态标记。
//!
//! 错题状态只存处置结果，不复刻题目内容；列表 join 当前版本（ERD §5.7）。
//! 答错时的 UPSERT 由练习服务在同一事务内完成，本文件只负责管理动作。

use sqlx::PgConnection;
use uuid::Uuid;

use super::dto::{
    CreateWrongQuestionRequest, UpdateWrongQuestionRequest, WrongQuestionDto,
    WrongQuestionListData, WrongQuestionQuery, WrongQuestionRow,
};
use super::service::load_knowledge_points;
use crate::shared::enums::{QuestionType, WrongQuestionStatus};
use crate::shared::{AppError, AppResult};

const DEFAULT_PAGE_SIZE: i64 = 10;
const MAX_PAGE_SIZE: i64 = 100;

const LIST_WHERE: &str = r#"
WHERE w.owner_id = $1
  AND ($2::text IS NULL OR w.status = $2)
  AND ($3::uuid IS NULL OR w.project_id = $3)
  AND ($4::uuid IS NULL OR EXISTS (
      SELECT 1 FROM question_knowledge_points qkp
      WHERE qkp.question_id = w.question_id AND qkp.content_id = $4
  ))
"#;

pub async fn list(
    conn: &mut PgConnection,
    owner_id: Uuid,
    query: &WrongQuestionQuery,
) -> AppResult<WrongQuestionListData> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query
        .page_size
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let offset = (page - 1) * page_size;

    let status = match query.status.as_deref() {
        None => Some(WrongQuestionStatus::Active.as_str().to_string()),
        Some("all") => None,
        Some(value) => Some(
            WrongQuestionStatus::parse(value.trim())
                .map_err(|_| AppError::Validation("未知错题状态".to_string()))?
                .as_str()
                .to_string(),
        ),
    };

    let count_sql = format!("SELECT COUNT(*) FROM wrong_question_states w {LIST_WHERE}");
    let total: i64 = bind_filters(
        sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql)),
        owner_id,
        status.as_deref(),
        query.project_id,
        query.content_id,
    )
    .fetch_one(&mut *conn)
    .await?;

    let list_sql = format!(
        "SELECT w.id, w.question_id, q.question_type, v.stem, w.project_id, \
                w.wrong_count, w.consecutive_correct, w.status, w.last_wrong_at, w.mastered_at, \
                w.created_at, w.updated_at \
         FROM wrong_question_states w \
         JOIN questions q ON q.id = w.question_id \
         JOIN LATERAL ( \
             SELECT stem FROM question_versions \
             WHERE question_id = q.id ORDER BY version_no DESC LIMIT 1 \
         ) v ON true {LIST_WHERE} \
         ORDER BY w.last_wrong_at DESC NULLS LAST, w.updated_at DESC \
         LIMIT {page_size} OFFSET {offset}"
    );
    let rows: Vec<WrongQuestionRow> = bind_row_filters(
        sqlx::query_as(sqlx::AssertSqlSafe(list_sql)),
        owner_id,
        status.as_deref(),
        query.project_id,
        query.content_id,
    )
    .fetch_all(&mut *conn)
    .await?;

    let question_ids: Vec<Uuid> = rows.iter().map(|row| row.question_id).collect();
    let knowledge_points = load_knowledge_points(conn, &question_ids).await?;

    let items = rows
        .into_iter()
        .map(|row| {
            let question_id = row.question_id;
            row_to_dto(row, knowledge_points.get(&question_id))
        })
        .collect::<AppResult<Vec<_>>>()?;

    Ok(WrongQuestionListData { items, total })
}

pub async fn create(
    conn: &mut PgConnection,
    owner_id: Uuid,
    req: &CreateWrongQuestionRequest,
) -> AppResult<WrongQuestionDto> {
    let question_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM questions WHERE id = $1 AND owner_id = $2)",
    )
    .bind(req.question_id)
    .bind(owner_id)
    .fetch_one(&mut *conn)
    .await?;
    if !question_exists {
        return Err(AppError::NotFound("题目不存在或不属于当前用户".to_string()));
    }

    if let Some(project_id) = req.project_id {
        let project_exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM learning_projects WHERE id = $1 AND owner_id = $2)",
        )
        .bind(project_id)
        .bind(owner_id)
        .fetch_one(&mut *conn)
        .await?;
        if !project_exists {
            return Err(AppError::NotFound("项目不存在或不属于当前用户".to_string()));
        }
    }

    // 手动加入不增加错误次数；已存在则重新激活，历史计数保留（ADR-013 D-52）
    let id: Uuid = if let Some(project_id) = req.project_id {
        sqlx::query_scalar(
            "INSERT INTO wrong_question_states \
             (owner_id, project_id, question_id, wrong_count, consecutive_correct, status) \
             VALUES ($1, $2, $3, 0, 0, 'active') \
             ON CONFLICT (owner_id, project_id, question_id) WHERE project_id IS NOT NULL \
             DO UPDATE SET status = 'active', mastered_at = NULL, updated_at = now() \
             RETURNING id",
        )
        .bind(owner_id)
        .bind(project_id)
        .bind(req.question_id)
        .fetch_one(&mut *conn)
        .await?
    } else {
        sqlx::query_scalar(
            "INSERT INTO wrong_question_states \
             (owner_id, project_id, question_id, wrong_count, consecutive_correct, status) \
             VALUES ($1, NULL, $2, 0, 0, 'active') \
             ON CONFLICT (owner_id, question_id) WHERE project_id IS NULL \
             DO UPDATE SET status = 'active', mastered_at = NULL, updated_at = now() \
             RETURNING id",
        )
        .bind(owner_id)
        .bind(req.question_id)
        .fetch_one(&mut *conn)
        .await?
    };

    fetch(conn, owner_id, id).await
}

pub async fn update(
    conn: &mut PgConnection,
    owner_id: Uuid,
    id: Uuid,
    req: &UpdateWrongQuestionRequest,
) -> AppResult<WrongQuestionDto> {
    let status = WrongQuestionStatus::parse(req.status.trim())
        .map_err(|_| AppError::Validation("未知错题状态".to_string()))?;

    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE wrong_question_states SET \
         status = $1, \
         mastered_at = CASE \
             WHEN $1 = 'mastered' THEN COALESCE(mastered_at, now()) \
             WHEN $1 = 'active' THEN NULL \
             ELSE mastered_at \
         END, \
         updated_at = now() \
         WHERE id = $2 AND owner_id = $3 RETURNING id",
    )
    .bind(status.as_str())
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&mut *conn)
    .await?;

    if updated.is_none() {
        return Err(AppError::NotFound("错题记录不存在".to_string()));
    }

    fetch(conn, owner_id, id).await
}

pub async fn fetch(
    conn: &mut PgConnection,
    owner_id: Uuid,
    id: Uuid,
) -> AppResult<WrongQuestionDto> {
    let row = sqlx::query_as::<_, WrongQuestionRow>(
        "SELECT w.id, w.question_id, q.question_type, v.stem, w.project_id, \
                w.wrong_count, w.consecutive_correct, w.status, w.last_wrong_at, w.mastered_at, \
                w.created_at, w.updated_at \
         FROM wrong_question_states w \
         JOIN questions q ON q.id = w.question_id \
         JOIN LATERAL ( \
             SELECT stem FROM question_versions \
             WHERE question_id = q.id ORDER BY version_no DESC LIMIT 1 \
         ) v ON true \
         WHERE w.id = $1 AND w.owner_id = $2",
    )
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| AppError::NotFound("错题记录不存在".to_string()))?;

    let question_id = row.question_id;
    let knowledge_points = load_knowledge_points(conn, &[question_id]).await?;
    row_to_dto(row, knowledge_points.get(&question_id))
}

fn row_to_dto(
    row: WrongQuestionRow,
    knowledge_points: Option<&Vec<super::dto::KnowledgePointRefDto>>,
) -> AppResult<WrongQuestionDto> {
    Ok(WrongQuestionDto {
        id: row.id,
        question_id: row.question_id,
        question_type: QuestionType::parse(&row.question_type)?,
        stem: row.stem,
        project_id: row.project_id,
        wrong_count: row.wrong_count,
        consecutive_correct: row.consecutive_correct,
        status: WrongQuestionStatus::parse(&row.status)?,
        last_wrong_at: row.last_wrong_at,
        mastered_at: row.mastered_at,
        created_at: row.created_at,
        updated_at: row.updated_at,
        knowledge_points: knowledge_points.cloned().unwrap_or_default(),
    })
}

fn bind_filters<'q>(
    query: sqlx::query::QueryScalar<'q, sqlx::Postgres, i64, sqlx::postgres::PgArguments>,
    owner_id: Uuid,
    status: Option<&'q str>,
    project_id: Option<Uuid>,
    content_id: Option<Uuid>,
) -> sqlx::query::QueryScalar<'q, sqlx::Postgres, i64, sqlx::postgres::PgArguments> {
    query
        .bind(owner_id)
        .bind(status)
        .bind(project_id)
        .bind(content_id)
}

fn bind_row_filters<'q>(
    query: sqlx::query::QueryAs<'q, sqlx::Postgres, WrongQuestionRow, sqlx::postgres::PgArguments>,
    owner_id: Uuid,
    status: Option<&'q str>,
    project_id: Option<Uuid>,
    content_id: Option<Uuid>,
) -> sqlx::query::QueryAs<'q, sqlx::Postgres, WrongQuestionRow, sqlx::postgres::PgArguments> {
    query
        .bind(owner_id)
        .bind(status)
        .bind(project_id)
        .bind(content_id)
}
