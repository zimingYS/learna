//! AI 生成题的落库入口。
//!
//! 题库域只负责「把已校验的草案写成未确认题目」；调模型与输出校验在 M12 `ai_task`。
//! 全部题目固定 `source=ai_generated`、`review_status=pending_review`，并写一条
//! `null → pending_review / actor=ai` 的审核留痕。未经用户 approve 不得进入正式统计。

use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use super::dto::QuestionDetailDto;
use super::rules::NormalizedOption;
use super::service;
use crate::shared::enums::{QuestionActor, QuestionReviewStatus, QuestionType};
use crate::shared::{AppError, AppResult};

/// 已通过 M12 二次校验、可直接写入的题目草案。
#[derive(Debug, Clone)]
pub struct AiQuestionDraft {
    pub question_type: QuestionType,
    pub stem: String,
    pub answer_payload: Value,
    pub analysis: Option<String>,
    pub difficulty: Option<i16>,
    pub options: Vec<NormalizedOption>,
}

/// 单事务写入整批题目；任一题失败整批回滚，避免留下半批候选。
pub async fn create_pending(
    pool: &PgPool,
    owner_id: Uuid,
    content_ids: &[Uuid],
    model: &str,
    drafts: &[AiQuestionDraft],
) -> AppResult<Vec<QuestionDetailDto>> {
    if drafts.is_empty() {
        return Err(AppError::Upstream(
            "ai-service 未返回任何题目草案".to_string(),
        ));
    }

    let review_reason = format!("ai-generated: {model}")
        .chars()
        .take(500)
        .collect::<String>();

    let mut tx = pool.begin().await?;
    if !content_ids.is_empty() {
        service::ensure_contents_owned(&mut tx, owner_id, content_ids).await?;
    }

    let mut question_ids = Vec::with_capacity(drafts.len());
    for draft in drafts {
        let question_id: Uuid = sqlx::query_scalar(
            "INSERT INTO questions (owner_id, question_type, source, review_status, difficulty) \
             VALUES ($1, $2, 'ai_generated', 'pending_review', $3) RETURNING id",
        )
        .bind(owner_id)
        .bind(draft.question_type.as_str())
        .bind(draft.difficulty)
        .fetch_one(&mut *tx)
        .await?;

        let version_id: Uuid = sqlx::query_scalar(
            "INSERT INTO question_versions \
             (question_id, version_no, stem, answer_payload, answer_schema_version, analysis, created_by) \
             VALUES ($1, 1, $2, $3, 'v1', $4, 'ai') RETURNING id",
        )
        .bind(question_id)
        .bind(&draft.stem)
        .bind(&draft.answer_payload)
        .bind(&draft.analysis)
        .fetch_one(&mut *tx)
        .await?;

        service::insert_options(&mut tx, version_id, &draft.options).await?;
        if !content_ids.is_empty() {
            service::insert_knowledge_points(&mut tx, question_id, content_ids).await?;
        }
        service::insert_review_history(
            &mut tx,
            question_id,
            Some(version_id),
            None,
            QuestionReviewStatus::PendingReview,
            QuestionActor::Ai,
            Some(&review_reason),
        )
        .await?;

        question_ids.push(question_id);
    }
    tx.commit().await?;

    let mut conn = pool.acquire().await?;
    let mut items = Vec::with_capacity(question_ids.len());
    for question_id in question_ids {
        items.push(service::fetch(&mut conn, owner_id, question_id).await?);
    }
    Ok(items)
}
