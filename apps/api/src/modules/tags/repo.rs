use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use super::model::{Tag, TagCategory};

pub async fn list_categories(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<TagCategory>, sqlx::Error> {
    sqlx::query_as::<_, TagCategory>(
        "SELECT id, name, created_at, updated_at FROM tag_categories \
         WHERE user_id = $1 ORDER BY name ASC, id ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn find_category(
    pool: &PgPool,
    user_id: Uuid,
    category_id: Uuid,
) -> Result<Option<TagCategory>, sqlx::Error> {
    sqlx::query_as::<_, TagCategory>(
        "SELECT id, name, created_at, updated_at FROM tag_categories \
         WHERE id = $1 AND user_id = $2",
    )
    .bind(category_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn category_name_taken(
    pool: &PgPool,
    user_id: Uuid,
    name: &str,
    exclude_id: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM tag_categories \
         WHERE user_id = $1 AND lower(name) = lower($2) \
           AND ($3::uuid IS NULL OR id <> $3))",
    )
    .bind(user_id)
    .bind(name)
    .bind(exclude_id)
    .fetch_one(pool)
    .await
}

pub async fn count_categories(pool: &PgPool, user_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM tag_categories WHERE user_id = $1")
        .bind(user_id)
        .fetch_one(pool)
        .await
}

pub async fn insert_category(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    name: &str,
    now: DateTime<Utc>,
) -> Result<TagCategory, sqlx::Error> {
    sqlx::query_as::<_, TagCategory>(
        "INSERT INTO tag_categories (id, user_id, name, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $4) RETURNING id, name, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(now)
    .fetch_one(pool)
    .await
}

pub async fn update_category(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    name: &str,
    now: DateTime<Utc>,
) -> Result<Option<TagCategory>, sqlx::Error> {
    sqlx::query_as::<_, TagCategory>(
        "UPDATE tag_categories SET name = $3, updated_at = $4 \
         WHERE id = $1 AND user_id = $2 RETURNING id, name, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(now)
    .fetch_optional(pool)
    .await
}

pub async fn delete_category(pool: &PgPool, user_id: Uuid, id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM tag_categories WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

#[allow(clippy::too_many_arguments)]
pub async fn list_tags(
    pool: &PgPool,
    user_id: Uuid,
    scope: Option<&str>,
    project_id: Option<Uuid>,
    category_id: Option<Uuid>,
    pattern: Option<&str>,
) -> Result<Vec<Tag>, sqlx::Error> {
    sqlx::query_as::<_, Tag>(
        "SELECT t.id, t.scope, t.project_id, t.category_id, c.name AS category_name, t.name, \
                t.created_at, t.updated_at \
         FROM tags t LEFT JOIN tag_categories c ON c.id = t.category_id AND c.user_id = t.user_id \
         WHERE t.user_id = $1 \
           AND ($2::text IS NULL OR t.scope = $2) \
           AND ($3::uuid IS NULL OR t.project_id = $3) \
           AND ($4::uuid IS NULL OR t.category_id = $4) \
           AND ($5::text IS NULL OR t.name ILIKE $5) \
         ORDER BY t.scope ASC, t.name ASC, t.id ASC",
    )
    .bind(user_id)
    .bind(scope)
    .bind(project_id)
    .bind(category_id)
    .bind(pattern)
    .fetch_all(pool)
    .await
}

pub async fn find_tag(
    pool: &PgPool,
    user_id: Uuid,
    tag_id: Uuid,
) -> Result<Option<Tag>, sqlx::Error> {
    sqlx::query_as::<_, Tag>(
        "SELECT t.id, t.scope, t.project_id, t.category_id, c.name AS category_name, t.name, \
                t.created_at, t.updated_at \
         FROM tags t LEFT JOIN tag_categories c ON c.id = t.category_id AND c.user_id = t.user_id \
         WHERE t.id = $1 AND t.user_id = $2",
    )
    .bind(tag_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn public_name_conflict(
    pool: &PgPool,
    user_id: Uuid,
    name: &str,
    exclude_id: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM tags WHERE user_id = $1 AND lower(name) = lower($2) \
           AND ($3::uuid IS NULL OR id <> $3))",
    )
    .bind(user_id)
    .bind(name)
    .bind(exclude_id)
    .fetch_one(pool)
    .await
}

pub async fn project_name_conflict(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    name: &str,
    exclude_id: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM tags WHERE user_id = $1 AND lower(name) = lower($2) \
           AND ($3::uuid IS NULL OR id <> $3) \
           AND (scope = 'public' OR (scope = 'project' AND project_id = $4)))",
    )
    .bind(user_id)
    .bind(name)
    .bind(exclude_id)
    .bind(project_id)
    .fetch_one(pool)
    .await
}

pub async fn count_tags(pool: &PgPool, user_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM tags WHERE user_id = $1")
        .bind(user_id)
        .fetch_one(pool)
        .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_tag(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    scope: &str,
    project_id: Option<Uuid>,
    category_id: Option<Uuid>,
    name: &str,
    now: DateTime<Utc>,
) -> Result<Tag, sqlx::Error> {
    sqlx::query_as::<_, Tag>(
        "WITH inserted AS ( \
           INSERT INTO tags (id, user_id, scope, project_id, category_id, name, created_at, updated_at) \
           VALUES ($1, $2, $3, $4, $5, $6, $7, $7) RETURNING * \
         ) \
         SELECT i.id, i.scope, i.project_id, i.category_id, c.name AS category_name, i.name, \
                i.created_at, i.updated_at \
         FROM inserted i \
         LEFT JOIN tag_categories c ON c.id = i.category_id AND c.user_id = i.user_id",
    )
    .bind(id)
    .bind(user_id)
    .bind(scope)
    .bind(project_id)
    .bind(category_id)
    .bind(name)
    .bind(now)
    .fetch_one(pool)
    .await
}

pub async fn update_tag(
    pool: &PgPool,
    user_id: Uuid,
    id: Uuid,
    name: &str,
    category_id: Option<Uuid>,
    now: DateTime<Utc>,
) -> Result<Option<Tag>, sqlx::Error> {
    sqlx::query_as::<_, Tag>(
        "WITH updated AS ( \
           UPDATE tags SET name = $3, category_id = $4, updated_at = $5 \
           WHERE id = $1 AND user_id = $2 RETURNING * \
         ) \
         SELECT u.id, u.scope, u.project_id, u.category_id, c.name AS category_name, u.name, \
                u.created_at, u.updated_at \
         FROM updated u \
         LEFT JOIN tag_categories c ON c.id = u.category_id AND c.user_id = u.user_id",
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(category_id)
    .bind(now)
    .fetch_optional(pool)
    .await
}

pub async fn delete_tag(pool: &PgPool, user_id: Uuid, id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM tags WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn project_exists(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM projects WHERE id = $1 AND user_id = $2)")
        .bind(project_id)
        .bind(user_id)
        .fetch_one(pool)
        .await
}

/// Returns `None` when the entity does not exist, `Some(project_id)` when it
/// exists (a public KB document or account-level attachment has no project).
pub async fn resolve_entity_project(
    pool: &PgPool,
    user_id: Uuid,
    entity_type: &str,
    entity_id: Uuid,
) -> Result<Option<Option<Uuid>>, sqlx::Error> {
    match entity_type {
        "project" => {
            sqlx::query_scalar::<_, Uuid>("SELECT id FROM projects WHERE id = $1 AND user_id = $2")
                .bind(entity_id)
                .bind(user_id)
                .fetch_optional(pool)
                .await
                .map(|row| row.map(Some))
        }
        "stage" => sqlx::query_scalar::<_, Uuid>(
            "SELECT project_id FROM stages WHERE id = $1 AND user_id = $2",
        )
        .bind(entity_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map(|row| row.map(Some)),
        "goal" => sqlx::query_scalar::<_, Uuid>(
            "SELECT project_id FROM goals WHERE id = $1 AND user_id = $2",
        )
        .bind(entity_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map(|row| row.map(Some)),
        "task" => sqlx::query_scalar::<_, Uuid>(
            "SELECT project_id FROM tasks WHERE id = $1 AND user_id = $2",
        )
        .bind(entity_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map(|row| row.map(Some)),
        "record_entry" => sqlx::query_scalar::<_, Uuid>(
            "SELECT e.project_id FROM record_entries e \
             JOIN record_sessions s ON s.id = e.session_id \
             WHERE e.id = $1 AND s.user_id = $2",
        )
        .bind(entity_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map(|row| row.map(Some)),
        "kb_document" => {
            sqlx::query_scalar::<_, Option<Uuid>>(
                "SELECT project_id FROM kb_documents WHERE id = $1 AND user_id = $2 \
             AND deleted_at IS NULL",
            )
            .bind(entity_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await
        }
        "analysis_report" => sqlx::query_scalar::<_, Uuid>(
            "SELECT project_id FROM analysis_reports WHERE id = $1 AND user_id = $2",
        )
        .bind(entity_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map(|row| row.map(Some)),
        "attachment" => {
            sqlx::query_scalar::<_, Option<Uuid>>(
                "SELECT project_id FROM attachments WHERE id = $1 AND user_id = $2 \
             AND deleted_at IS NULL",
            )
            .bind(entity_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await
        }
        _ => Ok(None),
    }
}

pub async fn entity_tags(
    pool: &PgPool,
    user_id: Uuid,
    entity_type: &str,
    entity_id: Uuid,
) -> Result<Vec<Tag>, sqlx::Error> {
    sqlx::query_as::<_, Tag>(
        "SELECT t.id, t.scope, t.project_id, t.category_id, c.name AS category_name, t.name, \
                t.created_at, t.updated_at \
         FROM tag_links l \
         JOIN tags t ON t.id = l.tag_id \
         LEFT JOIN tag_categories c ON c.id = t.category_id AND c.user_id = t.user_id \
         WHERE l.user_id = $1 AND l.entity_type = $2 AND l.entity_id = $3 \
         ORDER BY t.name ASC, t.id ASC",
    )
    .bind(user_id)
    .bind(entity_type)
    .bind(entity_id)
    .fetch_all(pool)
    .await
}

pub async fn count_entity_links(
    pool: &PgPool,
    user_id: Uuid,
    entity_type: &str,
    entity_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM tag_links \
         WHERE user_id = $1 AND entity_type = $2 AND entity_id = $3",
    )
    .bind(user_id)
    .bind(entity_type)
    .bind(entity_id)
    .fetch_one(pool)
    .await
}

pub async fn insert_link(
    pool: &PgPool,
    user_id: Uuid,
    tag_id: Uuid,
    entity_type: &str,
    entity_id: Uuid,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO tag_links (user_id, tag_id, entity_type, entity_id, created_at) \
         VALUES ($1, $2, $3, $4, $5) ON CONFLICT (tag_id, entity_type, entity_id) DO NOTHING",
    )
    .bind(user_id)
    .bind(tag_id)
    .bind(entity_type)
    .bind(entity_id)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete_link(
    pool: &PgPool,
    user_id: Uuid,
    tag_id: Uuid,
    entity_type: &str,
    entity_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "DELETE FROM tag_links WHERE user_id = $1 AND tag_id = $2 \
           AND entity_type = $3 AND entity_id = $4",
    )
    .bind(user_id)
    .bind(tag_id)
    .bind(entity_type)
    .bind(entity_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}
