//! M06 Phase 3：个人总体掌握的聚合与快照维护。
//!
//! `POST /overall-mastery/{content_id}/evaluate` 是唯一写入口：
//! 聚合 → 追加 `overall_mastery_assessments` → UPSERT `overall_mastery`（同事务）。
//! GET 只读快照，不在读路径上做实时聚合。

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::mastery::overall_dto::{
    ContentMetaRow, OverallContextRow, OverallMasteryDetailData, OverallMasteryHistoryItem,
    OverallMasteryHistoryRow, OverallMasteryItem, OverallMasteryListData, OverallMasteryQuery,
    OverallMasteryRow,
};
use crate::modules::mastery::overall_rules::{self, ContextEvidence};
use crate::shared::{AppError, AppResult, ContentType, EvidenceAdequacy};

const SNAPSHOT_COLUMNS: &str = r#"
    om.content_id, lc.title AS content_title, lc.content_type,
    om.latest_assessment_id, om.current_level,
    om.confidence::float8 AS confidence, om.evaluated_at,
    oma.assessment_method, oma.explanation
"#;

/// 重算某个内容的个人总体掌握，并追加历史快照。
pub async fn evaluate(
    pool: &PgPool,
    owner_id: Uuid,
    content_id: Uuid,
) -> AppResult<OverallMasteryItem> {
    let meta = sqlx::query_as::<_, ContentMetaRow>(
        "SELECT title, content_type FROM learning_contents WHERE id = $1 AND owner_id = $2",
    )
    .bind(content_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("学习内容不存在".to_string()))?;

    let rows = sqlx::query_as::<_, OverallContextRow>(
        r#"
        SELECT ma.recognized_level, ma.assessed_at,
               ma.confidence::float8 AS confidence, ma.evidence_adequacy
        FROM project_contents pc
        JOIN learning_projects p ON p.id = pc.project_id
        JOIN LATERAL (
            SELECT recognized_level, assessed_at, confidence, evidence_adequacy
            FROM mastery_assessments
            WHERE project_content_id = pc.id
              AND recognized_level IS NOT NULL
            ORDER BY assessed_at DESC, id DESC
            LIMIT 1
        ) ma ON true
        WHERE pc.content_id = $1
          AND p.owner_id = $2
          AND p.status <> 'deleting'
        "#,
    )
    .bind(content_id)
    .bind(owner_id)
    .fetch_all(pool)
    .await?;

    let contexts = rows
        .into_iter()
        .map(|row| {
            Ok(ContextEvidence {
                level: row.recognized_level,
                assessed_at: row.assessed_at,
                confidence: row.confidence,
                evidence_adequacy: row
                    .evidence_adequacy
                    .as_deref()
                    .map(EvidenceAdequacy::parse)
                    .transpose()?,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;

    let calculation = overall_rules::aggregate(&contexts, Utc::now())
        .ok_or_else(|| AppError::Validation("该内容没有可聚合的项目级认定记录".to_string()))?;

    let mut tx = pool.begin().await?;

    let (assessment_id, evaluated_at) = sqlx::query_as::<_, (Uuid, DateTime<Utc>)>(
        r#"
        INSERT INTO overall_mastery_assessments (
            owner_id, content_id, system_level, confidence,
            assessment_method, evidence_cutoff_at, explanation
        ) VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id, evaluated_at
        "#,
    )
    .bind(owner_id)
    .bind(content_id)
    .bind(calculation.level)
    .bind(calculation.confidence)
    .bind(overall_rules::METHOD)
    .bind(calculation.evidence_cutoff_at)
    .bind(&calculation.explanation)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(format!("insert overall mastery assessment: {e}")))?;

    sqlx::query(
        r#"
        INSERT INTO overall_mastery (
            owner_id, content_id, latest_assessment_id, current_level, confidence, evaluated_at
        ) VALUES ($1, $2, $3, $4, $5, $6)
        ON CONFLICT (owner_id, content_id) DO UPDATE SET
            latest_assessment_id = EXCLUDED.latest_assessment_id,
            current_level = EXCLUDED.current_level,
            confidence = EXCLUDED.confidence,
            evaluated_at = EXCLUDED.evaluated_at
        "#,
    )
    .bind(owner_id)
    .bind(content_id)
    .bind(assessment_id)
    .bind(calculation.level)
    .bind(calculation.confidence)
    .bind(evaluated_at)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(format!("upsert overall mastery: {e}")))?;

    tx.commit().await?;

    Ok(OverallMasteryItem {
        content_id,
        content_title: meta.title,
        content_type: ContentType::parse(&meta.content_type)?,
        latest_assessment_id: assessment_id,
        current_level: calculation.level,
        confidence: calculation.confidence,
        evaluated_at,
        assessment_method: overall_rules::METHOD.to_string(),
        explanation: Some(calculation.explanation),
    })
}

/// 总体掌握列表：读快照，不实时聚合。
pub async fn list(
    pool: &PgPool,
    owner_id: Uuid,
    query: &OverallMasteryQuery,
    limit: i64,
    offset: i64,
) -> AppResult<OverallMasteryListData> {
    let _ = query;

    let sql = format!(
        r#"
        SELECT {SNAPSHOT_COLUMNS}
        FROM overall_mastery om
        JOIN learning_contents lc ON lc.id = om.content_id
        JOIN overall_mastery_assessments oma ON oma.id = om.latest_assessment_id
        WHERE om.owner_id = $1
        ORDER BY om.evaluated_at DESC, om.content_id
        LIMIT $2 OFFSET $3
        "#
    );

    let rows = sqlx::query_as::<_, OverallMasteryRow>(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    let total =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM overall_mastery WHERE owner_id = $1")
            .bind(owner_id)
            .fetch_one(pool)
            .await?;

    let items = rows
        .into_iter()
        .map(OverallMasteryItem::try_from)
        .collect::<AppResult<Vec<_>>>()?;

    Ok(OverallMasteryListData { items, total })
}

/// 单内容总体掌握：当前快照 + 最近 50 次历史。
pub async fn detail(
    pool: &PgPool,
    owner_id: Uuid,
    content_id: Uuid,
) -> AppResult<OverallMasteryDetailData> {
    sqlx::query_as::<_, ContentMetaRow>(
        "SELECT title, content_type FROM learning_contents WHERE id = $1 AND owner_id = $2",
    )
    .bind(content_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("学习内容不存在".to_string()))?;

    let sql = format!(
        r#"
        SELECT {SNAPSHOT_COLUMNS}
        FROM overall_mastery om
        JOIN learning_contents lc ON lc.id = om.content_id
        JOIN overall_mastery_assessments oma ON oma.id = om.latest_assessment_id
        WHERE om.owner_id = $1 AND om.content_id = $2
        "#
    );

    let current = sqlx::query_as::<_, OverallMasteryRow>(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(content_id)
        .fetch_optional(pool)
        .await?
        .map(OverallMasteryItem::try_from)
        .transpose()?;

    let history = sqlx::query_as::<_, OverallMasteryHistoryRow>(
        r#"
        SELECT id, system_level, confidence::float8 AS confidence, assessment_method,
               evidence_cutoff_at, explanation, evaluated_at
        FROM overall_mastery_assessments
        WHERE owner_id = $1 AND content_id = $2
        ORDER BY evaluated_at DESC, id DESC
        LIMIT 50
        "#,
    )
    .bind(owner_id)
    .bind(content_id)
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(OverallMasteryHistoryItem::from)
    .collect();

    Ok(OverallMasteryDetailData { current, history })
}
