use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use super::model::{AnalysisReport, ReportSettings};

#[allow(clippy::too_many_arguments)]
pub async fn insert_report(
    pool: &PgPool,
    id: Uuid,
    user_id: Uuid,
    project_id: Uuid,
    report_type: &str,
    stage_id: Option<Uuid>,
    period_start: NaiveDate,
    period_end: NaiveDate,
    title: &str,
    content_md: &str,
    citations: &serde_json::Value,
    risks: &serde_json::Value,
    ai_generated: bool,
    model: Option<&str>,
    now: DateTime<Utc>,
) -> Result<Option<AnalysisReport>, sqlx::Error> {
    sqlx::query_as::<_, AnalysisReport>(
        "INSERT INTO analysis_reports \
         (id, user_id, project_id, report_type, stage_id, period_start, period_end, title, \
          content_md, citations, risks, ai_generated, model, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $14) \
         ON CONFLICT DO NOTHING \
         RETURNING id, project_id, report_type, stage_id, period_start, period_end, title, \
                   content_md, citations, risks, ai_generated, model, kb_document_id, \
                   created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(project_id)
    .bind(report_type)
    .bind(stage_id)
    .bind(period_start)
    .bind(period_end)
    .bind(title)
    .bind(content_md)
    .bind(citations)
    .bind(risks)
    .bind(ai_generated)
    .bind(model)
    .bind(now)
    .fetch_optional(pool)
    .await
}

pub async fn find_report_period(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    report_type: &str,
    stage_id: Option<Uuid>,
    period_start: NaiveDate,
    period_end: NaiveDate,
) -> Result<Option<AnalysisReport>, sqlx::Error> {
    sqlx::query_as::<_, AnalysisReport>(
        "SELECT id, project_id, report_type, stage_id, period_start, period_end, title, \
                content_md, citations, risks, ai_generated, model, kb_document_id, \
                created_at, updated_at \
         FROM analysis_reports \
         WHERE user_id = $1 AND project_id = $2 AND report_type = $3 \
           AND COALESCE(stage_id, '00000000-0000-0000-0000-000000000000'::uuid) \
             = COALESCE($4, '00000000-0000-0000-0000-000000000000'::uuid) \
           AND period_start = $5 AND period_end = $6",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(report_type)
    .bind(stage_id)
    .bind(period_start)
    .bind(period_end)
    .fetch_optional(pool)
    .await
}

pub async fn set_report_kb_document(
    pool: &PgPool,
    user_id: Uuid,
    report_id: Uuid,
    document_id: Uuid,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE analysis_reports \
         SET kb_document_id = $3, updated_at = $4 \
         WHERE id = $1 AND user_id = $2",
    )
    .bind(report_id)
    .bind(user_id)
    .bind(document_id)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_reports(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<AnalysisReport>, sqlx::Error> {
    sqlx::query_as::<_, AnalysisReport>(
        "SELECT id, project_id, report_type, stage_id, period_start, period_end, title, \
                content_md, citations, risks, ai_generated, model, kb_document_id, \
                created_at, updated_at \
         FROM analysis_reports \
         WHERE user_id = $1 AND project_id = $2 \
         ORDER BY period_end DESC, created_at DESC, id DESC",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await
}

pub async fn find_report(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    report_id: Uuid,
) -> Result<Option<AnalysisReport>, sqlx::Error> {
    sqlx::query_as::<_, AnalysisReport>(
        "SELECT id, project_id, report_type, stage_id, period_start, period_end, title, \
                content_md, citations, risks, ai_generated, model, kb_document_id, \
                created_at, updated_at \
         FROM analysis_reports \
         WHERE user_id = $1 AND project_id = $2 AND id = $3",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(report_id)
    .fetch_optional(pool)
    .await
}

pub async fn get_settings(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<ReportSettings>, sqlx::Error> {
    let enabled: Option<bool> = sqlx::query_scalar(
        "SELECT weekly_enabled FROM project_report_settings WHERE project_id = $1 AND user_id = $2",
    )
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(enabled
        .or(Some(false))
        .map(|weekly_enabled| ReportSettings {
            project_id,
            weekly_enabled,
        }))
}

pub async fn upsert_settings(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    weekly_enabled: bool,
    now: DateTime<Utc>,
) -> Result<ReportSettings, sqlx::Error> {
    sqlx::query(
        "INSERT INTO project_report_settings (project_id, user_id, weekly_enabled, updated_at) \
         VALUES ($1, $2, $3, $4) \
         ON CONFLICT (project_id) DO UPDATE \
         SET weekly_enabled = EXCLUDED.weekly_enabled, updated_at = EXCLUDED.updated_at \
         WHERE project_report_settings.user_id = EXCLUDED.user_id",
    )
    .bind(project_id)
    .bind(user_id)
    .bind(weekly_enabled)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(ReportSettings {
        project_id,
        weekly_enabled,
    })
}

pub async fn weekly_enabled_projects(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT s.project_id FROM project_report_settings s \
         JOIN projects p ON p.id = s.project_id \
         WHERE s.user_id = $1 AND s.weekly_enabled = TRUE \
           AND p.user_id = $1 AND p.status = 'active'",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}
