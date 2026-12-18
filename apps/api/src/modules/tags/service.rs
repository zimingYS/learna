use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::shared::error::{ServiceError, is_unique_violation};
use crate::shared::id::new_id;

use super::model::{
    AttachTagRequest, CreateTagCategoryRequest, CreateTagRequest, EntityTagsResponse, Tag,
    TagCategory, TagCategoryList, TagList, UpdateTagCategoryRequest, UpdateTagRequest,
};
use super::repo;

pub const MAX_TAG_NAME_CHARS: usize = 60;
pub const MAX_TAG_CATEGORY_NAME_CHARS: usize = 60;
pub const MAX_TAGS_PER_ACCOUNT: i64 = 500;
pub const MAX_TAG_CATEGORIES_PER_ACCOUNT: i64 = 100;
pub const MAX_TAGS_PER_ENTITY: i64 = 20;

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

pub async fn list_categories(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<TagCategoryList, ServiceError> {
    Ok(TagCategoryList {
        items: repo::list_categories(pool, user_id).await?,
    })
}

pub async fn create_category(
    pool: &PgPool,
    user_id: Uuid,
    request: CreateTagCategoryRequest,
) -> Result<TagCategory, ServiceError> {
    let name = validate_name(
        request.name.as_deref(),
        "name",
        "分类名称",
        MAX_TAG_CATEGORY_NAME_CHARS,
    )?;
    if repo::category_name_taken(pool, user_id, &name, None).await? {
        return Err(ServiceError::conflict(
            "tag_category_name_conflict",
            "已存在同名标签分类",
        ));
    }
    if repo::count_categories(pool, user_id).await? >= MAX_TAG_CATEGORIES_PER_ACCOUNT {
        return Err(ServiceError::conflict(
            "tag_category_limit_exceeded",
            format!("标签分类不能超过 {MAX_TAG_CATEGORIES_PER_ACCOUNT} 个"),
        ));
    }
    let result = repo::insert_category(pool, user_id, new_id(), &name, Utc::now()).await;
    match result {
        Ok(category) => Ok(category),
        Err(error) if is_unique_violation(&error) => Err(ServiceError::conflict(
            "tag_category_name_conflict",
            "已存在同名标签分类",
        )),
        Err(error) => Err(ServiceError::Database(error)),
    }
}

pub async fn update_category(
    pool: &PgPool,
    user_id: Uuid,
    category_id: Uuid,
    request: UpdateTagCategoryRequest,
) -> Result<TagCategory, ServiceError> {
    let current = repo::find_category(pool, user_id, category_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    let name = match request.name.as_deref() {
        Some(raw) => validate_name(Some(raw), "name", "分类名称", MAX_TAG_CATEGORY_NAME_CHARS)?,
        None => current.name.clone(),
    };
    if repo::category_name_taken(pool, user_id, &name, Some(category_id)).await? {
        return Err(ServiceError::conflict(
            "tag_category_name_conflict",
            "已存在同名标签分类",
        ));
    }
    let result = repo::update_category(pool, user_id, category_id, &name, Utc::now()).await;
    match result {
        Ok(Some(category)) => Ok(category),
        Ok(None) => Err(ServiceError::NotFound),
        Err(error) if is_unique_violation(&error) => Err(ServiceError::conflict(
            "tag_category_name_conflict",
            "已存在同名标签分类",
        )),
        Err(error) => Err(ServiceError::Database(error)),
    }
}

pub async fn delete_category(
    pool: &PgPool,
    user_id: Uuid,
    category_id: Uuid,
) -> Result<(), ServiceError> {
    if repo::delete_category(pool, user_id, category_id).await? {
        Ok(())
    } else {
        Err(ServiceError::NotFound)
    }
}

pub async fn list_tags(
    pool: &PgPool,
    user_id: Uuid,
    scope: Option<&str>,
    project_id: Option<Uuid>,
    category_id: Option<Uuid>,
    keyword: Option<&str>,
) -> Result<TagList, ServiceError> {
    let scope = match scope.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => Some(validate_scope(value)?),
        None => None,
    };
    let pattern = keyword
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"));
    let tags = repo::list_tags(
        pool,
        user_id,
        scope,
        project_id,
        category_id,
        pattern.as_deref(),
    )
    .await?;
    Ok(TagList { items: tags })
}

pub async fn create_tag(
    pool: &PgPool,
    user_id: Uuid,
    request: CreateTagRequest,
) -> Result<Tag, ServiceError> {
    let name = validate_name(
        request.name.as_deref(),
        "name",
        "标签名称",
        MAX_TAG_NAME_CHARS,
    )?;
    let scope = validate_scope(
        request
            .scope
            .as_deref()
            .ok_or_else(|| ServiceError::validation("scope", "标签作用域不能为空"))?,
    )?;
    let project_id = match scope {
        "public" => {
            if request.project_id.is_some() {
                return Err(ServiceError::validation(
                    "projectId",
                    "公共标签不能指定项目",
                ));
            }
            None
        }
        _ => {
            let project_id = request
                .project_id
                .ok_or_else(|| ServiceError::validation("projectId", "项目标签必须指定项目"))?;
            if !repo::project_exists(pool, user_id, project_id).await? {
                return Err(ServiceError::NotFound);
            }
            Some(project_id)
        }
    };
    if let Some(category_id) = request.category_id
        && repo::find_category(pool, user_id, category_id)
            .await?
            .is_none()
    {
        return Err(ServiceError::NotFound);
    }
    ensure_name_available(pool, user_id, scope, project_id, &name, None).await?;
    if repo::count_tags(pool, user_id).await? >= MAX_TAGS_PER_ACCOUNT {
        return Err(ServiceError::conflict(
            "tag_limit_exceeded",
            format!("标签总数不能超过 {MAX_TAGS_PER_ACCOUNT} 个"),
        ));
    }
    let result = repo::insert_tag(
        pool,
        user_id,
        new_id(),
        scope,
        project_id,
        request.category_id,
        &name,
        Utc::now(),
    )
    .await;
    match result {
        Ok(tag) => Ok(tag),
        Err(error) if is_unique_violation(&error) => Err(ServiceError::conflict(
            "tag_name_conflict",
            "同作用域内已存在同名标签",
        )),
        Err(error) => Err(ServiceError::Database(error)),
    }
}

pub async fn update_tag(
    pool: &PgPool,
    user_id: Uuid,
    tag_id: Uuid,
    request: UpdateTagRequest,
) -> Result<Tag, ServiceError> {
    let current = repo::find_tag(pool, user_id, tag_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    let name = match request.name.as_deref() {
        Some(raw) => validate_name(Some(raw), "name", "标签名称", MAX_TAG_NAME_CHARS)?,
        None => current.name.clone(),
    };
    let category_id = match request.category_id {
        Some(Some(category_id)) => {
            if repo::find_category(pool, user_id, category_id)
                .await?
                .is_none()
            {
                return Err(ServiceError::NotFound);
            }
            Some(category_id)
        }
        Some(None) => None,
        None => current.category_id,
    };
    ensure_name_available(
        pool,
        user_id,
        validate_scope(&current.scope)?,
        current.project_id,
        &name,
        Some(tag_id),
    )
    .await?;
    let result = repo::update_tag(pool, user_id, tag_id, &name, category_id, Utc::now()).await;
    match result {
        Ok(Some(tag)) => Ok(tag),
        Ok(None) => Err(ServiceError::NotFound),
        Err(error) if is_unique_violation(&error) => Err(ServiceError::conflict(
            "tag_name_conflict",
            "同作用域内已存在同名标签",
        )),
        Err(error) => Err(ServiceError::Database(error)),
    }
}

pub async fn delete_tag(pool: &PgPool, user_id: Uuid, tag_id: Uuid) -> Result<(), ServiceError> {
    if repo::delete_tag(pool, user_id, tag_id).await? {
        Ok(())
    } else {
        Err(ServiceError::NotFound)
    }
}

pub async fn list_entity_tags(
    pool: &PgPool,
    user_id: Uuid,
    entity_type: &str,
    entity_id: Uuid,
) -> Result<EntityTagsResponse, ServiceError> {
    let entity_type = validate_entity_type(entity_type)?;
    require_entity(pool, user_id, entity_type, entity_id).await?;
    Ok(EntityTagsResponse {
        items: repo::entity_tags(pool, user_id, entity_type, entity_id).await?,
    })
}

pub async fn attach_tag(
    pool: &PgPool,
    user_id: Uuid,
    entity_type: &str,
    entity_id: Uuid,
    request: AttachTagRequest,
) -> Result<EntityTagsResponse, ServiceError> {
    let entity_type = validate_entity_type(entity_type)?;
    let entity_project_id = require_entity(pool, user_id, entity_type, entity_id).await?;
    let tag_id = request
        .tag_id
        .ok_or_else(|| ServiceError::validation("tagId", "标签 ID 不能为空"))?;
    let tag = repo::find_tag(pool, user_id, tag_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if let Some(tag_project_id) = tag.project_id
        && entity_project_id != Some(tag_project_id)
    {
        return Err(ServiceError::conflict(
            "tag_scope_mismatch",
            "项目标签只能挂到同一项目的实体",
        ));
    }
    if repo::count_entity_links(pool, user_id, entity_type, entity_id).await? >= MAX_TAGS_PER_ENTITY
    {
        return Err(ServiceError::conflict(
            "tag_limit_exceeded",
            format!("单个实体最多挂载 {MAX_TAGS_PER_ENTITY} 个标签"),
        ));
    }
    repo::insert_link(pool, user_id, tag_id, entity_type, entity_id, Utc::now()).await?;
    Ok(EntityTagsResponse {
        items: repo::entity_tags(pool, user_id, entity_type, entity_id).await?,
    })
}

pub async fn detach_tag(
    pool: &PgPool,
    user_id: Uuid,
    entity_type: &str,
    entity_id: Uuid,
    tag_id: Uuid,
) -> Result<(), ServiceError> {
    let entity_type = validate_entity_type(entity_type)?;
    require_entity(pool, user_id, entity_type, entity_id).await?;
    if repo::find_tag(pool, user_id, tag_id).await?.is_none() {
        return Err(ServiceError::NotFound);
    }
    repo::delete_link(pool, user_id, tag_id, entity_type, entity_id).await?;
    Ok(())
}

fn validate_name(
    raw: Option<&str>,
    field: &str,
    label: &str,
    max_chars: usize,
) -> Result<String, ServiceError> {
    let name = raw.unwrap_or("").trim();
    if name.is_empty() {
        return Err(ServiceError::validation(field, format!("{label}不能为空")));
    }
    if name.chars().count() > max_chars {
        return Err(ServiceError::validation(
            field,
            format!("{label}不能超过 {max_chars} 个字符"),
        ));
    }
    Ok(name.to_owned())
}

fn validate_scope(raw: &str) -> Result<&'static str, ServiceError> {
    match raw.trim() {
        "public" => Ok("public"),
        "project" => Ok("project"),
        _ => Err(ServiceError::validation(
            "scope",
            "标签作用域必须为 public 或 project",
        )),
    }
}

fn validate_entity_type(raw: &str) -> Result<&'static str, ServiceError> {
    let raw = raw.trim();
    ENTITY_TYPES
        .iter()
        .copied()
        .find(|value| *value == raw)
        .ok_or_else(|| {
            ServiceError::validation(
                "entityType",
                "实体类型必须为 project、stage、goal、task、record_entry、kb_document、analysis_report 或 attachment",
            )
        })
}

async fn ensure_name_available(
    pool: &PgPool,
    user_id: Uuid,
    scope: &str,
    project_id: Option<Uuid>,
    name: &str,
    exclude_id: Option<Uuid>,
) -> Result<(), ServiceError> {
    let conflict = if scope == "public" {
        repo::public_name_conflict(pool, user_id, name, exclude_id).await?
    } else {
        let project_id =
            project_id.ok_or_else(|| ServiceError::internal("project tag has no project"))?;
        repo::project_name_conflict(pool, user_id, project_id, name, exclude_id).await?
    };
    if conflict {
        return Err(ServiceError::conflict(
            "tag_name_conflict",
            "标签名与公共标签或同项目标签冲突",
        ));
    }
    Ok(())
}

async fn require_entity(
    pool: &PgPool,
    user_id: Uuid,
    entity_type: &str,
    entity_id: Uuid,
) -> Result<Option<Uuid>, ServiceError> {
    repo::resolve_entity_project(pool, user_id, entity_type, entity_id)
        .await?
        .ok_or(ServiceError::NotFound)
}
