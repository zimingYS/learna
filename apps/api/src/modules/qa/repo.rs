use chrono::{DateTime, NaiveDate, Utc};
use sqlx::types::Json;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::model::{
    AbilityEvidenceRow, AttachmentRefRow, KbDocRefRow, MaterialRef, QuestionAttempt,
    QuestionLockRow, QuestionRow,
};

const QUESTION_SELECT: &str = "SELECT q.id, q.project_id, p.name AS project_name, q.task_id, \
        t.title AS task_title, q.question, q.attempted_methods, q.status, q.answer_explanation, \
        q.verification_question, q.verification_note, q.material_refs, q.created_at, q.updated_at, \
        q.resolved_at \
 FROM learning_questions q \
 JOIN projects p ON p.id = q.project_id AND p.user_id = q.user_id \
 LEFT JOIN tasks t ON t.id = q.task_id AND t.user_id = q.user_id ";

pub async fn list_questions(
    pool: &PgPool,
    user_id: Uuid,
    status: Option<&str>,
    project_id: Option<Uuid>,
) -> Result<Vec<QuestionRow>, sqlx::Error> {
    let query = format!(
        "{QUESTION_SELECT} WHERE q.user_id = $1 \
         AND ($2::text IS NULL OR q.status = $2) \
         AND ($3::uuid IS NULL OR q.project_id = $3) \
         ORDER BY CASE WHEN q.status = 'open' THEN 0 ELSE 1 END, \
         CASE WHEN q.status = 'open' THEN q.created_at END DESC, q.resolved_at DESC NULLS LAST, \
         q.updated_at DESC"
    );
    sqlx::query_as::<_, QuestionRow>(sqlx::AssertSqlSafe(query))
        .bind(user_id)
        .bind(status)
        .bind(project_id)
        .fetch_all(pool)
        .await
}

pub async fn find_question(
    pool: &PgPool,
    user_id: Uuid,
    question_id: Uuid,
) -> Result<Option<QuestionRow>, sqlx::Error> {
    let query = format!("{QUESTION_SELECT} WHERE q.user_id = $1 AND q.id = $2");
    sqlx::query_as::<_, QuestionRow>(sqlx::AssertSqlSafe(query))
        .bind(user_id)
        .bind(question_id)
        .fetch_optional(pool)
        .await
}

pub async fn list_attempts(
    pool: &PgPool,
    user_id: Uuid,
    question_id: Uuid,
) -> Result<Vec<QuestionAttempt>, sqlx::Error> {
    sqlx::query_as::<_, QuestionAttempt>(
        "SELECT a.id, a.note, a.created_at FROM learning_question_attempts a \
         JOIN learning_questions q ON q.id = a.question_id AND q.user_id = a.user_id \
         WHERE a.user_id = $1 AND a.question_id = $2 ORDER BY a.created_at, a.id",
    )
    .bind(user_id)
    .bind(question_id)
    .fetch_all(pool)
    .await
}

pub async fn list_evidence(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Option<Uuid>,
) -> Result<Vec<AbilityEvidenceRow>, sqlx::Error> {
    sqlx::query_as::<_, AbilityEvidenceRow>(
        "SELECT e.id, e.project_id, p.name AS project_name, e.task_id, e.question_id, e.kind, \
         e.description, e.created_at \
         FROM ability_evidence e \
         JOIN projects p ON p.id = e.project_id AND p.user_id = e.user_id \
         WHERE e.user_id = $1 AND ($2::uuid IS NULL OR e.project_id = $2) \
         ORDER BY e.created_at DESC LIMIT 100",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_question(
    pool: &PgPool,
    id: Uuid,
    user_id: Uuid,
    project_id: Uuid,
    task_id: Option<Uuid>,
    question: &str,
    attempted_methods: &str,
    material_refs: &[MaterialRef],
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO learning_questions (id, user_id, project_id, task_id, question, \
         attempted_methods, material_refs, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $8)",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(task_id)
    .bind(question)
    .bind(attempted_methods)
    .bind(Json(material_refs.to_vec()))
    .bind(now)
    .execute(pool)
    .await
    .map(|_| ())
}

pub async fn insert_attempt(
    pool: &PgPool,
    id: Uuid,
    user_id: Uuid,
    question_id: Uuid,
    note: &str,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO learning_question_attempts (id, user_id, question_id, note, created_at) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(user_id)
    .bind(question_id)
    .bind(note)
    .bind(now)
    .execute(pool)
    .await
    .map(|_| ())
}

pub async fn touch_question(
    pool: &PgPool,
    user_id: Uuid,
    question_id: Uuid,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE learning_questions SET updated_at = $3 WHERE id = $1 AND user_id = $2")
        .bind(question_id)
        .bind(user_id)
        .bind(now)
        .execute(pool)
        .await
        .map(|_| ())
}

pub async fn update_materials(
    pool: &PgPool,
    user_id: Uuid,
    question_id: Uuid,
    material_refs: &[MaterialRef],
    now: DateTime<Utc>,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "UPDATE learning_questions SET material_refs = $3, updated_at = $4 \
         WHERE id = $1 AND user_id = $2",
    )
    .bind(question_id)
    .bind(user_id)
    .bind(Json(material_refs.to_vec()))
    .bind(now)
    .execute(pool)
    .await
    .map(|result| result.rows_affected())
}

pub async fn lock_question_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    question_id: Uuid,
) -> Result<Option<QuestionLockRow>, sqlx::Error> {
    sqlx::query_as::<_, QuestionLockRow>(
        "SELECT project_id, task_id, status FROM learning_questions \
         WHERE id = $1 AND user_id = $2 FOR UPDATE",
    )
    .bind(question_id)
    .bind(user_id)
    .fetch_optional(connection)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn resolve_question_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    question_id: Uuid,
    answer_explanation: &str,
    verification_question: &str,
    verification_note: &str,
    now: DateTime<Utc>,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "UPDATE learning_questions SET status = 'resolved', answer_explanation = $3, \
         verification_question = $4, verification_note = $5, resolved_at = $6, updated_at = $6 \
         WHERE id = $1 AND user_id = $2 AND status = 'open'",
    )
    .bind(question_id)
    .bind(user_id)
    .bind(answer_explanation)
    .bind(verification_question)
    .bind(verification_note)
    .bind(now)
    .execute(connection)
    .await
    .map(|result| result.rows_affected())
}

pub async fn reopen_question_tx(
    connection: &mut PgConnection,
    user_id: Uuid,
    question_id: Uuid,
    now: DateTime<Utc>,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "UPDATE learning_questions SET status = 'open', resolved_at = NULL, updated_at = $3 \
         WHERE id = $1 AND user_id = $2 AND status = 'resolved'",
    )
    .bind(question_id)
    .bind(user_id)
    .bind(now)
    .execute(connection)
    .await
    .map(|result| result.rows_affected())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_evidence_tx(
    connection: &mut PgConnection,
    id: Uuid,
    user_id: Uuid,
    project_id: Uuid,
    task_id: Option<Uuid>,
    question_id: Uuid,
    kind: &str,
    description: &str,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO ability_evidence (id, user_id, project_id, task_id, question_id, kind, \
         description, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(task_id)
    .bind(question_id)
    .bind(kind)
    .bind(description)
    .bind(now)
    .execute(connection)
    .await
    .map(|_| ())
}

pub async fn find_kb_document(
    pool: &PgPool,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<Option<KbDocRefRow>, sqlx::Error> {
    sqlx::query_as::<_, KbDocRefRow>(
        "SELECT d.title, d.project_id, v.version \
         FROM kb_documents d \
         LEFT JOIN kb_document_versions v ON v.id = d.current_version_id AND v.document_id = d.id \
         WHERE d.id = $1 AND d.user_id = $2 AND d.deleted_at IS NULL",
    )
    .bind(document_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn find_attachment(
    pool: &PgPool,
    user_id: Uuid,
    attachment_id: Uuid,
) -> Result<Option<AttachmentRefRow>, sqlx::Error> {
    sqlx::query_as::<_, AttachmentRefRow>(
        "SELECT file_name, project_id FROM attachments \
         WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL",
    )
    .bind(attachment_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn qa_mode_for_date(
    pool: &PgPool,
    user_id: Uuid,
    learning_date: NaiveDate,
) -> Result<bool, sqlx::Error> {
    let mode: Option<bool> = sqlx::query_scalar(
        "SELECT qa_mode FROM learning_day_modes WHERE user_id = $1 AND learning_date = $2",
    )
    .bind(user_id)
    .bind(learning_date)
    .fetch_optional(pool)
    .await?;
    Ok(mode.unwrap_or(false))
}

pub async fn set_qa_mode(
    pool: &PgPool,
    user_id: Uuid,
    learning_date: NaiveDate,
    enabled: bool,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO learning_day_modes (user_id, learning_date, qa_mode, updated_at) \
         VALUES ($1, $2, $3, $4) \
         ON CONFLICT (user_id, learning_date) \
         DO UPDATE SET qa_mode = EXCLUDED.qa_mode, updated_at = EXCLUDED.updated_at",
    )
    .bind(user_id)
    .bind(learning_date)
    .bind(enabled)
    .bind(now)
    .execute(pool)
    .await
    .map(|_| ())
}

pub async fn count_open_questions(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Option<Uuid>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM learning_questions \
         WHERE user_id = $1 AND status = 'open' AND ($2::uuid IS NULL OR project_id = $2)",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_one(pool)
    .await
}
