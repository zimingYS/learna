use chrono::{Duration, NaiveDate, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::projects;
use crate::shared::clock::{learning_date_in_timezone, week_start_monday};
use crate::shared::error::ServiceError;

use super::model::{
    EstimateVariance, GoalSummary, OverviewStats, PeriodStats, PlanAdjustment, PlanCompletion,
    ProjectMinutes, ProjectPeriodStats, ProjectStats,
};
use super::repo::{self, EstimateVarianceRow, PlanAdjustmentRow, PlanCountsRow};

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

fn plan_adjustment_from_counts(counts: PlanAdjustmentRow) -> PlanAdjustment {
    let percent = if counts.planned == 0 {
        None
    } else {
        Some(((counts.adjusted as f64 * 100.0 / counts.planned as f64) * 10.0).round() / 10.0)
    };
    PlanAdjustment {
        adjusted: counts.adjusted,
        planned: counts.planned,
        percent,
    }
}

fn estimate_variance_from_row(row: EstimateVarianceRow) -> EstimateVariance {
    EstimateVariance {
        sample_count: row.sample_count,
        median_ratio: row
            .median_ratio
            .filter(|_| row.sample_count > 0)
            .map(|ratio| (ratio * 100.0).round() / 100.0),
    }
}

async fn overview_period(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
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
    let plan_adjustment =
        plan_adjustment_from_counts(repo::plan_adjustment(pool, user_id, from, to).await?);
    let estimate_variance = estimate_variance_from_row(
        repo::estimate_variance(pool, user_id, timezone, from, to).await?,
    );

    Ok(PeriodStats {
        from,
        to,
        total_minutes,
        by_project,
        plan_completion,
        plan_adjustment,
        estimate_variance,
    })
}

async fn project_period(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    timezone: &str,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<ProjectPeriodStats, ServiceError> {
    let total_minutes = repo::project_minutes(pool, user_id, project_id, from, to).await?;
    let plan_completion = completion_from_counts(
        repo::project_plan_completion(pool, user_id, project_id, from, to).await?,
    );
    let plan_adjustment = plan_adjustment_from_counts(
        repo::project_plan_adjustment(pool, user_id, project_id, from, to).await?,
    );
    let estimate_variance = estimate_variance_from_row(
        repo::project_estimate_variance(pool, user_id, project_id, timezone, from, to).await?,
    );

    Ok(ProjectPeriodStats {
        from,
        to,
        total_minutes,
        plan_completion,
        plan_adjustment,
        estimate_variance,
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

    let week = overview_period(pool, user_id, timezone, week_from, current_date).await?;
    let last30_days = overview_period(pool, user_id, timezone, last30_from, current_date).await?;
    let active_days7 = repo::active_days(pool, user_id, active7_from, current_date).await?;

    let goals = projects::list_goal_overviews(pool, user_id)
        .await?
        .into_iter()
        .map(|row| GoalSummary {
            project_id: row.project_id,
            project_name: row.project_name,
            goal_id: row.goal_id,
            title: row.title,
            progress: row.progress,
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

    let week = project_period(pool, user_id, project_id, timezone, week_from, current_date).await?;
    let last30_days = project_period(
        pool,
        user_id,
        project_id,
        timezone,
        last30_from,
        current_date,
    )
    .await?;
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

    #[test]
    fn computes_plan_adjustment_rates() {
        assert_eq!(
            plan_adjustment_from_counts(PlanAdjustmentRow {
                adjusted: 0,
                planned: 0
            })
            .percent,
            None
        );
        let third = plan_adjustment_from_counts(PlanAdjustmentRow {
            adjusted: 1,
            planned: 3,
        });
        assert_eq!(third.percent, Some(33.3));
        assert_eq!(third.adjusted, 1);
        assert_eq!(third.planned, 3);
    }

    #[test]
    fn computes_estimate_variance_from_median() {
        let variance = estimate_variance_from_row(EstimateVarianceRow {
            sample_count: 2,
            median_ratio: Some(1.234),
        });
        assert_eq!(variance.median_ratio, Some(1.23));
        assert_eq!(variance.sample_count, 2);

        let empty = estimate_variance_from_row(EstimateVarianceRow {
            sample_count: 0,
            median_ratio: Some(1.0),
        });
        assert_eq!(empty.median_ratio, None);
    }
}
