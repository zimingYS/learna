//! 生活记录服务：四类记录 CRUD、分页查询与插入辅助。

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{PgConnection, PgPool, Postgres, Row, Transaction};
use uuid::Uuid;

use super::dto::{LifeRecordDto, LifeRecordInput, LifeRecordListData, LifeRecordQuery};
use super::rules::{self, NormalizedRecord};
use crate::shared::enums::{LifeRecordType, MealType};
use crate::shared::{AppError, AppResult};

const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 100;

pub async fn list(
    conn: &mut PgConnection,
    owner_id: Uuid,
    query: &LifeRecordQuery,
) -> AppResult<LifeRecordListData> {
    let record_type = parse_query_type(query.r#type.as_deref())?;
    let range = rules::resolve_range(query.from.as_deref(), query.to.as_deref())?;
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query
        .page_size
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let offset = (page - 1) * page_size;

    let (table, date_column) = table_of(record_type);
    let count_sql = format!(
        "SELECT COUNT(*) FROM {table} WHERE owner_id = $1 AND {date_column} BETWEEN $2 AND $3"
    );
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(owner_id)
        .bind(range.from)
        .bind(range.to)
        .fetch_one(&mut *conn)
        .await?;

    let list_sql = if matches!(record_type, LifeRecordType::Body) {
        format!(
            "SELECT id, owner_id, measured_at, weight_kg::float8 AS weight_kg, note, created_at \
             FROM body_measurements \
             WHERE owner_id = $1 AND measured_at::date BETWEEN $2 AND $3 \
             ORDER BY measured_at DESC, created_at DESC LIMIT {page_size} OFFSET {offset}"
        )
    } else {
        format!(
            "SELECT * FROM {table} WHERE owner_id = $1 AND {date_column} BETWEEN $2 AND $3 \
             ORDER BY {date_column} DESC, created_at DESC LIMIT {page_size} OFFSET {offset}"
        )
    };
    let rows = sqlx::query(sqlx::AssertSqlSafe(list_sql))
        .bind(owner_id)
        .bind(range.from)
        .bind(range.to)
        .fetch_all(&mut *conn)
        .await?;

    let items = rows
        .into_iter()
        .map(|row| row_to_dto(record_type, row))
        .collect::<AppResult<Vec<_>>>()?;
    Ok(LifeRecordListData { items, total })
}

pub async fn fetch(
    conn: &mut PgConnection,
    owner_id: Uuid,
    record_type: LifeRecordType,
    id: Uuid,
) -> AppResult<LifeRecordDto> {
    let table = table_of(record_type).0;
    let sql = if matches!(record_type, LifeRecordType::Body) {
        "SELECT id, owner_id, measured_at, weight_kg::float8 AS weight_kg, note, created_at \
         FROM body_measurements WHERE id = $1 AND owner_id = $2"
            .to_string()
    } else {
        format!("SELECT * FROM {table} WHERE id = $1 AND owner_id = $2")
    };
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(owner_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| AppError::NotFound("生活记录不存在".to_string()))?;
    row_to_dto(record_type, row)
}

pub async fn create(
    pool: &PgPool,
    owner_id: Uuid,
    record_type: LifeRecordType,
    input: &LifeRecordInput,
) -> AppResult<LifeRecordDto> {
    let normalized = rules::validate_input(record_type, input)?;
    let mut tx = pool.begin().await?;
    let id = insert_normalized(&mut tx, owner_id, &normalized).await?;
    tx.commit().await?;

    let mut conn = pool.acquire().await?;
    fetch(&mut conn, owner_id, record_type, id).await
}

pub async fn update(
    pool: &PgPool,
    owner_id: Uuid,
    record_type: LifeRecordType,
    id: Uuid,
    input: &LifeRecordInput,
) -> AppResult<LifeRecordDto> {
    let normalized = rules::validate_input(record_type, input)?;
    let mut tx = pool.begin().await?;
    let affected = update_normalized(&mut tx, owner_id, id, record_type, &normalized).await?;
    if affected == 0 {
        return Err(AppError::NotFound("生活记录不存在".to_string()));
    }
    tx.commit().await?;

    let mut conn = pool.acquire().await?;
    fetch(&mut conn, owner_id, record_type, id).await
}

pub async fn delete(
    conn: &mut PgConnection,
    owner_id: Uuid,
    record_type: LifeRecordType,
    id: Uuid,
) -> AppResult<()> {
    let table = table_of(record_type).0;
    let sql = format!("DELETE FROM {table} WHERE id = $1 AND owner_id = $2");
    let result = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(owner_id)
        .execute(&mut *conn)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("生活记录不存在".to_string()));
    }
    Ok(())
}

pub async fn insert_normalized(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    record: &NormalizedRecord,
) -> AppResult<Uuid> {
    match record {
        NormalizedRecord::Sleep {
            record_date,
            sleep_start_at,
            wake_at,
            duration_minutes,
            note,
        } => sqlx::query_scalar(
            "INSERT INTO sleep_records \
             (owner_id, record_date, sleep_start_at, wake_at, duration_minutes, note) \
             VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
        )
        .bind(owner_id)
        .bind(record_date)
        .bind(sleep_start_at)
        .bind(wake_at)
        .bind(duration_minutes)
        .bind(note)
        .fetch_one(&mut **tx)
        .await
        .map_err(AppError::from),
        NormalizedRecord::Exercise {
            record_date,
            exercise_type,
            duration_minutes,
            distance_meters,
            note,
        } => sqlx::query_scalar(
            "INSERT INTO exercise_records \
             (owner_id, record_date, exercise_type, duration_minutes, distance_meters, note) \
             VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
        )
        .bind(owner_id)
        .bind(record_date)
        .bind(exercise_type)
        .bind(duration_minutes)
        .bind(distance_meters)
        .bind(note)
        .fetch_one(&mut **tx)
        .await
        .map_err(AppError::from),
        NormalizedRecord::Meal {
            record_date,
            meal_type,
            content,
            note,
        } => sqlx::query_scalar(
            "INSERT INTO meal_records (owner_id, record_date, meal_type, content, note) \
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(owner_id)
        .bind(record_date)
        .bind(meal_type.as_str())
        .bind(content)
        .bind(note)
        .fetch_one(&mut **tx)
        .await
        .map_err(AppError::from),
        NormalizedRecord::Body {
            measured_at,
            weight_kg,
            note,
        } => sqlx::query_scalar(
            "INSERT INTO body_measurements (owner_id, measured_at, weight_kg, note) \
             VALUES ($1, $2, $3, $4) RETURNING id",
        )
        .bind(owner_id)
        .bind(measured_at)
        .bind(weight_kg)
        .bind(note)
        .fetch_one(&mut **tx)
        .await
        .map_err(AppError::from),
    }
}

async fn update_normalized(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    id: Uuid,
    record_type: LifeRecordType,
    record: &NormalizedRecord,
) -> AppResult<u64> {
    let result = match record {
        NormalizedRecord::Sleep {
            record_date,
            sleep_start_at,
            wake_at,
            duration_minutes,
            note,
        } => {
            sqlx::query(
                "UPDATE sleep_records SET record_date = $1, sleep_start_at = $2, wake_at = $3, \
             duration_minutes = $4, note = $5, updated_at = now() \
             WHERE id = $6 AND owner_id = $7",
            )
            .bind(record_date)
            .bind(sleep_start_at)
            .bind(wake_at)
            .bind(duration_minutes)
            .bind(note)
            .bind(id)
            .bind(owner_id)
            .execute(&mut **tx)
            .await?
        }
        NormalizedRecord::Exercise {
            record_date,
            exercise_type,
            duration_minutes,
            distance_meters,
            note,
        } => {
            sqlx::query(
                "UPDATE exercise_records SET record_date = $1, exercise_type = $2, \
             duration_minutes = $3, distance_meters = $4, note = $5, updated_at = now() \
             WHERE id = $6 AND owner_id = $7",
            )
            .bind(record_date)
            .bind(exercise_type)
            .bind(duration_minutes)
            .bind(distance_meters)
            .bind(note)
            .bind(id)
            .bind(owner_id)
            .execute(&mut **tx)
            .await?
        }
        NormalizedRecord::Meal {
            record_date,
            meal_type,
            content,
            note,
        } => {
            sqlx::query(
                "UPDATE meal_records SET record_date = $1, meal_type = $2, content = $3, \
             note = $4, updated_at = now() WHERE id = $5 AND owner_id = $6",
            )
            .bind(record_date)
            .bind(meal_type.as_str())
            .bind(content)
            .bind(note)
            .bind(id)
            .bind(owner_id)
            .execute(&mut **tx)
            .await?
        }
        NormalizedRecord::Body {
            measured_at,
            weight_kg,
            note,
        } => {
            sqlx::query(
                "UPDATE body_measurements SET measured_at = $1, weight_kg = $2, note = $3 \
             WHERE id = $4 AND owner_id = $5",
            )
            .bind(measured_at)
            .bind(weight_kg)
            .bind(note)
            .bind(id)
            .bind(owner_id)
            .execute(&mut **tx)
            .await?
        }
    };

    let _ = record_type;
    Ok(result.rows_affected())
}

fn parse_query_type(value: Option<&str>) -> AppResult<LifeRecordType> {
    let raw = value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AppError::Validation("type 必填".to_string()))?;
    rules::parse_record_type(raw)
}

fn table_of(record_type: LifeRecordType) -> (&'static str, &'static str) {
    match record_type {
        LifeRecordType::Sleep => ("sleep_records", "record_date"),
        LifeRecordType::Exercise => ("exercise_records", "record_date"),
        LifeRecordType::Meal => ("meal_records", "record_date"),
        LifeRecordType::Body => ("body_measurements", "measured_at::date"),
    }
}

fn row_to_dto(record_type: LifeRecordType, row: sqlx::postgres::PgRow) -> AppResult<LifeRecordDto> {
    let id: Uuid = row.get("id");
    let created_at: DateTime<Utc> = row.get("created_at");
    match record_type {
        LifeRecordType::Sleep => Ok(LifeRecordDto {
            id,
            record_type,
            record_date: Some(row.get::<NaiveDate, _>("record_date")),
            measured_at: None,
            sleep_start_at: Some(row.get("sleep_start_at")),
            wake_at: Some(row.get("wake_at")),
            duration_minutes: Some(row.get("duration_minutes")),
            exercise_type: None,
            distance_meters: None,
            meal_type: None,
            content: None,
            weight_kg: None,
            note: row.get("note"),
            created_at,
            updated_at: Some(row.get("updated_at")),
        }),
        LifeRecordType::Exercise => Ok(LifeRecordDto {
            id,
            record_type,
            record_date: Some(row.get::<NaiveDate, _>("record_date")),
            measured_at: None,
            sleep_start_at: None,
            wake_at: None,
            duration_minutes: Some(row.get("duration_minutes")),
            exercise_type: Some(row.get("exercise_type")),
            distance_meters: row.get("distance_meters"),
            meal_type: None,
            content: None,
            weight_kg: None,
            note: row.get("note"),
            created_at,
            updated_at: Some(row.get("updated_at")),
        }),
        LifeRecordType::Meal => {
            let meal_type: String = row.get("meal_type");
            Ok(LifeRecordDto {
                id,
                record_type,
                record_date: Some(row.get::<NaiveDate, _>("record_date")),
                measured_at: None,
                sleep_start_at: None,
                wake_at: None,
                duration_minutes: None,
                exercise_type: None,
                distance_meters: None,
                meal_type: Some(MealType::parse(&meal_type)?),
                content: Some(row.get("content")),
                weight_kg: None,
                note: row.get("note"),
                created_at,
                updated_at: Some(row.get("updated_at")),
            })
        }
        LifeRecordType::Body => Ok(LifeRecordDto {
            id,
            record_type,
            record_date: None,
            measured_at: Some(row.get("measured_at")),
            sleep_start_at: None,
            wake_at: None,
            duration_minutes: None,
            exercise_type: None,
            distance_meters: None,
            meal_type: None,
            content: None,
            weight_kg: row.get("weight_kg"),
            note: row.get("note"),
            created_at,
            updated_at: None,
        }),
    }
}
