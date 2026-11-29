//! 练习域服务层：会话编排、提交作答（单事务 + 行锁）、交卷与结果查询。
//!
//! 答案只在服务端判分；练习题目响应一律剥离 `answer_payload` / `analysis` /
//! `options.is_correct`（M08 §4「答案绝不下发」）。

use std::collections::HashMap;

use sqlx::{PgConnection, PgPool, Postgres, Row, Transaction};
use uuid::Uuid;

use super::dto::{
    AnswerDetailRow, AnswerLockRow, PracticeAnswerDetailDto, PracticeKnowledgePointRow,
    PracticeOptionDto, PracticeOptionRow, PracticeQuestionDto, PracticeResultData,
    PracticeSessionDto, PracticeSessionListData, PracticeSessionQuery, PracticeSessionRow,
    PracticeStartData, StartPracticeRequest, SubmitAnswerRequest, SubmitAnswerResultDto,
};
use super::selector::{self, SelectedQuestion};
use crate::modules::question::grading;
use crate::shared::enums::{PracticeGradedBy, PracticeMode, PracticeSessionStatus, QuestionType};
use crate::shared::{AppError, AppResult};

const DEFAULT_PAGE_SIZE: i64 = 10;
const MAX_PAGE_SIZE: i64 = 100;
const DEFAULT_QUESTION_COUNT: i64 = 20;
const MAX_QUESTION_COUNT: i64 = 100;

const SESSION_COLUMNS: &str = "id, owner_id, project_id, mode, content_id, time_limit_seconds, \
    status, started_at, finished_at, total_questions, answered_count, correct_count, learning_session_id";

// ==================== 开始练习 ====================

pub async fn start(
    pool: &PgPool,
    owner_id: Uuid,
    req: &StartPracticeRequest,
) -> AppResult<PracticeStartData> {
    let mode = parse_mode(&req.mode)?;
    ensure_phase1_mode(mode)?;

    if mode == PracticeMode::KnowledgePoint && req.content_id.is_none() {
        return Err(AppError::Validation(
            "知识点专项练习必须提供 content_id".to_string(),
        ));
    }

    let question_count = match mode {
        PracticeMode::Custom => {
            let ids = req.question_ids.as_ref().ok_or_else(|| {
                AppError::Validation("自定义练习必须提供 question_ids".to_string())
            })?;
            if ids.is_empty() || ids.len() > MAX_QUESTION_COUNT as usize {
                return Err(AppError::Validation(
                    "question_ids 需要 1–100 个".to_string(),
                ));
            }
            let unique: std::collections::HashSet<Uuid> = ids.iter().copied().collect();
            if unique.len() != ids.len() {
                return Err(AppError::Validation("question_ids 不能重复".to_string()));
            }
            ids.len() as i64
        }
        _ => {
            let count = req.question_count.unwrap_or(DEFAULT_QUESTION_COUNT);
            if !(1..=MAX_QUESTION_COUNT).contains(&count) {
                return Err(AppError::Validation(
                    "question_count 需要在 1–100 之间".to_string(),
                ));
            }
            count
        }
    };

    let mut tx = pool.begin().await?;

    if let Some(project_id) = req.project_id {
        ensure_project_owned(&mut tx, owner_id, project_id).await?;
    }
    if let Some(content_id) = req.content_id {
        ensure_content_owned(&mut tx, owner_id, content_id).await?;
    }

    let picks = selector::pick(
        &mut tx,
        owner_id,
        mode,
        req.content_id,
        req.project_id,
        req.question_ids.as_deref(),
        question_count,
    )
    .await?;

    if picks.is_empty() {
        return Err(AppError::Validation(match mode {
            PracticeMode::KnowledgePoint => "该知识点下没有可练习的已审核题目".to_string(),
            PracticeMode::WrongQuestion => "当前没有待重练的错题".to_string(),
            _ => "没有可练习的题目".to_string(),
        }));
    }

    let session = sqlx::query_as::<_, PracticeSessionRow>(sqlx::AssertSqlSafe(format!(
        "INSERT INTO practice_sessions \
         (owner_id, project_id, mode, content_id, total_questions) \
         VALUES ($1, $2, $3, $4, $5) RETURNING {SESSION_COLUMNS}"
    )))
    .bind(owner_id)
    .bind(req.project_id)
    .bind(mode.as_str())
    .bind(req.content_id)
    .bind(picks.len() as i32)
    .fetch_one(&mut *tx)
    .await?;

    for (index, pick) in picks.iter().enumerate() {
        sqlx::query(
            "INSERT INTO practice_answers \
             (practice_session_id, question_id, question_version_id, sequence_no) \
             VALUES ($1, $2, $3, $4)",
        )
        .bind(session.id)
        .bind(pick.question_id)
        .bind(pick.version_id)
        .bind((index + 1) as i16)
        .execute(&mut *tx)
        .await?;
    }

    let questions = picks
        .iter()
        .enumerate()
        .map(|(index, pick)| question_to_dto(pick, (index + 1) as i16))
        .collect::<AppResult<Vec<_>>>()?;

    tx.commit().await?;

    Ok(PracticeStartData {
        session: session_to_dto(&session)?,
        questions,
    })
}

// ==================== 提交单题 ====================

pub async fn submit_answer(
    pool: &PgPool,
    owner_id: Uuid,
    session_id: Uuid,
    req: &SubmitAnswerRequest,
) -> AppResult<SubmitAnswerResultDto> {
    if let Some(duration) = req.duration_seconds
        && duration < 0
    {
        return Err(AppError::Validation(
            "duration_seconds 不能为负数".to_string(),
        ));
    }

    let mut tx = pool.begin().await?;

    let session = lock_session(&mut tx, owner_id, session_id).await?;
    if PracticeSessionStatus::parse(&session.status)? != PracticeSessionStatus::InProgress {
        return Err(AppError::Conflict("会话已交卷，不能继续作答".to_string()));
    }

    let locked = sqlx::query_as::<_, AnswerLockRow>(
        "SELECT pa.id AS answer_id, pa.question_version_id, pa.answered_at, \
                q.question_type, q.archived_at, v.answer_payload, v.analysis \
         FROM practice_answers pa \
         JOIN questions q ON q.id = pa.question_id \
         JOIN question_versions v ON v.id = pa.question_version_id \
         WHERE pa.practice_session_id = $1 AND pa.question_id = $2 \
         FOR UPDATE OF pa",
    )
    .bind(session_id)
    .bind(req.question_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("该题不在本次练习中".to_string()))?;

    if locked.answered_at.is_some() {
        return Err(AppError::Conflict("该题已提交，不能重复作答".to_string()));
    }
    if locked.archived_at.is_some() {
        return Err(AppError::Conflict("题目已归档，不能继续作答".to_string()));
    }

    let question_type = QuestionType::parse(&locked.question_type)?;
    let answer_key = crate::modules::question::rules::parse_answer_key_from_db(
        question_type,
        &locked.answer_payload,
    )?;
    let graded =
        grading::grade(question_type, &answer_key, &req.answer).map_err(AppError::Validation)?;

    sqlx::query(
        "UPDATE practice_answers SET \
         user_answer = $1, score = CAST($2 AS NUMERIC), max_score = CAST($3 AS NUMERIC), \
         is_correct = $4, graded_by = 'auto', answered_at = now(), duration_seconds = $5 \
         WHERE id = $6",
    )
    .bind(&req.answer)
    .bind(graded.score)
    .bind(graded.max_score)
    .bind(graded.is_correct)
    .bind(req.duration_seconds)
    .bind(locked.answer_id)
    .execute(&mut *tx)
    .await?;

    let counts = sqlx::query(
        "UPDATE practice_sessions SET \
         answered_count = answered_count + 1, \
         correct_count = correct_count + CASE WHEN $1 THEN 1 ELSE 0 END \
         WHERE id = $2 RETURNING answered_count, correct_count",
    )
    .bind(graded.is_correct)
    .bind(session_id)
    .fetch_one(&mut *tx)
    .await?;

    if graded.is_correct {
        if let Some(project_id) = session.project_id {
            sqlx::query(
                "UPDATE wrong_question_states SET \
                 consecutive_correct = consecutive_correct + 1, updated_at = now() \
                 WHERE owner_id = $1 AND project_id = $2 AND question_id = $3 AND status = 'active'",
            )
            .bind(owner_id)
            .bind(project_id)
            .bind(req.question_id)
            .execute(&mut *tx)
            .await?;
        } else {
            sqlx::query(
                "UPDATE wrong_question_states SET \
                 consecutive_correct = consecutive_correct + 1, updated_at = now() \
                 WHERE owner_id = $1 AND project_id IS NULL AND question_id = $2 AND status = 'active'",
            )
            .bind(owner_id)
            .bind(req.question_id)
            .execute(&mut *tx)
            .await?;
        }
    } else if let Some(project_id) = session.project_id {
        sqlx::query(
            "INSERT INTO wrong_question_states \
             (owner_id, project_id, question_id, wrong_count, consecutive_correct, status, last_wrong_at) \
             VALUES ($1, $2, $3, 1, 0, 'active', now()) \
             ON CONFLICT (owner_id, project_id, question_id) WHERE project_id IS NOT NULL \
             DO UPDATE SET wrong_count = wrong_question_states.wrong_count + 1, \
                           consecutive_correct = 0, status = 'active', mastered_at = NULL, \
                           last_wrong_at = now(), updated_at = now()",
        )
        .bind(owner_id)
        .bind(project_id)
        .bind(req.question_id)
        .execute(&mut *tx)
        .await?;
    } else {
        sqlx::query(
            "INSERT INTO wrong_question_states \
             (owner_id, project_id, question_id, wrong_count, consecutive_correct, status, last_wrong_at) \
             VALUES ($1, NULL, $2, 1, 0, 'active', now()) \
             ON CONFLICT (owner_id, question_id) WHERE project_id IS NULL \
             DO UPDATE SET wrong_count = wrong_question_states.wrong_count + 1, \
                           consecutive_correct = 0, status = 'active', mastered_at = NULL, \
                           last_wrong_at = now(), updated_at = now()",
        )
        .bind(owner_id)
        .bind(req.question_id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(SubmitAnswerResultDto {
        question_id: req.question_id,
        is_correct: graded.is_correct,
        score: graded.score,
        max_score: graded.max_score,
        graded_by: PracticeGradedBy::Auto,
        correct_answer: locked.answer_payload,
        analysis: locked.analysis,
        answered_count: counts.get("answered_count"),
        correct_count: counts.get("correct_count"),
        session_status: PracticeSessionStatus::InProgress,
    })
}

// ==================== 交卷 ====================

pub async fn submit(
    pool: &PgPool,
    owner_id: Uuid,
    session_id: Uuid,
) -> AppResult<PracticeSessionDto> {
    let mut tx = pool.begin().await?;
    let session = lock_session(&mut tx, owner_id, session_id).await?;
    if PracticeSessionStatus::parse(&session.status)? != PracticeSessionStatus::InProgress {
        return Err(AppError::Conflict("会话已交卷".to_string()));
    }

    let finished = sqlx::query_as::<_, PracticeSessionRow>(sqlx::AssertSqlSafe(format!(
        "UPDATE practice_sessions SET status = 'completed', finished_at = now() \
         WHERE id = $1 RETURNING {SESSION_COLUMNS}"
    )))
    .bind(session_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    session_to_dto(&finished)
}

// ==================== 结果 ====================

pub async fn fetch_result(
    conn: &mut PgConnection,
    owner_id: Uuid,
    session_id: Uuid,
) -> AppResult<PracticeResultData> {
    let session = fetch_session(conn, owner_id, session_id).await?;
    let answers = sqlx::query_as::<_, AnswerDetailRow>(
        "SELECT pa.question_id, pa.question_version_id, pa.sequence_no, pa.user_answer, \
                pa.score::float8 AS score, pa.max_score::float8 AS max_score, pa.is_correct, \
                pa.graded_by, pa.answered_at, pa.duration_seconds, \
                q.question_type, v.stem, v.answer_payload, v.analysis \
         FROM practice_answers pa \
         JOIN questions q ON q.id = pa.question_id \
         JOIN question_versions v ON v.id = pa.question_version_id \
         WHERE pa.practice_session_id = $1 \
         ORDER BY pa.sequence_no",
    )
    .bind(session_id)
    .fetch_all(&mut *conn)
    .await?;

    let version_ids: Vec<Uuid> = answers
        .iter()
        .map(|answer| answer.question_version_id)
        .collect();
    let question_ids: Vec<Uuid> = answers.iter().map(|answer| answer.question_id).collect();

    let mut options = load_result_options(conn, &version_ids).await?;
    let mut knowledge_points = load_result_knowledge_points(conn, &question_ids).await?;

    let answers = answers
        .into_iter()
        .map(|answer| {
            let answered = answer.answered_at.is_some();
            let options = options
                .remove(&answer.question_version_id)
                .unwrap_or_default()
                .into_iter()
                .map(|row| PracticeOptionDto {
                    option_key: row.option_key,
                    content: row.content,
                    sequence_no: row.sequence_no,
                    is_correct: Some(row.is_correct),
                })
                .collect();
            let graded_by = match answer.graded_by.as_deref() {
                Some(value) => Some(PracticeGradedBy::parse(value)?),
                None => None,
            };
            Ok(PracticeAnswerDetailDto {
                question_id: answer.question_id,
                version_id: answer.question_version_id,
                sequence_no: answer.sequence_no,
                question_type: QuestionType::parse(&answer.question_type)?,
                stem: answer.stem,
                options,
                knowledge_point_ids: knowledge_points
                    .remove(&answer.question_id)
                    .unwrap_or_default(),
                user_answer: answer.user_answer.unwrap_or(serde_json::Value::Null),
                // 未作答的题不下发正确答案，否则练习中可通过结果接口提前看答案
                correct_answer: if answered {
                    answer.answer_payload
                } else {
                    serde_json::Value::Null
                },
                is_correct: answer.is_correct,
                score: answer.score,
                max_score: answer.max_score,
                graded_by,
                analysis: if answered { answer.analysis } else { None },
                answered_at: answer.answered_at,
                duration_seconds: answer.duration_seconds,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;

    Ok(PracticeResultData {
        session: session_to_dto(&session)?,
        answers,
    })
}

// ==================== 历史 ====================

pub async fn list(
    conn: &mut PgConnection,
    owner_id: Uuid,
    query: &PracticeSessionQuery,
) -> AppResult<PracticeSessionListData> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query
        .page_size
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let offset = (page - 1) * page_size;

    let status = query
        .status
        .as_deref()
        .map(|value| PracticeSessionStatus::parse(value.trim()))
        .transpose()
        .map_err(|_| AppError::Validation("未知的会话状态".to_string()))?
        .map(|value| value.as_str().to_string());
    let mode = query
        .mode
        .as_deref()
        .map(parse_mode)
        .transpose()?
        .map(|value| value.as_str().to_string());

    const WHERE: &str = "WHERE owner_id = $1 \
        AND ($2::text IS NULL OR status = $2) \
        AND ($3::text IS NULL OR mode = $3) \
        AND ($4::uuid IS NULL OR project_id = $4) \
        AND ($5::uuid IS NULL OR content_id = $5)";

    let count_sql = format!("SELECT COUNT(*) FROM practice_sessions {WHERE}");
    let total: i64 = bind_filters(
        sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql)),
        owner_id,
        status.as_deref(),
        mode.as_deref(),
        query.project_id,
        query.content_id,
    )
    .fetch_one(&mut *conn)
    .await?;

    let list_sql = format!(
        "SELECT {SESSION_COLUMNS} FROM practice_sessions {WHERE} \
         ORDER BY started_at DESC, id DESC LIMIT {page_size} OFFSET {offset}"
    );
    let mut list = bind_row_filters(
        sqlx::query_as(sqlx::AssertSqlSafe(list_sql)),
        owner_id,
        status.as_deref(),
        mode.as_deref(),
        query.project_id,
        query.content_id,
    )
    .fetch_all(&mut *conn)
    .await?;

    list.drain(..)
        .map(|row| session_to_dto(&row))
        .collect::<AppResult<Vec<_>>>()
        .map(|items| PracticeSessionListData { items, total })
}

// ==================== 读取辅助 ====================

async fn lock_session(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    session_id: Uuid,
) -> AppResult<PracticeSessionRow> {
    let sql = format!(
        "SELECT {SESSION_COLUMNS} FROM practice_sessions \
         WHERE id = $1 AND owner_id = $2 FOR UPDATE"
    );
    sqlx::query_as::<_, PracticeSessionRow>(sqlx::AssertSqlSafe(sql))
        .bind(session_id)
        .bind(owner_id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| AppError::NotFound("练习会话不存在".to_string()))
}

async fn fetch_session(
    conn: &mut PgConnection,
    owner_id: Uuid,
    session_id: Uuid,
) -> AppResult<PracticeSessionRow> {
    let sql =
        format!("SELECT {SESSION_COLUMNS} FROM practice_sessions WHERE id = $1 AND owner_id = $2");
    sqlx::query_as::<_, PracticeSessionRow>(sqlx::AssertSqlSafe(sql))
        .bind(session_id)
        .bind(owner_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| AppError::NotFound("练习会话不存在".to_string()))
}

async fn ensure_project_owned(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<()> {
    let found: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM learning_projects WHERE id = $1 AND owner_id = $2)",
    )
    .bind(project_id)
    .bind(owner_id)
    .fetch_one(&mut **tx)
    .await?;
    if !found {
        return Err(AppError::NotFound("项目不存在或不属于当前用户".to_string()));
    }
    Ok(())
}

async fn ensure_content_owned(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    content_id: Uuid,
) -> AppResult<()> {
    let found: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM learning_contents WHERE id = $1 AND owner_id = $2)",
    )
    .bind(content_id)
    .bind(owner_id)
    .fetch_one(&mut **tx)
    .await?;
    if !found {
        return Err(AppError::NotFound(
            "学习内容不存在或不属于当前用户".to_string(),
        ));
    }
    Ok(())
}

async fn load_result_options(
    conn: &mut PgConnection,
    version_ids: &[Uuid],
) -> AppResult<HashMap<Uuid, Vec<PracticeOptionRow>>> {
    if version_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, PracticeOptionRow>(
        "SELECT question_version_id, option_key, content, sequence_no, is_correct \
         FROM question_options WHERE question_version_id = ANY($1) \
         ORDER BY question_version_id, sequence_no",
    )
    .bind(version_ids)
    .fetch_all(&mut *conn)
    .await?;

    let mut grouped: HashMap<Uuid, Vec<PracticeOptionRow>> = HashMap::new();
    for row in rows {
        grouped
            .entry(row.question_version_id)
            .or_default()
            .push(row);
    }
    Ok(grouped)
}

async fn load_result_knowledge_points(
    conn: &mut PgConnection,
    question_ids: &[Uuid],
) -> AppResult<HashMap<Uuid, Vec<Uuid>>> {
    if question_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, PracticeKnowledgePointRow>(
        "SELECT question_id, content_id FROM question_knowledge_points \
         WHERE question_id = ANY($1) ORDER BY is_primary DESC, created_at ASC",
    )
    .bind(question_ids)
    .fetch_all(&mut *conn)
    .await?;

    let mut grouped: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for row in rows {
        grouped
            .entry(row.question_id)
            .or_default()
            .push(row.content_id);
    }
    Ok(grouped)
}

// ==================== 行转换与解析 ====================

fn parse_mode(value: &str) -> AppResult<PracticeMode> {
    PracticeMode::parse(value.trim())
        .map_err(|_| AppError::Validation(format!("未知练习模式: {}", value.trim())))
}

fn ensure_phase1_mode(mode: PracticeMode) -> AppResult<()> {
    match mode {
        PracticeMode::KnowledgePoint
        | PracticeMode::Random
        | PracticeMode::WrongQuestion
        | PracticeMode::Custom => Ok(()),
        other => Err(AppError::Validation(format!(
            "练习模式 {} 将在后续阶段开放",
            other.as_str()
        ))),
    }
}

fn session_to_dto(row: &PracticeSessionRow) -> AppResult<PracticeSessionDto> {
    Ok(PracticeSessionDto {
        id: row.id,
        mode: PracticeMode::parse(&row.mode)?,
        project_id: row.project_id,
        content_id: row.content_id,
        time_limit_seconds: row.time_limit_seconds,
        status: PracticeSessionStatus::parse(&row.status)?,
        started_at: row.started_at,
        finished_at: row.finished_at,
        total_questions: row.total_questions,
        answered_count: row.answered_count,
        correct_count: row.correct_count,
        learning_session_id: row.learning_session_id,
    })
}

fn question_to_dto(pick: &SelectedQuestion, sequence_no: i16) -> AppResult<PracticeQuestionDto> {
    Ok(PracticeQuestionDto {
        question_id: pick.question_id,
        version_id: pick.version_id,
        sequence_no,
        question_type: QuestionType::parse(&pick.question_type)?,
        stem: pick.stem.clone(),
        options: pick
            .options
            .iter()
            .map(|option| PracticeOptionDto {
                option_key: option.option_key.clone(),
                content: option.content.clone(),
                sequence_no: option.sequence_no,
                is_correct: None,
            })
            .collect(),
        knowledge_point_ids: pick.knowledge_point_ids.clone(),
    })
}

fn bind_filters<'q>(
    query: sqlx::query::QueryScalar<'q, Postgres, i64, sqlx::postgres::PgArguments>,
    owner_id: Uuid,
    status: Option<&'q str>,
    mode: Option<&'q str>,
    project_id: Option<Uuid>,
    content_id: Option<Uuid>,
) -> sqlx::query::QueryScalar<'q, Postgres, i64, sqlx::postgres::PgArguments> {
    query
        .bind(owner_id)
        .bind(status)
        .bind(mode)
        .bind(project_id)
        .bind(content_id)
}

fn bind_row_filters<'q>(
    query: sqlx::query::QueryAs<'q, Postgres, PracticeSessionRow, sqlx::postgres::PgArguments>,
    owner_id: Uuid,
    status: Option<&'q str>,
    mode: Option<&'q str>,
    project_id: Option<Uuid>,
    content_id: Option<Uuid>,
) -> sqlx::query::QueryAs<'q, Postgres, PracticeSessionRow, sqlx::postgres::PgArguments> {
    query
        .bind(owner_id)
        .bind(status)
        .bind(mode)
        .bind(project_id)
        .bind(content_id)
}
