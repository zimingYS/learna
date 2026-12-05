//! 报表域服务层：只读快照事务 + 结果组装。
//!
//! 多查询用 `REPEATABLE READ READ ONLY` 包住，保证同一响应的数字自洽（ADR-015 / M11 §8）。

use std::collections::BTreeMap;

use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::dto::{
    ActiveProjectDto, ContentAnalysisDto, ContentAnalysisItemDto, ContentAnalysisQuery,
    ContentAnalysisRow, ContentSummaryDto, DailyPointDto, DailyPointRow, DashboardDto,
    DashboardSummaryDto, DateRangeDto, LevelCountDto, LifeAnalysisDto, LifeBodySummaryDto,
    LifeExerciseSummaryDto, LifeMealSummaryDto, LifeSleepSummaryDto, PlanAnalysisDto,
    PlanAnalysisSummaryDto, PlanDailyPointDto, ProjectAnalysisDto, ProjectRefDto,
    ProjectSummaryDto, RangeQuery, ReviewLoadDailyPointDto, ReviewLoadDto, ReviewLoadItemDto,
    ReviewLoadSummaryDto, StageStatsDto, StatusCountRow, TaskStatsDto, TypeCountDto,
};
use super::queries;
use super::rules::{self, ResolvedRange, TIMEZONE};
use crate::shared::enums::{ContentType, ProjectContentStatus, ProjectStatus};
use crate::shared::{AppError, AppResult};

pub async fn dashboard(
    pool: &PgPool,
    owner_id: Uuid,
    query: &RangeQuery,
) -> AppResult<DashboardDto> {
    let range = rules::resolve_range(query)?;
    let granularity = rules::parse_granularity(query.granularity.as_deref())?;

    let mut tx = begin_snapshot(pool).await?;
    let summary = queries::dashboard_summary(&mut tx, owner_id, range.from, range.to).await?;
    let daily =
        queries::daily_series(&mut tx, owner_id, range.from, range.to, None, granularity).await?;
    let projects = queries::active_projects(&mut tx, owner_id, range.from, range.to).await?;
    tx.commit().await?;

    Ok(DashboardDto {
        range: date_range_dto(range),
        summary: DashboardSummaryDto {
            total_minutes: summary.total_minutes,
            session_count: summary.session_count,
            active_days: summary.active_days,
            active_project_count: summary.active_project_count,
        },
        daily_series: daily.into_iter().map(daily_to_dto).collect(),
        active_projects: projects
            .into_iter()
            .map(|row| ActiveProjectDto {
                project_id: row.project_id,
                name: row.name,
                minutes: row.minutes,
                session_count: row.session_count,
            })
            .collect(),
    })
}

pub async fn project_analysis(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    query: &RangeQuery,
) -> AppResult<ProjectAnalysisDto> {
    let range = rules::resolve_range(query)?;
    let granularity = rules::parse_granularity(query.granularity.as_deref())?;

    let mut tx = begin_snapshot(pool).await?;
    let project = queries::project_row(&mut tx, owner_id, project_id)
        .await?
        .ok_or_else(|| AppError::NotFound("项目不存在".to_string()))?;
    let summary =
        queries::project_summary(&mut tx, owner_id, project_id, range.from, range.to).await?;
    let daily = queries::daily_series(
        &mut tx,
        owner_id,
        range.from,
        range.to,
        Some(project_id),
        granularity,
    )
    .await?;
    let task_rows = queries::task_status_counts(&mut tx, project_id).await?;
    let stage_rows = queries::stage_status_counts(&mut tx, project_id).await?;
    tx.commit().await?;

    Ok(ProjectAnalysisDto {
        project: ProjectRefDto {
            id: project.id,
            name: project.name,
            status: ProjectStatus::parse(&project.status)?,
        },
        range: date_range_dto(range),
        summary: ProjectSummaryDto {
            total_minutes: summary.total_minutes,
            session_count: summary.session_count,
            active_days: summary.active_days,
        },
        daily_series: daily.into_iter().map(daily_to_dto).collect(),
        task_stats: task_stats(&task_rows),
        stage_stats: stage_stats(&stage_rows),
    })
}

pub async fn content_analysis(
    pool: &PgPool,
    owner_id: Uuid,
    query: &ContentAnalysisQuery,
) -> AppResult<ContentAnalysisDto> {
    let project_id = rules::parse_project_id(query.project_id.as_deref())?;

    let mut tx = begin_snapshot(pool).await?;
    let project = queries::project_row(&mut tx, owner_id, project_id).await?;
    if project.is_none() {
        return Err(AppError::NotFound("项目不存在".to_string()));
    }
    let rows = queries::content_rows(&mut tx, project_id).await?;
    tx.commit().await?;

    assemble_content(project_id, rows)
}

async fn begin_snapshot<'a>(pool: &'a PgPool) -> AppResult<Transaction<'a, Postgres>> {
    let mut tx = pool.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .execute(&mut *tx)
        .await?;
    Ok(tx)
}

fn date_range_dto(range: ResolvedRange) -> DateRangeDto {
    DateRangeDto {
        from: range.from,
        to: range.to,
        timezone: TIMEZONE.to_string(),
    }
}

fn daily_to_dto(row: DailyPointRow) -> DailyPointDto {
    DailyPointDto {
        date: row.date,
        minutes: row.minutes,
        session_count: row.session_count,
    }
}

fn task_stats(rows: &[StatusCountRow]) -> TaskStatsDto {
    TaskStatsDto {
        total: rows.iter().map(|row| row.count).sum(),
        todo: status_count(rows, "todo"),
        in_progress: status_count(rows, "in_progress"),
        blocked: status_count(rows, "blocked"),
        completed: status_count(rows, "completed"),
        cancelled: status_count(rows, "cancelled"),
    }
}

fn stage_stats(rows: &[StatusCountRow]) -> StageStatsDto {
    StageStatsDto {
        total: rows.iter().map(|row| row.count).sum(),
        pending: status_count(rows, "pending"),
        active: status_count(rows, "active"),
        completed: status_count(rows, "completed"),
        skipped: status_count(rows, "skipped"),
    }
}

fn status_count(rows: &[StatusCountRow], status: &str) -> i64 {
    rows.iter()
        .find(|row| row.status == status)
        .map(|row| row.count)
        .unwrap_or(0)
}

fn assemble_content(
    project_id: Uuid,
    rows: Vec<ContentAnalysisRow>,
) -> AppResult<ContentAnalysisDto> {
    let items = rows
        .into_iter()
        .map(|row| {
            let content_type = ContentType::parse(&row.content_type)?;
            let current_status = ProjectContentStatus::parse(&row.current_status)?;
            let is_weak = row.recognized_level.is_some_and(|level| level <= 1);
            Ok(ContentAnalysisItemDto {
                content_id: row.content_id,
                title: row.title,
                content_type,
                current_status,
                target_mastery_level: row.target_mastery_level,
                recognized_level: row.recognized_level,
                self_level: row.self_level,
                assessed_at: row.assessed_at,
                is_weak,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;

    let content_count = items.len() as i64;
    let assessed_count = items
        .iter()
        .filter(|item| item.recognized_level.is_some())
        .count() as i64;
    let weak_count = items.iter().filter(|item| item.is_weak).count() as i64;
    let unassessed_count = content_count - assessed_count;

    let mut type_counts: BTreeMap<String, i64> = BTreeMap::new();
    for item in &items {
        *type_counts
            .entry(item.content_type.as_str().to_string())
            .or_insert(0) += 1;
    }
    let type_distribution = type_counts
        .into_iter()
        .map(|(value, count)| {
            Ok(TypeCountDto {
                content_type: ContentType::parse(&value)?,
                count,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;

    let level_distribution = (0..=4i16)
        .map(|level| LevelCountDto {
            level,
            count: items
                .iter()
                .filter(|item| item.recognized_level == Some(level))
                .count() as i64,
        })
        .collect();

    let weak_items = items.iter().filter(|item| item.is_weak).cloned().collect();

    Ok(ContentAnalysisDto {
        project_id,
        summary: ContentSummaryDto {
            content_count,
            assessed_count,
            unassessed_count,
            weak_count,
        },
        level_distribution,
        type_distribution,
        items,
        weak_items,
    })
}
pub async fn review_load(pool: &PgPool, owner_id: Uuid) -> AppResult<ReviewLoadDto> {
    let mut tx = begin_snapshot(pool).await?;
    let summary = queries::review_load_summary(&mut tx, owner_id).await?;
    let daily = queries::review_load_daily(&mut tx, owner_id).await?;
    let items = queries::review_load_items(&mut tx, owner_id).await?;
    tx.commit().await?;

    Ok(ReviewLoadDto {
        timezone: TIMEZONE.to_string(),
        summary: ReviewLoadSummaryDto {
            overdue: summary.overdue,
            due_today: summary.due_today,
            next_7_days: summary.next_7_days,
            active_total: summary.active_total,
        },
        daily_series: daily
            .into_iter()
            .map(|row| ReviewLoadDailyPointDto {
                date: row.date,
                due_count: row.due_count,
            })
            .collect(),
        items: items
            .into_iter()
            .map(|row| ReviewLoadItemDto {
                review_item_id: row.review_item_id,
                content_id: row.content_id,
                content_title: row.content_title,
                project_content_id: row.project_content_id,
                project_id: row.project_id,
                project_name: row.project_name,
                next_review_at: row.next_review_at,
                overdue: row.overdue,
                days_until: row.days_until,
            })
            .collect(),
    })
}
pub async fn plan_analysis(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Option<Uuid>,
    query: &RangeQuery,
) -> AppResult<PlanAnalysisDto> {
    let range = rules::resolve_range(query)?;
    let granularity = rules::parse_granularity(query.granularity.as_deref())?;

    let mut tx = begin_snapshot(pool).await?;
    let plan = queries::plan_summary(&mut tx, owner_id, range.from, range.to, project_id).await?;
    let actual =
        queries::plan_actual_summary(&mut tx, owner_id, range.from, range.to, project_id).await?;
    let tasks =
        queries::plan_task_summary(&mut tx, owner_id, range.from, range.to, project_id).await?;
    let daily = queries::plan_daily(
        &mut tx,
        owner_id,
        range.from,
        range.to,
        granularity,
        project_id,
    )
    .await?;
    tx.commit().await?;

    let completion_rate = if plan.planned_count == 0 {
        0.0
    } else {
        plan.completed_count as f64 / plan.planned_count as f64
    };

    Ok(PlanAnalysisDto {
        range: date_range_dto(range),
        summary: PlanAnalysisSummaryDto {
            planned_minutes: plan.planned_minutes,
            actual_minutes: actual.actual_minutes,
            variance_minutes: actual.actual_minutes - plan.planned_minutes,
            planned_count: plan.planned_count,
            completed_count: plan.completed_count,
            skipped_count: plan.skipped_count,
            cancelled_count: plan.cancelled_count,
            scheduled_count: plan.scheduled_count,
            completion_rate,
            task_completed_count: tasks.task_completed_count,
        },
        daily_series: daily
            .into_iter()
            .map(|row| PlanDailyPointDto {
                date: row.date,
                planned_minutes: row.planned_minutes,
                planned_count: row.planned_count,
                completed_count: row.completed_count,
                actual_minutes: row.actual_minutes,
                task_completed_count: row.task_completed_count,
            })
            .collect(),
    })
}
pub async fn life_analysis(
    pool: &PgPool,
    owner_id: Uuid,
    query: &RangeQuery,
) -> AppResult<LifeAnalysisDto> {
    let range = rules::resolve_range(query)?;

    let mut tx = begin_snapshot(pool).await?;
    let sleep = queries::life_sleep(&mut tx, owner_id, range.from, range.to).await?;
    let exercise = queries::life_exercise(&mut tx, owner_id, range.from, range.to).await?;
    let meals = queries::life_meal(&mut tx, owner_id, range.from, range.to).await?;
    let body = queries::life_body(&mut tx, owner_id, range.from, range.to).await?;
    tx.commit().await?;

    let meal_count = |name: &str| {
        meals
            .iter()
            .find(|row| row.meal_type == name)
            .map(|row| row.count)
            .unwrap_or(0)
    };
    let meal_total: i64 = meals.iter().map(|row| row.count).sum();
    let available = sleep.nights + exercise.sessions + meal_total + body.count > 0;
    let weight_change = match (body.count, body.first_weight_kg, body.latest_weight_kg) {
        (count, Some(first), Some(latest)) if count >= 2 => Some(latest - first),
        _ => None,
    };
    let avg_duration_minutes = if sleep.nights == 0 {
        0
    } else {
        sleep.avg_minutes.round() as i64
    };

    Ok(LifeAnalysisDto {
        range: date_range_dto(range),
        available,
        sleep: LifeSleepSummaryDto {
            nights: sleep.nights,
            total_minutes: sleep.total_minutes,
            avg_duration_minutes,
        },
        exercise: LifeExerciseSummaryDto {
            sessions: exercise.sessions,
            total_minutes: exercise.total_minutes,
            total_distance_meters: exercise.total_distance_meters,
        },
        meal: LifeMealSummaryDto {
            total_count: meal_total,
            breakfast: meal_count("breakfast"),
            lunch: meal_count("lunch"),
            dinner: meal_count("dinner"),
            snack: meal_count("snack"),
        },
        body: LifeBodySummaryDto {
            latest_weight_kg: body.latest_weight_kg,
            latest_measured_at: body.latest_measured_at,
            weight_change_kg: weight_change,
        },
    })
}
