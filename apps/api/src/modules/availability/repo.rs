use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct AvailabilityRow {
    pub weekday: i16,
    pub minutes: i16,
}

pub async fn list_for_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<AvailabilityRow>, sqlx::Error> {
    sqlx::query_as::<_, AvailabilityRow>(
        "SELECT weekday, minutes FROM account_availability \
         WHERE user_id = $1 ORDER BY weekday ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn replace_for_user(
    pool: &PgPool,
    user_id: Uuid,
    days: &[(i16, i16)],
) -> Result<(), sqlx::Error> {
    let mut transaction = pool.begin().await?;
    sqlx::query("DELETE FROM account_availability WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *transaction)
        .await?;
    for (weekday, minutes) in days {
        sqlx::query(
            "INSERT INTO account_availability (user_id, weekday, minutes) \
             VALUES ($1, $2, $3)",
        )
        .bind(user_id)
        .bind(weekday)
        .bind(minutes)
        .execute(&mut *transaction)
        .await?;
    }
    transaction.commit().await?;
    Ok(())
}
