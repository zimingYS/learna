use chrono::{Duration, NaiveDate, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::projects::{self, GoalProgress};
use crate::shared::clock::{learning_date_in_timezone, week_start_monday};
use crate::shared::error::ServiceError;

use super::model::{
    GoalSummary, OverviewStats, PeriodStats, PlanCompletion, ProjectMinutes, ProjectPeriodStats,
    ProjectStats,
};
use super::repo::{self, PlanCountsRow};

fn completion_from_counts(counts: PlanCountsRow) -> PlanCompletion {
    let percent = if counts.planned == 0 {
        None
    } else {
        Some((counts.done as f64 * 100.0 / counts.planned as f64).round() as i64)
    };
    PlanCompletion {
        done: counts.done,
        planned: counts.planned,
        percent,
    }
}

async fn overview_period(
    pool: &PgPool,
    user_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<PeriodStats, ServiceError> {
    let total_minutes = repo::total_minutes(pool, user_id, from, to).await?;
    let by_project = repo::by_project_minutes(pool, user_id, from, to)
        .await?
        .into_iter()
        .map(|row| ProjectMinutes {
            project_id: row.project_id,
            project_name: row.project_name,
            minutes: row.minutes,
        })
        .collect();
    let plan_completion =
        completion_from_counts(repo::plan_completion(pool, user_id, from, to).await?);

    Ok(PeriodStats {
        from,
        to,
        total_minutes,
        by_project,
        plan_completion,
    })
}

async fn project_period(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<ProjectPeriodStats, ServiceError> {
    let total_minutes = repo::project_minutes(pool, user_id, project_id, from, to).await?;
    let plan_completion = completion_from_counts(
        repo::project_plan_completion(pool, user_id, project_id, from, to).await?,
    );

    Ok(ProjectPeriodStats {
        from,
        to,
        total_minutes,
        plan_completion,
    })
}

pub async fn overview(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
) -> Result<OverviewStats, ServiceError> {
    let now = Utc::now();
    let current_date = learning_date_in_timezone(timezone, now)
        .map_err(|error| ServiceError::internal(format!("account timezone invalid: {error}")))?;
    let week_from = week_start_monday(current_date);
    let last30_from = current_date - Duration::days(29);
    let active7_from = current_date - Duration::days(6);

    let week = overview_period(pool, user_id, week_from, current_date).await?;
    let last30_days = overview_period(pool, user_id, last30_from, current_date).await?;
    let active_days7 = repo::active_days(pool, user_id, active7_from, current_date).await?;

    let goals = repo::goals_overview(pool, user_id)
        .await?
        .into_iter()
        .map(|row| GoalSummary {
            project_id: row.project_id,
            project_name: row.project_name,
            goal_id: row.goal_id,
            title: row.title,
            progress: GoalProgress {
                percent: row.percent,
                done: row.done,
                total: row.total,
            },
        })
        .collect();

    Ok(OverviewStats {
        timezone: timezone.to_owned(),
        generated_at: now,
        week,
        last30_days,
        active_days7,
        goals,
    })
}

pub async fn project_stats(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    project_id: Uuid,
) -> Result<ProjectStats, ServiceError> {
    if projects::fetch_project_ref(pool, user_id, project_id)
        .await?
        .is_none()
    {
        return Err(ServiceError::NotFound);
    }

    let now = Utc::now();
    let current_date = learning_date_in_timezone(timezone, now)
        .map_err(|error| ServiceError::internal(format!("account timezone invalid: {error}")))?;
    let week_from = week_start_monday(current_date);
    let last30_from = current_date - Duration::days(29);
    let active7_from = current_date - Duration::days(6);

    let week = project_period(pool, user_id, project_id, week_from, current_date).await?;
    let last30_days = project_period(pool, user_id, project_id, last30_from, current_date).await?;
    let active_days7 =
        repo::project_active_days(pool, user_id, project_id, active7_from, current_date).await?;

    Ok(ProjectStats {
        project_id,
        timezone: timezone.to_owned(),
        generated_at: now,
        week,
        last30_days,
        active_days7,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_plan_completion_percentages() {
        let empty = completion_from_counts(PlanCountsRow {
            done: 0,
            planned: 0,
        });
        assert_eq!(empty.percent, None);

        let half = completion_from_counts(PlanCountsRow {
            done: 1,
            planned: 2,
        });
        assert_eq!(half.percent, Some(50));

        let rounded = completion_from_counts(PlanCountsRow {
            done: 2,
            planned: 3,
        });
        assert_eq!(rounded.percent, Some(67));
    }
}
