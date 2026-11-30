//! 每日学习目标服务：区间查询 + 按日期 upsert。

use sqlx::PgConnection;
use uuid::Uuid;

use super::dto::{
    DailyGoalDto, DailyGoalListData, DailyGoalRow, RangeQuery, UpsertDailyGoalRequest,
};
use super::rules;
use crate::shared::{AppError, AppResult};

pub async fn list(
    conn: &mut PgConnection,
    owner_id: Uuid,
    query: &RangeQuery,
) -> AppResult<DailyGoalListData> {
    let range = rules::resolve_range(query.from.as_deref(), query.to.as_deref())?;

    let rows = sqlx::query_as::<_, DailyGoalRow>(
        "SELECT goal_date, target_minutes, note, created_at, updated_at \
         FROM daily_learning_goals \
         WHERE owner_id = $1 AND goal_date BETWEEN $2 AND $3 \
         ORDER BY goal_date",
    )
    .bind(owner_id)
    .bind(range.from)
    .bind(range.to)
    .fetch_all(&mut *conn)
    .await?;

    Ok(DailyGoalListData {
        items: rows.into_iter().map(row_to_dto).collect(),
    })
}

pub async fn upsert(
    conn: &mut PgConnection,
    owner_id: Uuid,
    date: &str,
    req: &UpsertDailyGoalRequest,
) -> AppResult<DailyGoalDto> {
    let goal_date = rules::parse_date_arg(date)?;
    let target_minutes = rules::parse_minutes(req.target_minutes)?;
    let note = rules::normalize_note(req.note.as_deref())?;

    let row = sqlx::query_as::<_, DailyGoalRow>(
        "INSERT INTO daily_learning_goals (owner_id, goal_date, target_minutes, note) \
         VALUES ($1, $2, $3, $4) \
         ON CONFLICT (owner_id, goal_date) DO UPDATE SET \
             target_minutes = EXCLUDED.target_minutes, \
             note = EXCLUDED.note, \
             updated_at = now() \
         RETURNING goal_date, target_minutes, note, created_at, updated_at",
    )
    .bind(owner_id)
    .bind(goal_date)
    .bind(target_minutes)
    .bind(&note)
    .fetch_one(&mut *conn)
    .await
    .map_err(AppError::from)?;

    Ok(row_to_dto(row))
}

fn row_to_dto(row: DailyGoalRow) -> DailyGoalDto {
    DailyGoalDto {
        goal_date: row.goal_date,
        target_minutes: row.target_minutes,
        note: row.note,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}
