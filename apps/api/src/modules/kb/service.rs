use chrono::Utc;
use regex::RegexBuilder;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::projects;
use crate::shared::error::{ServiceError, is_unique_violation};
use crate::shared::id::new_id;

use super::model::{
    CreateDocumentRequest, CreateFolderRequest, KbDocument, KbFolder, KbSearchItem,
    KbSearchResponse, KbTreeResponse, UpdateDocumentRequest, UpdateFolderRequest,
};
use super::repo;

const FOLDER_NAME_MAX_CHARS: usize = 120;
const DOCUMENT_TITLE_MAX_CHARS: usize = 200;
const DOCUMENT_CONTENT_MAX_CHARS: usize = 200_000;
const SEARCH_QUERY_MAX_CHARS: usize = 100;
const SNIPPET_MAX_CHARS: usize = 120;

fn validate_required_text(
    raw: Option<&str>,
    field: &str,
    label: &str,
    max_chars: usize,
) -> Result<String, ServiceError> {
    let Some(raw) = raw else {
        return Err(ServiceError::validation(field, format!("{label}不能为空")));
    };
    let value = raw.trim();
    let length = value.chars().count();
    if value.is_empty() || length > max_chars {
        return Err(ServiceError::validation(
            field,
            format!("{label}长度需为 1–{max_chars} 个字符"),
        ));
    }

    Ok(value.to_owned())
}

fn validate_document_content(raw: Option<&str>) -> Result<String, ServiceError> {
    let content = raw.unwrap_or_default();
    if content.chars().count() > DOCUMENT_CONTENT_MAX_CHARS {
        return Err(ServiceError::validation(
            "contentMd",
            format!("正文长度不能超过 {DOCUMENT_CONTENT_MAX_CHARS} 个字符"),
        ));
    }

    Ok(content.to_owned())
}

fn map_folder_write_error(error: sqlx::Error) -> ServiceError {
    if is_unique_violation(&error) {
        ServiceError::FolderNameTaken
    } else {
        ServiceError::from(error)
    }
}

async fn ensure_project(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<(), ServiceError> {
    if projects::fetch_project_ref(pool, user_id, project_id)
        .await?
        .is_none()
    {
        return Err(ServiceError::NotFound);
    }
    Ok(())
}

async fn validate_parent_in_project(
    connection: &mut sqlx::PgConnection,
    user_id: Uuid,
    project_id: Uuid,
    parent_id: Uuid,
    field: &str,
) -> Result<(), ServiceError> {
    let parent = repo::find_folder_tx(connection, user_id, parent_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if parent.project_id != project_id {
        return Err(ServiceError::validation(field, "文件夹不属于该项目"));
    }
    Ok(())
}

pub async fn get_tree(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<KbTreeResponse, ServiceError> {
    ensure_project(pool, user_id, project_id).await?;
    let folders = repo::list_folders(pool, user_id, project_id).await?;
    let documents = repo::list_document_summaries(pool, user_id, project_id).await?;

    Ok(KbTreeResponse { folders, documents })
}

fn escape_like_pattern(raw: &str) -> String {
    let mut escaped = String::with_capacity(raw.len());
    for character in raw.chars() {
        if matches!(character, '%' | '_' | '\\') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    format!("%{escaped}%")
}

fn normalize_whitespace(content: &str) -> String {
    content.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn make_snippet(content: &str, query: &str) -> String {
    let plain = normalize_whitespace(content);
    let characters: Vec<char> = plain.chars().collect();
    if characters.len() <= SNIPPET_MAX_CHARS {
        return plain;
    }

    let match_position = RegexBuilder::new(&regex::escape(query))
        .case_insensitive(true)
        .build()
        .ok()
        .and_then(|regex| regex.find(&plain).map(|found| found.start()))
        .map(|byte_index| plain[..byte_index].chars().count());

    let start = match match_position {
        Some(position) if position > 40 => {
            (position - 40).min(characters.len() - SNIPPET_MAX_CHARS)
        }
        _ => 0,
    };
    let end = (start + SNIPPET_MAX_CHARS).min(characters.len());
    let snippet: String = characters[start..end].iter().collect();

    format!(
        "{}{}{}",
        if start > 0 { "…" } else { "" },
        snippet,
        if end < characters.len() { "…" } else { "" }
    )
}

pub async fn search(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    query: Option<&str>,
) -> Result<KbSearchResponse, ServiceError> {
    ensure_project(pool, user_id, project_id).await?;
    let Some(raw) = query else {
        return Err(ServiceError::validation("q", "搜索词不能为空"));
    };
    let trimmed = raw.trim();
    let length = trimmed.chars().count();
    if trimmed.is_empty() || length > SEARCH_QUERY_MAX_CHARS {
        return Err(ServiceError::validation(
            "q",
            format!("搜索词长度需为 1–{SEARCH_QUERY_MAX_CHARS} 个字符"),
        ));
    }

    let pattern = escape_like_pattern(trimmed);
    let documents = repo::search_documents(pool, user_id, project_id, &pattern).await?;
    let items = documents
        .into_iter()
        .map(|document| KbSearchItem {
            id: document.id,
            folder_id: document.folder_id,
            snippet: make_snippet(&document.content_md, trimmed),
            title: document.title,
            updated_at: document.updated_at,
        })
        .collect();

    Ok(KbSearchResponse { items })
}

pub async fn create_folder(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    request: CreateFolderRequest,
) -> Result<KbFolder, ServiceError> {
    ensure_project(pool, user_id, project_id).await?;
    let name = validate_required_text(
        request.name.as_deref(),
        "name",
        "文件夹名称",
        FOLDER_NAME_MAX_CHARS,
    )?;

    let mut transaction = pool.begin().await?;
    if let Some(parent_id) = request.parent_id {
        validate_parent_in_project(&mut transaction, user_id, project_id, parent_id, "parentId")
            .await?;
    }

    let now = Utc::now();
    let folder = repo::insert_folder_tx(
        &mut transaction,
        user_id,
        project_id,
        request.parent_id,
        new_id(),
        &name,
        now,
    )
    .await
    .map_err(map_folder_write_error)?;
    transaction.commit().await?;

    Ok(folder)
}

pub async fn update_folder(
    pool: &PgPool,
    user_id: Uuid,
    folder_id: Uuid,
    request: UpdateFolderRequest,
) -> Result<KbFolder, ServiceError> {
    let mut transaction = pool.begin().await?;
    let current = repo::find_folder_tx(&mut transaction, user_id, folder_id)
        .await?
        .ok_or(ServiceError::NotFound)?;

    if request.name.is_none() && request.parent_id.is_none() {
        return Err(ServiceError::validation("body", "至少需要修改一个字段"));
    }
    let name = match request.name.as_deref() {
        Some(raw) => {
            validate_required_text(Some(raw), "name", "文件夹名称", FOLDER_NAME_MAX_CHARS)?
        }
        None => current.name.clone(),
    };

    let parent_id = match request.parent_id {
        None => current.parent_id,
        Some(parent_id) => {
            if let Some(parent_id) = parent_id {
                if parent_id == folder_id {
                    return Err(ServiceError::validation(
                        "parentId",
                        "不能移动到自身或其后代",
                    ));
                }
                let parent = repo::find_folder_tx(&mut transaction, user_id, parent_id)
                    .await?
                    .ok_or(ServiceError::NotFound)?;
                if parent.project_id != current.project_id {
                    return Err(ServiceError::validation(
                        "parentId",
                        "目标父文件夹必须属于同一项目",
                    ));
                }
                if repo::is_in_subtree_tx(&mut transaction, user_id, folder_id, parent_id).await? {
                    return Err(ServiceError::validation(
                        "parentId",
                        "不能移动到自身或其后代",
                    ));
                }
            }
            parent_id
        }
    };

    let updated = repo::update_folder_tx(
        &mut transaction,
        user_id,
        folder_id,
        &name,
        parent_id,
        Utc::now(),
    )
    .await
    .map_err(map_folder_write_error)?
    .ok_or(ServiceError::NotFound)?;
    transaction.commit().await?;

    Ok(updated)
}

pub async fn delete_folder(
    pool: &PgPool,
    user_id: Uuid,
    folder_id: Uuid,
) -> Result<(), ServiceError> {
    let mut transaction = pool.begin().await?;
    repo::find_folder_tx(&mut transaction, user_id, folder_id)
        .await?
        .ok_or(ServiceError::NotFound)?;

    if repo::folder_has_children_tx(&mut transaction, user_id, folder_id).await?
        || repo::folder_has_documents_tx(&mut transaction, user_id, folder_id).await?
    {
        return Err(ServiceError::FolderNotEmpty);
    }

    repo::delete_folder_tx(&mut transaction, user_id, folder_id).await?;
    transaction.commit().await?;
    Ok(())
}

pub async fn get_document(
    pool: &PgPool,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<KbDocument, ServiceError> {
    repo::find_document(pool, user_id, document_id)
        .await?
        .ok_or(ServiceError::NotFound)
}

pub async fn create_document(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    request: CreateDocumentRequest,
) -> Result<KbDocument, ServiceError> {
    ensure_project(pool, user_id, project_id).await?;
    let title = validate_required_text(
        request.title.as_deref(),
        "title",
        "文档标题",
        DOCUMENT_TITLE_MAX_CHARS,
    )?;
    let content_md = validate_document_content(request.content_md.as_deref())?;

    let mut transaction = pool.begin().await?;
    if let Some(folder_id) = request.folder_id {
        validate_parent_in_project(&mut transaction, user_id, project_id, folder_id, "folderId")
            .await?;
    }

    let document = repo::insert_document_tx(
        &mut transaction,
        user_id,
        project_id,
        request.folder_id,
        new_id(),
        &title,
        &content_md,
        request.ai_excluded.unwrap_or(false),
        Utc::now(),
    )
    .await?;
    transaction.commit().await?;

    Ok(document)
}

pub async fn update_document(
    pool: &PgPool,
    user_id: Uuid,
    document_id: Uuid,
    request: UpdateDocumentRequest,
) -> Result<KbDocument, ServiceError> {
    let mut transaction = pool.begin().await?;
    let current = repo::find_document_tx(&mut transaction, user_id, document_id)
        .await?
        .ok_or(ServiceError::NotFound)?;

    let has_changes = request.title.is_some()
        || request.folder_id.is_some()
        || request.content_md.is_some()
        || request.ai_excluded.is_some();
    if !has_changes {
        return Err(ServiceError::validation("body", "至少需要修改一个字段"));
    }

    let title = match request.title.as_deref() {
        Some(raw) => {
            validate_required_text(Some(raw), "title", "文档标题", DOCUMENT_TITLE_MAX_CHARS)?
        }
        None => current.title.clone(),
    };
    let content_md = match request.content_md {
        Some(raw) => validate_document_content(Some(&raw))?,
        None => current.content_md.clone(),
    };
    let folder_id = match request.folder_id {
        None => current.folder_id,
        Some(folder_id) => {
            if let Some(folder_id) = folder_id {
                validate_parent_in_project(
                    &mut transaction,
                    user_id,
                    current.project_id,
                    folder_id,
                    "folderId",
                )
                .await?;
            }
            folder_id
        }
    };
    let ai_excluded = request.ai_excluded.unwrap_or(current.ai_excluded);

    let updated = repo::update_document_tx(
        &mut transaction,
        user_id,
        document_id,
        folder_id,
        &title,
        &content_md,
        ai_excluded,
        Utc::now(),
    )
    .await?
    .ok_or(ServiceError::NotFound)?;
    transaction.commit().await?;

    Ok(updated)
}

pub async fn delete_document(
    pool: &PgPool,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<(), ServiceError> {
    let mut transaction = pool.begin().await?;
    repo::find_document_tx(&mut transaction, user_id, document_id)
        .await?
        .ok_or(ServiceError::NotFound)?;

    repo::delete_document_tx(&mut transaction, user_id, document_id).await?;
    transaction.commit().await?;
    Ok(())
}

/// Documents available for AI context assembly (excludes `ai_excluded` docs).
pub async fn list_ai_documents(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<KbDocument>, ServiceError> {
    ensure_project(pool, user_id, project_id).await?;
    Ok(repo::list_ai_documents(pool, user_id, project_id).await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_like_wildcards() {
        assert_eq!(escape_like_pattern("50%_\\"), "%50\\%\\_\\\\%");
    }

    #[test]
    fn builds_a_compact_snippet_around_the_match() {
        let content = format!("{}需要查找的关键词{}", "甲".repeat(100), "乙".repeat(100));
        let snippet = make_snippet(&content, "关键词");
        assert!(snippet.contains("关键词"));
        assert!(snippet.starts_with('…'));
        assert!(snippet.ends_with('…'));
        assert!(snippet.chars().count() <= SNIPPET_MAX_CHARS + 2);
    }

    #[test]
    fn validates_folder_names_and_document_content() {
        assert_eq!(
            validate_required_text(
                Some("  数学  "),
                "name",
                "文件夹名称",
                FOLDER_NAME_MAX_CHARS
            )
            .unwrap(),
            "数学"
        );
        assert!(
            validate_required_text(Some("   "), "name", "文件夹名称", FOLDER_NAME_MAX_CHARS)
                .is_err()
        );
        assert!(
            validate_document_content(Some(&"字".repeat(DOCUMENT_CONTENT_MAX_CHARS + 1))).is_err()
        );
        assert!(validate_document_content(None).unwrap().is_empty());
    }
}
