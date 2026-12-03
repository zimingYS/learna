//! 全局搜索查询。所有类别强制 owner 过滤，只读、不写任何表。

use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::search::dto::{SearchItem, SearchResultData};
use crate::shared::{AppError, AppResult};

pub async fn search(
    pool: &PgPool,
    owner_id: Uuid,
    raw_query: &str,
    limit_per_kind: i64,
) -> AppResult<SearchResultData> {
    let query = raw_query.trim();
    if query.is_empty() {
        return Err(AppError::Validation("搜索关键词不能为空".to_string()));
    }
    if query.chars().count() > 100 {
        return Err(AppError::Validation("搜索关键词过长".to_string()));
    }
    let pattern = format!("%{}%", query.replace('%', "\\%").replace('_', "\\_"));
    let mut items = Vec::new();

    let projects = sqlx::query_as::<_, (Uuid, String, Option<String>)>(
        "SELECT id, name, description FROM learning_projects \
         WHERE owner_id = $1 AND status <> 'deleting' \
           AND (name ILIKE $2 OR COALESCE(description, '') ILIKE $2) \
         ORDER BY updated_at DESC LIMIT $3",
    )
    .bind(owner_id)
    .bind(&pattern)
    .bind(limit_per_kind)
    .fetch_all(pool)
    .await?;
    for (id, name, description) in projects {
        items.push(SearchItem {
            kind: "project".to_string(),
            id,
            title: name,
            subtitle: description,
            project_id: Some(id),
            project_name: None,
            route: format!("/projects/{id}"),
        });
    }

    let tasks = sqlx::query_as::<_, (Uuid, String, Option<String>, Uuid, String)>(
        "SELECT t.id, t.title, t.description, t.project_id, p.name \
         FROM learning_tasks t JOIN learning_projects p ON p.id = t.project_id \
         WHERE p.owner_id = $1 AND t.deleted_at IS NULL \
           AND (t.title ILIKE $2 OR COALESCE(t.description, '') ILIKE $2) \
         ORDER BY t.updated_at DESC LIMIT $3",
    )
    .bind(owner_id)
    .bind(&pattern)
    .bind(limit_per_kind)
    .fetch_all(pool)
    .await?;
    for (id, title, description, project_id, project_name) in tasks {
        items.push(SearchItem {
            kind: "task".to_string(),
            id,
            title,
            subtitle: description,
            project_id: Some(project_id),
            project_name: Some(project_name),
            route: format!("/projects/{project_id}/tasks/{id}"),
        });
    }

    let contents = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            Option<String>,
            Option<Uuid>,
            Option<Uuid>,
            Option<String>,
        ),
    >(
        "SELECT c.id, c.title, c.description, pc.id, pc.project_id, p.name \
         FROM learning_contents c \
         LEFT JOIN project_contents pc ON pc.content_id = c.id \
         LEFT JOIN learning_projects p ON p.id = pc.project_id AND p.owner_id = c.owner_id \
         WHERE c.owner_id = $1 AND c.status = 'active' \
           AND (c.title ILIKE $2 OR COALESCE(c.description, '') ILIKE $2) \
         ORDER BY c.updated_at DESC LIMIT $3",
    )
    .bind(owner_id)
    .bind(&pattern)
    .bind(limit_per_kind)
    .fetch_all(pool)
    .await?;
    for (id, title, description, project_content_id, project_id, project_name) in contents {
        let route = match (project_id, project_content_id) {
            (Some(project_id), Some(project_content_id)) => {
                format!("/projects/{project_id}/mastery/{project_content_id}")
            }
            _ => "/projects".to_string(),
        };
        items.push(SearchItem {
            kind: "content".to_string(),
            id,
            title,
            subtitle: description,
            project_id,
            project_name,
            route,
        });
    }

    let reviews = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            String,
            Option<Uuid>,
            Option<Uuid>,
            Option<String>,
        ),
    >(
        "SELECT r.id, c.title, r.status, r.project_content_id, pc.project_id, p.name \
         FROM review_items r \
         JOIN learning_contents c ON c.id = r.content_id \
         LEFT JOIN project_contents pc ON pc.id = r.project_content_id \
         LEFT JOIN learning_projects p ON p.id = pc.project_id \
         WHERE r.owner_id = $1 AND c.title ILIKE $2 \
         ORDER BY r.next_review_at ASC NULLS LAST LIMIT $3",
    )
    .bind(owner_id)
    .bind(&pattern)
    .bind(limit_per_kind)
    .fetch_all(pool)
    .await?;
    for (id, title, status, _project_content_id, project_id, project_name) in reviews {
        let route = match project_id {
            Some(project_id) => format!("/projects/{project_id}/reviews"),
            None => "/reviews".to_string(),
        };
        items.push(SearchItem {
            kind: "review".to_string(),
            id,
            title,
            subtitle: Some(format!("复习状态：{status}")),
            project_id,
            project_name,
            route,
        });
    }

    let total = items.len() as i64;
    Ok(SearchResultData {
        query: query.to_string(),
        items,
        total,
    })
}
