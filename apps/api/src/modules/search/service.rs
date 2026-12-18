use sqlx::PgPool;
use uuid::Uuid;

use crate::shared::error::ServiceError;

use super::model::{SearchResponse, SearchResultItem};
use super::repo;

const MAX_QUERY_CHARS: usize = 100;
const ENTITY_TYPES: [&str; 8] = [
    "project",
    "stage",
    "goal",
    "task",
    "record_entry",
    "kb_document",
    "analysis_report",
    "attachment",
];

/// Search the current account's learning entities and current KB versions.
#[allow(clippy::too_many_arguments)]
pub async fn search(
    pool: &PgPool,
    user_id: Uuid,
    query: Option<&str>,
    types: Option<&str>,
    project_id: Option<Uuid>,
    tag_id: Option<Uuid>,
    include_archived: bool,
) -> Result<SearchResponse, ServiceError> {
    let query = query.unwrap_or("").trim();
    if query.is_empty() {
        return Err(ServiceError::validation("q", "搜索关键词不能为空"));
    }
    if query.chars().count() > MAX_QUERY_CHARS {
        return Err(ServiceError::validation(
            "q",
            format!("搜索关键词不能超过 {MAX_QUERY_CHARS} 个字符"),
        ));
    }

    let types = parse_types(types)?;
    let pattern = format!("%{}%", escape_like(query));
    let items: Vec<SearchResultItem> = repo::search(
        pool,
        user_id,
        &pattern,
        project_id,
        tag_id,
        types,
        include_archived,
    )
    .await?;

    Ok(SearchResponse {
        query: query.to_owned(),
        items,
    })
}

fn parse_types(raw: Option<&str>) -> Result<Option<Vec<String>>, ServiceError> {
    let raw = raw.map(str::trim).filter(|value| !value.is_empty());
    let Some(raw) = raw else {
        return Ok(None);
    };

    let mut types = Vec::new();
    for part in raw.split(',') {
        let value = part.trim().to_ascii_lowercase();
        if value.is_empty() {
            continue;
        }
        if !ENTITY_TYPES.contains(&value.as_str()) {
            return Err(ServiceError::validation(
                "types",
                "实体类型必须为 project、stage、goal、task、record_entry、kb_document、analysis_report 或 attachment",
            ));
        }
        if !types.contains(&value) {
            types.push(value);
        }
    }
    if types.is_empty() {
        Ok(None)
    } else {
        Ok(Some(types))
    }
}

fn escape_like(raw: &str) -> String {
    let mut escaped = String::with_capacity(raw.len());
    for character in raw.chars() {
        if matches!(character, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}
