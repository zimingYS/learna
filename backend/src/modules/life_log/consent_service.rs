//! AI 数据授权服务：默认拒绝，撤销保留历史行。

use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::dto::{ConsentItemDto, ConsentListData, UpsertConsentRequest};
use super::rules;
use crate::shared::enums::ConsentCategory;
use crate::shared::{AppError, AppResult};

const CATEGORIES: [ConsentCategory; 5] = [
    ConsentCategory::All,
    ConsentCategory::Sleep,
    ConsentCategory::Exercise,
    ConsentCategory::Meal,
    ConsentCategory::Body,
];

pub async fn list(conn: &mut PgConnection, owner_id: Uuid) -> AppResult<ConsentListData> {
    let rows = sqlx::query(
        "SELECT data_category, granted, purpose, granted_at, revoked_at \
         FROM ai_data_permissions \
         WHERE owner_id = $1 AND revoked_at IS NULL",
    )
    .bind(owner_id)
    .fetch_all(&mut *conn)
    .await?;

    let mut active: Vec<ConsentItemDto> = Vec::new();
    for row in rows {
        let category: String = row.get("data_category");
        let category = ConsentCategory::parse(&category)?;
        active.push(ConsentItemDto {
            category,
            granted: row.get("granted"),
            purpose: row.get("purpose"),
            granted_at: row.get("granted_at"),
            revoked_at: row.get("revoked_at"),
        });
    }

    let items = CATEGORIES
        .iter()
        .map(|category| {
            active
                .iter()
                .find(|item| item.category == *category)
                .cloned()
                .unwrap_or_else(|| default_item(*category))
        })
        .collect();
    Ok(ConsentListData { items })
}

pub async fn upsert(
    conn: &mut PgConnection,
    owner_id: Uuid,
    category: &str,
    req: &UpsertConsentRequest,
) -> AppResult<ConsentItemDto> {
    let category = rules::parse_consent_category(category)?;

    if req.granted {
        let purpose = req
            .purpose
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| AppError::Validation("授权必须填写 purpose".to_string()))?;
        if purpose.chars().count() > 500 {
            return Err(AppError::Validation("purpose 不能超过 500 字".to_string()));
        }

        let row = sqlx::query(
            "INSERT INTO ai_data_permissions \
             (owner_id, data_category, granted, purpose, granted_at) \
             VALUES ($1, $2, true, $3, now()) \
             ON CONFLICT (owner_id, data_category) WHERE revoked_at IS NULL \
             DO UPDATE SET granted = true, purpose = EXCLUDED.purpose, \
                           granted_at = now(), revoked_at = NULL, updated_at = now() \
             RETURNING data_category, granted, purpose, granted_at, revoked_at",
        )
        .bind(owner_id)
        .bind(category.as_str())
        .bind(purpose)
        .fetch_one(&mut *conn)
        .await?;

        return Ok(row_to_item(row));
    }

    let row = sqlx::query(
        "UPDATE ai_data_permissions SET granted = false, revoked_at = now(), updated_at = now() \
         WHERE owner_id = $1 AND data_category = $2 AND revoked_at IS NULL \
         RETURNING data_category, granted, purpose, granted_at, revoked_at",
    )
    .bind(owner_id)
    .bind(category.as_str())
    .fetch_optional(&mut *conn)
    .await?;

    Ok(row
        .map(row_to_item)
        .unwrap_or_else(|| default_item(category)))
}

fn row_to_item(row: sqlx::postgres::PgRow) -> ConsentItemDto {
    let category: String = row.get("data_category");
    ConsentItemDto {
        category: ConsentCategory::parse(&category).unwrap_or(ConsentCategory::All),
        granted: row.get("granted"),
        purpose: row.get("purpose"),
        granted_at: row.get("granted_at"),
        revoked_at: row.get("revoked_at"),
    }
}

fn default_item(category: ConsentCategory) -> ConsentItemDto {
    ConsentItemDto {
        category,
        granted: false,
        purpose: None,
        granted_at: None,
        revoked_at: None,
    }
}
