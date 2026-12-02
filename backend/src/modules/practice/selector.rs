//! 练习抽题策略：按模式选择题目并锁定当前版本。
//!
//! 抽题只读 `questions` / `question_versions` / `question_options` /
//! `question_knowledge_points` / `project_contents` / `wrong_question_states`，不写任何表。

use std::collections::HashMap;

use sqlx::PgConnection;
use uuid::Uuid;

use super::dto::{CustomPickRow, PracticeKnowledgePointRow, PracticeOptionRow, QuestionPickRow};
use crate::shared::enums::PracticeMode;
use crate::shared::{AppError, AppResult};

/// 选中的题目（含选项与知识点，供会话预置）。
#[derive(Debug, Clone)]
pub struct SelectedQuestion {
    pub question_id: Uuid,
    pub version_id: Uuid,
    pub question_type: String,
    pub stem: String,
    pub options: Vec<PracticeOptionRow>,
    pub knowledge_point_ids: Vec<Uuid>,
}

/// 按模式抽题；结果为空由调用方转 422。
///
/// `knowledge_point` / `random` 只抽 `approved` 且未归档题；
/// `custom` 允许未审核题（临时练习），但已归档题返回 422；
/// `wrong_question` 从 active 错题状态抽题，不限制审核状态。
///
/// `project_id` 存在时按项目题池过滤：`random` 只抽知识点内容已关联到该项目的题，
/// `knowledge_point` 要求 `content_id` 已关联到该项目；`custom` / `question_set`
/// 保持显式题目语义，不做内容过滤。
#[allow(clippy::too_many_arguments)]
pub async fn pick(
    conn: &mut PgConnection,
    owner_id: Uuid,
    mode: PracticeMode,
    content_id: Option<Uuid>,
    project_id: Option<Uuid>,
    question_set_id: Option<Uuid>,
    question_ids: Option<&[Uuid]>,
    question_count: i64,
) -> AppResult<Vec<SelectedQuestion>> {
    let picks = match mode {
        PracticeMode::KnowledgePoint => {
            let content_id = content_id.ok_or_else(|| {
                AppError::Validation("知识点专项练习必须提供 content_id".to_string())
            })?;
            sqlx::query_as::<_, QuestionPickRow>(
                "SELECT q.id AS question_id, v.id AS version_id, q.question_type, v.stem \
                 FROM questions q \
                 JOIN LATERAL ( \
                     SELECT id, stem FROM question_versions \
                     WHERE question_id = q.id ORDER BY version_no DESC LIMIT 1 \
                 ) v ON true \
                 WHERE q.owner_id = $1 AND q.review_status = 'approved' AND q.archived_at IS NULL \
                   AND EXISTS ( \
                       SELECT 1 FROM question_knowledge_points qkp \
                       WHERE qkp.question_id = q.id AND qkp.content_id = $2 \
                   ) \
                   AND ($3::uuid IS NULL OR EXISTS ( \
                       SELECT 1 FROM project_contents pc \
                       WHERE pc.project_id = $3 AND pc.content_id = $2 \
                   )) \
                 ORDER BY random() LIMIT $4",
            )
            .bind(owner_id)
            .bind(content_id)
            .bind(project_id)
            .bind(question_count)
            .fetch_all(&mut *conn)
            .await?
        }
        PracticeMode::Random => {
            sqlx::query_as::<_, QuestionPickRow>(
                "SELECT q.id AS question_id, v.id AS version_id, q.question_type, v.stem \
                 FROM questions q \
                 JOIN LATERAL ( \
                     SELECT id, stem FROM question_versions \
                     WHERE question_id = q.id ORDER BY version_no DESC LIMIT 1 \
                 ) v ON true \
                 WHERE q.owner_id = $1 AND q.review_status = 'approved' AND q.archived_at IS NULL \
                   AND ($2::uuid IS NULL OR EXISTS ( \
                       SELECT 1 FROM question_knowledge_points qkp \
                       JOIN project_contents pc ON pc.content_id = qkp.content_id \
                       WHERE qkp.question_id = q.id AND pc.project_id = $2 \
                   )) \
                 ORDER BY random() LIMIT $3",
            )
            .bind(owner_id)
            .bind(project_id)
            .bind(question_count)
            .fetch_all(&mut *conn)
            .await?
        }
        PracticeMode::WrongQuestion => {
            sqlx::query_as::<_, QuestionPickRow>(
                "SELECT q.id AS question_id, v.id AS version_id, q.question_type, v.stem \
                 FROM questions q \
                 JOIN LATERAL ( \
                     SELECT id, stem FROM question_versions \
                     WHERE question_id = q.id ORDER BY version_no DESC LIMIT 1 \
                 ) v ON true \
                 JOIN LATERAL ( \
                     SELECT w.last_wrong_at, w.wrong_count FROM wrong_question_states w \
                     WHERE w.owner_id = $1 AND w.question_id = q.id AND w.status = 'active' \
                       AND ($2::uuid IS NULL OR w.project_id = $2) \
                     LIMIT 1 \
                 ) w ON true \
                 WHERE q.owner_id = $1 AND q.archived_at IS NULL \
                 ORDER BY w.last_wrong_at DESC NULLS LAST, w.wrong_count DESC \
                 LIMIT $3",
            )
            .bind(owner_id)
            .bind(project_id)
            .bind(question_count)
            .fetch_all(&mut *conn)
            .await?
        }
        PracticeMode::Custom => {
            let ids = question_ids.ok_or_else(|| {
                AppError::Validation("自定义练习必须提供 question_ids".to_string())
            })?;
            pick_custom(conn, owner_id, ids).await?
        }
        PracticeMode::QuestionSet => {
            let set_id = question_set_id.ok_or_else(|| {
                AppError::Validation("题组练习必须提供 question_set_id".to_string())
            })?;
            pick_set(conn, owner_id, set_id).await?
        }
        PracticeMode::Timed => {
            if let Some(set_id) = question_set_id {
                pick_set(conn, owner_id, set_id).await?
            } else {
                let ids = question_ids.ok_or_else(|| {
                    AppError::Validation(
                        "限时测试必须提供 question_set_id 或 question_ids".to_string(),
                    )
                })?;
                pick_custom(conn, owner_id, ids).await?
            }
        }
    };

    hydrate(conn, picks).await
}

async fn pick_custom(
    conn: &mut PgConnection,
    owner_id: Uuid,
    ids: &[Uuid],
) -> AppResult<Vec<QuestionPickRow>> {
    let rows = sqlx::query_as::<_, CustomPickRow>(
        "SELECT q.id AS question_id, v.id AS version_id, q.question_type, v.stem, q.archived_at \
         FROM questions q \
         JOIN LATERAL ( \
             SELECT id, stem FROM question_versions \
             WHERE question_id = q.id ORDER BY version_no DESC LIMIT 1 \
         ) v ON true \
         WHERE q.owner_id = $1 AND q.id = ANY($2)",
    )
    .bind(owner_id)
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;

    if rows.len() != ids.len() {
        return Err(AppError::NotFound(
            "部分题目不存在或不属于当前用户".to_string(),
        ));
    }
    if rows.iter().any(|row| row.archived_at.is_some()) {
        return Err(AppError::Validation("已归档题目不能用于练习".to_string()));
    }

    let by_id: HashMap<Uuid, CustomPickRow> =
        rows.into_iter().map(|row| (row.question_id, row)).collect();
    ids.iter()
        .map(|id| {
            let row = by_id
                .get(id)
                .ok_or_else(|| AppError::NotFound("部分题目不存在".to_string()))?;
            Ok(QuestionPickRow {
                question_id: row.question_id,
                version_id: row.version_id,
                question_type: row.question_type.clone(),
                stem: row.stem.clone(),
            })
        })
        .collect()
}

async fn pick_set(
    conn: &mut PgConnection,
    owner_id: Uuid,
    set_id: Uuid,
) -> AppResult<Vec<QuestionPickRow>> {
    let rows = sqlx::query_as::<_, QuestionPickRow>(
        "SELECT q.id AS question_id, v.id AS version_id, q.question_type, v.stem \
         FROM question_set_items qsi \
         JOIN questions q ON q.id = qsi.question_id \
         JOIN LATERAL ( \
             SELECT id, stem FROM question_versions \
             WHERE question_id = q.id ORDER BY version_no DESC LIMIT 1 \
         ) v ON true \
         WHERE qsi.question_set_id = $1 AND q.owner_id = $2 AND q.archived_at IS NULL \
         ORDER BY qsi.sequence_no",
    )
    .bind(set_id)
    .bind(owner_id)
    .fetch_all(&mut *conn)
    .await?;

    Ok(rows)
}

async fn hydrate(
    conn: &mut PgConnection,
    picks: Vec<QuestionPickRow>,
) -> AppResult<Vec<SelectedQuestion>> {
    if picks.is_empty() {
        return Ok(Vec::new());
    }

    let version_ids: Vec<Uuid> = picks.iter().map(|pick| pick.version_id).collect();
    let question_ids: Vec<Uuid> = picks.iter().map(|pick| pick.question_id).collect();

    let option_rows = sqlx::query_as::<_, PracticeOptionRow>(
        "SELECT question_version_id, option_key, content, sequence_no, is_correct \
         FROM question_options WHERE question_version_id = ANY($1) \
         ORDER BY question_version_id, sequence_no",
    )
    .bind(&version_ids)
    .fetch_all(&mut *conn)
    .await?;

    let mut options_by_version: HashMap<Uuid, Vec<PracticeOptionRow>> = HashMap::new();
    for row in option_rows {
        options_by_version
            .entry(row.question_version_id)
            .or_default()
            .push(row);
    }

    let knowledge_rows = sqlx::query_as::<_, PracticeKnowledgePointRow>(
        "SELECT question_id, content_id FROM question_knowledge_points \
         WHERE question_id = ANY($1) ORDER BY is_primary DESC, created_at ASC",
    )
    .bind(&question_ids)
    .fetch_all(&mut *conn)
    .await?;

    let mut knowledge_by_question: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for row in knowledge_rows {
        knowledge_by_question
            .entry(row.question_id)
            .or_default()
            .push(row.content_id);
    }

    Ok(picks
        .into_iter()
        .map(|pick| SelectedQuestion {
            question_id: pick.question_id,
            version_id: pick.version_id,
            question_type: pick.question_type,
            stem: pick.stem,
            options: options_by_version
                .remove(&pick.version_id)
                .unwrap_or_default(),
            knowledge_point_ids: knowledge_by_question
                .remove(&pick.question_id)
                .unwrap_or_default(),
        })
        .collect())
}
