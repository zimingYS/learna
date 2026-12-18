use chrono::Utc;
use regex::RegexBuilder;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::projects;
use crate::shared::error::{ServiceError, is_unique_violation};
use crate::shared::id::new_id;

use super::model::{
    CreateAnnotationRequest, CreateDocumentRequest, CreateFolderRequest, CreateReferenceRequest,
    KbAnnotation, KbAnnotationList, KbDocument, KbDocumentList, KbDocumentReferenceList,
    KbDocumentVersion, KbFolder, KbSearchItem, KbSearchResponse, KbTreeResponse, KbVersionList,
    PublishDocumentRequest, RestoreVersionRequest, UpdateAnnotationRequest, UpdateDocumentRequest,
    UpdateFolderRequest,
};
use super::repo;

const FOLDER_NAME_MAX_CHARS: usize = 120;
const DOCUMENT_TITLE_MAX_CHARS: usize = 200;
const DOCUMENT_CONTENT_MAX_CHARS: usize = 200_000;
const SEARCH_QUERY_MAX_CHARS: usize = 100;
const SNIPPET_MAX_CHARS: usize = 120;
const CHANGE_NOTE_MAX_CHARS: usize = 200;
const ANNOTATION_MAX_CHARS: usize = 2000;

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

fn validate_optional_note(raw: Option<&str>) -> Result<Option<String>, ServiceError> {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok(None),
        Some(value) if value.chars().count() <= CHANGE_NOTE_MAX_CHARS => Ok(Some(value.to_owned())),
        Some(_) => Err(ServiceError::validation(
            "changeNote",
            format!("版本说明不能超过 {CHANGE_NOTE_MAX_CHARS} 个字符"),
        )),
    }
}

fn map_folder_write_error(error: sqlx::Error) -> ServiceError {
    if is_unique_violation(&error) {
        ServiceError::FolderNameTaken
    } else {
        ServiceError::from(error)
    }
}

async fn ensure_project_read(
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

async fn validate_parent(
    connection: &mut sqlx::PgConnection,
    user_id: Uuid,
    scope: &str,
    project_id: Option<Uuid>,
    parent_id: Uuid,
    field: &str,
) -> Result<(), ServiceError> {
    let parent = repo::find_folder_tx(connection, user_id, parent_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if parent.scope != scope || parent.project_id != project_id {
        return Err(ServiceError::validation(
            field,
            "文件夹与当前知识库范围不一致",
        ));
    }
    Ok(())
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

pub async fn get_tree(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<KbTreeResponse, ServiceError> {
    ensure_project_read(pool, user_id, project_id).await?;
    let folders = repo::list_folders(pool, user_id, "project", Some(project_id)).await?;
    let documents =
        repo::list_document_summaries(pool, user_id, "project", Some(project_id)).await?;
    let references = repo::list_references(pool, user_id, project_id).await?;
    Ok(KbTreeResponse {
        folders,
        documents,
        references,
    })
}

pub async fn get_public_tree(pool: &PgPool, user_id: Uuid) -> Result<KbTreeResponse, ServiceError> {
    let folders = repo::list_folders(pool, user_id, "public", None).await?;
    let documents = repo::list_document_summaries(pool, user_id, "public", None).await?;
    Ok(KbTreeResponse {
        folders,
        documents,
        references: Vec::new(),
    })
}

pub async fn search(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    query: Option<&str>,
) -> Result<KbSearchResponse, ServiceError> {
    ensure_project_read(pool, user_id, project_id).await?;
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
    let rows = repo::search_documents(pool, user_id, project_id, &pattern).await?;
    let items = rows
        .into_iter()
        .map(
            |(id, folder_id, title, content_md, updated_at)| KbSearchItem {
                id,
                folder_id,
                snippet: make_snippet(&content_md, trimmed),
                title,
                updated_at,
            },
        )
        .collect();
    Ok(KbSearchResponse { items })
}

async fn create_folder_in_scope(
    pool: &PgPool,
    user_id: Uuid,
    scope: &str,
    project_id: Option<Uuid>,
    request: CreateFolderRequest,
) -> Result<KbFolder, ServiceError> {
    if let Some(project_id) = project_id {
        projects::ensure_project_writable(pool, user_id, project_id).await?;
    }
    let name = validate_required_text(
        request.name.as_deref(),
        "name",
        "文件夹名称",
        FOLDER_NAME_MAX_CHARS,
    )?;
    let mut transaction = pool.begin().await?;
    if let Some(parent_id) = request.parent_id {
        validate_parent(
            &mut transaction,
            user_id,
            scope,
            project_id,
            parent_id,
            "parentId",
        )
        .await?;
    }
    let folder = repo::insert_folder_tx(
        &mut transaction,
        user_id,
        scope,
        project_id,
        request.parent_id,
        new_id(),
        &name,
        Utc::now(),
    )
    .await
    .map_err(map_folder_write_error)?;
    transaction.commit().await?;
    Ok(folder)
}

pub async fn create_folder(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    request: CreateFolderRequest,
) -> Result<KbFolder, ServiceError> {
    create_folder_in_scope(pool, user_id, "project", Some(project_id), request).await
}

pub async fn create_public_folder(
    pool: &PgPool,
    user_id: Uuid,
    request: CreateFolderRequest,
) -> Result<KbFolder, ServiceError> {
    create_folder_in_scope(pool, user_id, "public", None, request).await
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
    if let Some(project_id) = current.project_id {
        projects::ensure_project_writable(pool, user_id, project_id).await?;
    }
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
                validate_parent(
                    &mut transaction,
                    user_id,
                    &current.scope,
                    current.project_id,
                    parent_id,
                    "parentId",
                )
                .await?;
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
    let folder = repo::find_folder_tx(&mut transaction, user_id, folder_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if let Some(project_id) = folder.project_id {
        projects::ensure_project_writable(pool, user_id, project_id).await?;
    }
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

async fn create_document_in_scope(
    pool: &PgPool,
    user_id: Uuid,
    scope: &str,
    project_id: Option<Uuid>,
    request: CreateDocumentRequest,
) -> Result<KbDocument, ServiceError> {
    if let Some(project_id) = project_id {
        projects::ensure_project_writable(pool, user_id, project_id).await?;
    }
    let title = validate_required_text(
        request.title.as_deref(),
        "title",
        "文档标题",
        DOCUMENT_TITLE_MAX_CHARS,
    )?;
    let content_md = validate_document_content(request.content_md.as_deref())?;
    let mut transaction = pool.begin().await?;
    if let Some(folder_id) = request.folder_id {
        validate_parent(
            &mut transaction,
            user_id,
            scope,
            project_id,
            folder_id,
            "folderId",
        )
        .await?;
    }
    let now = Utc::now();
    let document_id = new_id();
    repo::insert_document_tx(
        &mut transaction,
        user_id,
        scope,
        project_id,
        request.folder_id,
        document_id,
        &title,
        &content_md,
        request.ai_excluded.unwrap_or(false),
        now,
    )
    .await?;
    let version = repo::insert_version_tx(
        &mut transaction,
        new_id(),
        user_id,
        document_id,
        1,
        &content_md,
        None,
        Some("initial"),
        true,
        now,
    )
    .await?;
    repo::set_current_version_tx(&mut transaction, user_id, document_id, version.id, now).await?;
    transaction.commit().await?;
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
    create_document_in_scope(pool, user_id, "project", Some(project_id), request).await
}

pub async fn create_public_document(
    pool: &PgPool,
    user_id: Uuid,
    request: CreateDocumentRequest,
) -> Result<KbDocument, ServiceError> {
    create_document_in_scope(pool, user_id, "public", None, request).await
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
    if let Some(project_id) = current.project_id {
        projects::ensure_project_writable(pool, user_id, project_id).await?;
    }
    if request.title.is_none()
        && request.folder_id.is_none()
        && request.content_md.is_none()
        && request.ai_excluded.is_none()
    {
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
                validate_parent(
                    &mut transaction,
                    user_id,
                    &current.scope,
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

fn check_expected_version(expected: Option<i32>, current: Option<i32>) -> Result<(), ServiceError> {
    if let Some(expected) = expected
        && Some(expected) != current
    {
        return Err(ServiceError::conflict(
            "kb_version_conflict",
            "文档当前版本已变化，请刷新后重试",
        ));
    }
    Ok(())
}

pub async fn publish_document(
    pool: &PgPool,
    user_id: Uuid,
    document_id: Uuid,
    request: PublishDocumentRequest,
) -> Result<KbDocumentVersion, ServiceError> {
    let change_note = validate_optional_note(request.change_note.as_deref())?;
    let mut transaction = pool.begin().await?;
    let document = repo::find_document_tx(&mut transaction, user_id, document_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if let Some(project_id) = document.project_id {
        projects::ensure_project_writable(pool, user_id, project_id).await?;
    }
    check_expected_version(request.expected_version, document.current_version)?;
    if let Some(attachment_id) = request.attachment_id {
        crate::modules::attachments::service::ensure_active(pool, user_id, attachment_id).await?;
    }
    let next_version = document.current_version.unwrap_or(0) + 1;
    repo::clear_current_version_tx(&mut transaction, user_id, document_id).await?;
    let version = repo::insert_version_tx(
        &mut transaction,
        new_id(),
        user_id,
        document_id,
        next_version,
        &document.content_md,
        request.attachment_id,
        change_note.as_deref(),
        true,
        Utc::now(),
    )
    .await?;
    repo::set_current_version_tx(
        &mut transaction,
        user_id,
        document_id,
        version.id,
        Utc::now(),
    )
    .await?;
    transaction.commit().await?;
    Ok(version)
}

pub async fn restore_version(
    pool: &PgPool,
    user_id: Uuid,
    document_id: Uuid,
    request: RestoreVersionRequest,
) -> Result<KbDocumentVersion, ServiceError> {
    let Some(version_number) = request.version else {
        return Err(ServiceError::validation("version", "version 不能为空"));
    };
    let mut transaction = pool.begin().await?;
    let document = repo::find_document_tx(&mut transaction, user_id, document_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if let Some(project_id) = document.project_id {
        projects::ensure_project_writable(pool, user_id, project_id).await?;
    }
    check_expected_version(request.expected_version, document.current_version)?;
    let old_version = repo::find_version(pool, user_id, document_id, version_number)
        .await?
        .ok_or(ServiceError::NotFound)?;
    let next_version = document.current_version.unwrap_or(0) + 1;
    repo::clear_current_version_tx(&mut transaction, user_id, document_id).await?;
    let version = repo::insert_version_tx(
        &mut transaction,
        new_id(),
        user_id,
        document_id,
        next_version,
        &old_version.content_md,
        old_version.attachment_id,
        Some(&format!("restored from v{version_number}")),
        true,
        Utc::now(),
    )
    .await?;
    repo::set_current_version_tx(
        &mut transaction,
        user_id,
        document_id,
        version.id,
        Utc::now(),
    )
    .await?;
    sqlx::query(
        "UPDATE kb_documents SET content_md = $3, draft_revision = draft_revision + 1, \
         updated_at = now() WHERE id = $1 AND user_id = $2",
    )
    .bind(document_id)
    .bind(user_id)
    .bind(&old_version.content_md)
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(version)
}

pub async fn list_versions(
    pool: &PgPool,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<KbVersionList, ServiceError> {
    repo::find_document(pool, user_id, document_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    Ok(KbVersionList {
        items: repo::list_versions(pool, user_id, document_id).await?,
    })
}

pub async fn delete_document(
    pool: &PgPool,
    user_id: Uuid,
    document_id: Uuid,
    confirm_references: bool,
) -> Result<(), ServiceError> {
    let mut transaction = pool.begin().await?;
    let document = repo::find_document_tx(&mut transaction, user_id, document_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if let Some(project_id) = document.project_id {
        projects::ensure_project_writable(pool, user_id, project_id).await?;
    }
    if document.scope == "public" {
        let references =
            repo::list_document_referencing_projects(pool, user_id, document_id).await?;
        if !references.is_empty() && !confirm_references {
            return Err(ServiceError::conflict(
                "kb_document_referenced",
                "公共文档仍被项目引用，请确认引用方列表后携带 confirm=true 删除",
            ));
        }
    }
    repo::soft_delete_document_tx(&mut transaction, user_id, document_id).await?;
    transaction.commit().await?;
    Ok(())
}

pub async fn list_document_references(
    pool: &PgPool,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<KbDocumentReferenceList, ServiceError> {
    repo::find_document(pool, user_id, document_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    Ok(KbDocumentReferenceList {
        items: repo::list_document_referencing_projects(pool, user_id, document_id).await?,
    })
}

pub async fn undelete_document(
    pool: &PgPool,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<KbDocument, ServiceError> {
    let mut transaction = pool.begin().await?;
    let document = repo::restore_document_tx(&mut transaction, user_id, document_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    transaction.commit().await?;
    if let Some(project_id) = document.project_id {
        projects::ensure_project_writable(pool, user_id, project_id).await?;
    }
    Ok(document)
}

pub async fn purge_document(
    pool: &PgPool,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<(), ServiceError> {
    let mut transaction = pool.begin().await?;
    if !repo::purge_document_tx(&mut transaction, user_id, document_id).await? {
        return Err(ServiceError::NotFound);
    }
    transaction.commit().await?;
    Ok(())
}

pub async fn list_recycle(pool: &PgPool, user_id: Uuid) -> Result<KbDocumentList, ServiceError> {
    Ok(KbDocumentList {
        items: repo::list_recycle(pool, user_id).await?,
    })
}

pub async fn make_public(
    pool: &PgPool,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<KbDocument, ServiceError> {
    let mut transaction = pool.begin().await?;
    let document = repo::find_document_tx(&mut transaction, user_id, document_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    let Some(project_id) = document.project_id else {
        return Err(ServiceError::validation("scope", "文档已经是公共文档"));
    };
    projects::ensure_project_writable(pool, user_id, project_id).await?;
    let public_document = repo::make_public_tx(&mut transaction, user_id, document_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    repo::insert_reference_tx(&mut transaction, user_id, project_id, document_id, new_id()).await?;
    transaction.commit().await?;
    Ok(public_document)
}

pub async fn add_reference(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    request: CreateReferenceRequest,
) -> Result<KbTreeResponse, ServiceError> {
    projects::ensure_project_writable(pool, user_id, project_id).await?;
    let Some(document_id) = request.document_id else {
        return Err(ServiceError::validation(
            "documentId",
            "documentId 不能为空",
        ));
    };
    let document = repo::find_document(pool, user_id, document_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if document.scope != "public" {
        return Err(ServiceError::validation(
            "documentId",
            "只能引用公共文档到项目",
        ));
    }
    let mut transaction = pool.begin().await?;
    repo::insert_reference_tx(&mut transaction, user_id, project_id, document_id, new_id()).await?;
    transaction.commit().await?;
    get_tree(pool, user_id, project_id).await
}

pub async fn delete_reference(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    document_id: Uuid,
) -> Result<(), ServiceError> {
    projects::ensure_project_writable(pool, user_id, project_id).await?;
    let mut transaction = pool.begin().await?;
    if !repo::delete_reference_tx(&mut transaction, user_id, project_id, document_id).await? {
        return Err(ServiceError::NotFound);
    }
    transaction.commit().await?;
    Ok(())
}

async fn project_document_exists(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    document_id: Uuid,
) -> Result<bool, ServiceError> {
    let document = repo::find_document(pool, user_id, document_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if document.scope == "project" {
        return Ok(document.project_id == Some(project_id));
    }
    let exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (SELECT 1 FROM kb_document_refs \
         WHERE user_id = $1 AND project_id = $2 AND document_id = $3)",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(document_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub async fn list_annotations(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    document_id: Uuid,
) -> Result<KbAnnotationList, ServiceError> {
    ensure_project_read(pool, user_id, project_id).await?;
    if !project_document_exists(pool, user_id, project_id, document_id).await? {
        return Err(ServiceError::NotFound);
    }
    Ok(KbAnnotationList {
        items: repo::list_annotations(pool, user_id, project_id, document_id).await?,
    })
}

pub async fn create_annotation(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    document_id: Uuid,
    request: CreateAnnotationRequest,
) -> Result<KbAnnotation, ServiceError> {
    projects::ensure_project_writable(pool, user_id, project_id).await?;
    if !project_document_exists(pool, user_id, project_id, document_id).await? {
        return Err(ServiceError::NotFound);
    }
    let body = validate_required_text(
        request.body.as_deref(),
        "body",
        "批注内容",
        ANNOTATION_MAX_CHARS,
    )?;
    Ok(repo::insert_annotation(pool, new_id(), user_id, project_id, document_id, &body).await?)
}

pub async fn update_annotation(
    pool: &PgPool,
    user_id: Uuid,
    annotation_id: Uuid,
    request: UpdateAnnotationRequest,
) -> Result<KbAnnotation, ServiceError> {
    let body = validate_required_text(
        request.body.as_deref(),
        "body",
        "批注内容",
        ANNOTATION_MAX_CHARS,
    )?;
    let project_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT project_id FROM kb_document_annotations WHERE id = $1 AND user_id = $2",
    )
    .bind(annotation_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    let project_id = project_id.ok_or(ServiceError::NotFound)?;
    projects::ensure_project_writable(pool, user_id, project_id).await?;
    repo::update_annotation(pool, user_id, annotation_id, &body)
        .await?
        .ok_or(ServiceError::NotFound)
}

pub async fn delete_annotation(
    pool: &PgPool,
    user_id: Uuid,
    annotation_id: Uuid,
) -> Result<(), ServiceError> {
    let project_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT project_id FROM kb_document_annotations WHERE id = $1 AND user_id = $2",
    )
    .bind(annotation_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    let project_id = project_id.ok_or(ServiceError::NotFound)?;
    projects::ensure_project_writable(pool, user_id, project_id).await?;
    if repo::delete_annotation(pool, user_id, annotation_id).await? {
        Ok(())
    } else {
        Err(ServiceError::NotFound)
    }
}

/// Documents available for AI context assembly (excludes `ai_excluded` docs and
/// uses current published versions only).
pub async fn list_ai_documents(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<KbDocument>, ServiceError> {
    ensure_project_read(pool, user_id, project_id).await?;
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
