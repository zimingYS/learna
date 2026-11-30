//! 实践成果域服务层：成果 CRUD、链接整体替换、技能点关联整体替换。
//!
//! 归属校验一律写进 SQL 的 `WHERE … owner_id = $n`：越权与不存在同为 404。
//! Phase 1 只处理链接类成果；附件不在本阶段（ADR-014 D-61）。

use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::dto::{
    ArtifactContentDto, ArtifactContentListData, ArtifactContentRow, ArtifactDetailDto,
    ArtifactLinkDto, ArtifactLinkRow, ArtifactListData, ArtifactListRow, ArtifactQuery,
    ArtifactRow, ArtifactSummaryDto, CreateArtifactRequest, ReplaceArtifactContentsRequest,
    UpdateArtifactRequest,
};
use super::rules::{self, NormalizedContent, NormalizedLink};
use crate::shared::enums::{ArtifactLinkType, ArtifactType, Contribution};
use crate::shared::{AppError, AppResult};

const DEFAULT_PAGE_SIZE: i64 = 10;
const MAX_PAGE_SIZE: i64 = 100;

const ARTIFACT_COLUMNS: &str = "id, owner_id, project_id, title, description, artifact_type, \
    created_at, updated_at";

const LIST_WHERE: &str = r#"
WHERE a.owner_id = $1
  AND ($2::uuid IS NULL OR a.project_id = $2)
  AND ($3::text IS NULL OR a.artifact_type = $3)
  AND ($4::text IS NULL OR a.title ILIKE '%' || $4 || '%')
  AND ($5::uuid IS NULL OR EXISTS (
      SELECT 1 FROM artifact_content_relations acr
      WHERE acr.artifact_id = a.id AND acr.content_id = $5
  ))
"#;

// ==================== 列表 ====================

pub async fn list(
    conn: &mut PgConnection,
    owner_id: Uuid,
    query: &ArtifactQuery,
) -> AppResult<ArtifactListData> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query
        .page_size
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let offset = (page - 1) * page_size;

    let artifact_type = query
        .artifact_type
        .as_deref()
        .map(rules::parse_artifact_type)
        .transpose()?
        .map(|value| value.as_str().to_string());
    let keyword = rules::normalize_keyword(query.keyword.as_deref())?;

    let count_sql = format!("SELECT COUNT(*) FROM artifacts a {LIST_WHERE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(owner_id)
        .bind(query.project_id)
        .bind(artifact_type.as_deref())
        .bind(keyword.as_deref())
        .bind(query.content_id)
        .fetch_one(&mut *conn)
        .await?;

    let list_sql = format!(
        "SELECT a.id, a.project_id, a.title, a.artifact_type, \
         (SELECT COUNT(*) FROM artifact_links al WHERE al.artifact_id = a.id) AS link_count, \
         (SELECT COUNT(*) FROM artifact_content_relations acr WHERE acr.artifact_id = a.id) AS content_count, \
         a.created_at, a.updated_at \
         FROM artifacts a {LIST_WHERE} \
         ORDER BY a.updated_at DESC, a.id DESC \
         LIMIT {page_size} OFFSET {offset}"
    );
    let rows: Vec<ArtifactListRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind(owner_id)
        .bind(query.project_id)
        .bind(artifact_type.as_deref())
        .bind(keyword.as_deref())
        .bind(query.content_id)
        .fetch_all(&mut *conn)
        .await?;

    let items = rows
        .into_iter()
        .map(row_to_summary)
        .collect::<AppResult<Vec<_>>>()?;
    Ok(ArtifactListData { items, total })
}

// ==================== 详情 ====================

pub async fn fetch(
    conn: &mut PgConnection,
    owner_id: Uuid,
    id: Uuid,
) -> AppResult<ArtifactDetailDto> {
    let artifact = fetch_row(conn, owner_id, id).await?;
    let links = load_links(conn, id).await?;
    let contents = load_contents(conn, id).await?;
    detail_from_rows(artifact, links, contents)
}

// ==================== 创建 ====================

pub async fn create(
    pool: &PgPool,
    owner_id: Uuid,
    req: &CreateArtifactRequest,
) -> AppResult<ArtifactDetailDto> {
    let title = rules::normalize_title(&req.title)?;
    let description = rules::normalize_description(req.description.as_deref())?;
    let artifact_type = rules::parse_artifact_type(&req.artifact_type)?;
    let links = rules::normalize_links(&req.links)?;

    let mut tx = pool.begin().await?;
    ensure_project_owned(&mut tx, owner_id, req.project_id).await?;

    let artifact_id: Uuid = sqlx::query_scalar(
        "INSERT INTO artifacts (owner_id, project_id, title, description, artifact_type) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(owner_id)
    .bind(req.project_id)
    .bind(&title)
    .bind(&description)
    .bind(artifact_type.as_str())
    .fetch_one(&mut *tx)
    .await?;

    insert_links(&mut tx, artifact_id, &links).await?;
    tx.commit().await?;

    let mut conn = pool.acquire().await?;
    fetch(&mut conn, owner_id, artifact_id).await
}

// ==================== 更新 ====================

pub async fn update(
    pool: &PgPool,
    owner_id: Uuid,
    id: Uuid,
    req: &UpdateArtifactRequest,
) -> AppResult<ArtifactDetailDto> {
    if req.project_id.is_some() || req.owner_id.is_some() || req.created_at.is_some() {
        return Err(AppError::Validation(
            "project_id / owner_id / created_at 不可修改".to_string(),
        ));
    }
    if req.title.is_none()
        && req.description.is_none()
        && req.artifact_type.is_none()
        && req.links.is_none()
    {
        return Err(AppError::Validation("至少提供一个可更新字段".to_string()));
    }

    let mut tx = pool.begin().await?;
    let current = sqlx::query_as::<_, ArtifactRow>(sqlx::AssertSqlSafe(format!(
        "SELECT {ARTIFACT_COLUMNS} FROM artifacts \
         WHERE id = $1 AND owner_id = $2 FOR UPDATE"
    )))
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("成果不存在".to_string()))?;

    let new_title = match req.title.as_deref() {
        Some(value) => rules::normalize_title(value)?,
        None => current.title.clone(),
    };
    let new_description = match &req.description {
        Some(value) => rules::normalize_description(value.as_deref())?,
        None => current.description.clone(),
    };
    let new_type = match req.artifact_type.as_deref() {
        Some(value) => rules::parse_artifact_type(value)?,
        None => ArtifactType::parse(&current.artifact_type)?,
    };

    let links_changed = req.links.is_some();
    let new_links = match req.links.as_deref() {
        Some(items) => rules::normalize_links(items)?,
        None => Vec::new(),
    };

    let scalar_changed = new_title != current.title
        || new_description != current.description
        || new_type.as_str() != current.artifact_type;

    if scalar_changed || links_changed {
        sqlx::query(
            "UPDATE artifacts SET title = $1, description = $2, artifact_type = $3, \
             updated_at = now() WHERE id = $4",
        )
        .bind(&new_title)
        .bind(&new_description)
        .bind(new_type.as_str())
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }

    if links_changed {
        sqlx::query("DELETE FROM artifact_links WHERE artifact_id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        insert_links(&mut tx, id, &new_links).await?;
    }

    tx.commit().await?;

    let mut conn = pool.acquire().await?;
    fetch(&mut conn, owner_id, id).await
}

// ==================== 删除 ====================

pub async fn delete(conn: &mut PgConnection, owner_id: Uuid, id: Uuid) -> AppResult<()> {
    let deleted: Option<Uuid> =
        sqlx::query_scalar("DELETE FROM artifacts WHERE id = $1 AND owner_id = $2 RETURNING id")
            .bind(id)
            .bind(owner_id)
            .fetch_optional(&mut *conn)
            .await?;

    if deleted.is_none() {
        return Err(AppError::NotFound("成果不存在".to_string()));
    }
    Ok(())
}

// ==================== 技能点关联 ====================

pub async fn list_contents(
    conn: &mut PgConnection,
    owner_id: Uuid,
    id: Uuid,
) -> AppResult<ArtifactContentListData> {
    ensure_artifact_owned(conn, owner_id, id).await?;
    let items = load_contents(conn, id)
        .await?
        .into_iter()
        .map(content_to_dto)
        .collect::<AppResult<Vec<_>>>()?;
    Ok(ArtifactContentListData {
        total: items.len() as i64,
        items,
    })
}

pub async fn replace_contents(
    pool: &PgPool,
    owner_id: Uuid,
    id: Uuid,
    req: &ReplaceArtifactContentsRequest,
) -> AppResult<ArtifactContentListData> {
    let items = rules::normalize_contents(&req.items)?;

    let mut tx = pool.begin().await?;
    let exists: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM artifacts WHERE id = $1 AND owner_id = $2 FOR UPDATE")
            .bind(id)
            .bind(owner_id)
            .fetch_optional(&mut *tx)
            .await?;
    if exists.is_none() {
        return Err(AppError::NotFound("成果不存在".to_string()));
    }

    if !items.is_empty() {
        let content_ids: Vec<Uuid> = items.iter().map(|item| item.content_id).collect();
        let found: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM learning_contents WHERE id = ANY($1) AND owner_id = $2",
        )
        .bind(&content_ids)
        .bind(owner_id)
        .fetch_one(&mut *tx)
        .await?;
        if found != content_ids.len() as i64 {
            return Err(AppError::Validation(
                "技能点不存在或不属于当前用户".to_string(),
            ));
        }
    }

    sqlx::query("DELETE FROM artifact_content_relations WHERE artifact_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    insert_contents(&mut tx, id, &items).await?;
    sqlx::query("UPDATE artifacts SET updated_at = now() WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    let mut conn = pool.acquire().await?;
    list_contents(&mut conn, owner_id, id).await
}

// ==================== 读取辅助 ====================

async fn fetch_row(conn: &mut PgConnection, owner_id: Uuid, id: Uuid) -> AppResult<ArtifactRow> {
    sqlx::query_as::<_, ArtifactRow>(sqlx::AssertSqlSafe(format!(
        "SELECT {ARTIFACT_COLUMNS} FROM artifacts WHERE id = $1 AND owner_id = $2"
    )))
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| AppError::NotFound("成果不存在".to_string()))
}

async fn ensure_artifact_owned(conn: &mut PgConnection, owner_id: Uuid, id: Uuid) -> AppResult<()> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM artifacts WHERE id = $1 AND owner_id = $2)",
    )
    .bind(id)
    .bind(owner_id)
    .fetch_one(&mut *conn)
    .await?;
    if !exists {
        return Err(AppError::NotFound("成果不存在".to_string()));
    }
    Ok(())
}

async fn load_links(conn: &mut PgConnection, artifact_id: Uuid) -> AppResult<Vec<ArtifactLinkRow>> {
    sqlx::query_as::<_, ArtifactLinkRow>(
        "SELECT id, artifact_id, link_type, url, title, created_at \
         FROM artifact_links WHERE artifact_id = $1 ORDER BY created_at, id",
    )
    .bind(artifact_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(AppError::from)
}

async fn load_contents(
    conn: &mut PgConnection,
    artifact_id: Uuid,
) -> AppResult<Vec<ArtifactContentRow>> {
    sqlx::query_as::<_, ArtifactContentRow>(
        "SELECT acr.content_id, lc.title, acr.contribution \
         FROM artifact_content_relations acr \
         JOIN learning_contents lc ON lc.id = acr.content_id \
         WHERE acr.artifact_id = $1 ORDER BY acr.created_at, acr.content_id",
    )
    .bind(artifact_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(AppError::from)
}

async fn ensure_project_owned(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<()> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM learning_projects WHERE id = $1 AND owner_id = $2)",
    )
    .bind(project_id)
    .bind(owner_id)
    .fetch_one(&mut **tx)
    .await?;
    if !exists {
        return Err(AppError::NotFound("项目不存在或不属于当前用户".to_string()));
    }
    Ok(())
}

async fn insert_links(
    tx: &mut Transaction<'_, Postgres>,
    artifact_id: Uuid,
    links: &[NormalizedLink],
) -> AppResult<()> {
    for link in links {
        sqlx::query(
            "INSERT INTO artifact_links (artifact_id, link_type, url, title) \
             VALUES ($1, $2, $3, $4)",
        )
        .bind(artifact_id)
        .bind(link.link_type.as_str())
        .bind(&link.url)
        .bind(&link.title)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

async fn insert_contents(
    tx: &mut Transaction<'_, Postgres>,
    artifact_id: Uuid,
    items: &[NormalizedContent],
) -> AppResult<()> {
    for item in items {
        sqlx::query(
            "INSERT INTO artifact_content_relations (artifact_id, content_id, contribution) \
             VALUES ($1, $2, $3)",
        )
        .bind(artifact_id)
        .bind(item.content_id)
        .bind(item.contribution.as_str())
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

// ==================== 行转换 ====================

fn row_to_summary(row: ArtifactListRow) -> AppResult<ArtifactSummaryDto> {
    Ok(ArtifactSummaryDto {
        id: row.id,
        project_id: row.project_id,
        title: row.title,
        artifact_type: ArtifactType::parse(&row.artifact_type)?,
        link_count: row.link_count,
        content_count: row.content_count,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

fn detail_from_rows(
    artifact: ArtifactRow,
    links: Vec<ArtifactLinkRow>,
    contents: Vec<ArtifactContentRow>,
) -> AppResult<ArtifactDetailDto> {
    Ok(ArtifactDetailDto {
        id: artifact.id,
        project_id: artifact.project_id,
        title: artifact.title,
        description: artifact.description,
        artifact_type: ArtifactType::parse(&artifact.artifact_type)?,
        links: links
            .into_iter()
            .map(link_to_dto)
            .collect::<AppResult<Vec<_>>>()?,
        contents: contents
            .into_iter()
            .map(content_to_dto)
            .collect::<AppResult<Vec<_>>>()?,
        created_at: artifact.created_at,
        updated_at: artifact.updated_at,
    })
}

fn link_to_dto(row: ArtifactLinkRow) -> AppResult<ArtifactLinkDto> {
    Ok(ArtifactLinkDto {
        link_type: ArtifactLinkType::parse(&row.link_type)?,
        url: row.url,
        title: row.title,
        created_at: row.created_at,
    })
}

fn content_to_dto(row: ArtifactContentRow) -> AppResult<ArtifactContentDto> {
    Ok(ArtifactContentDto {
        content_id: row.content_id,
        title: row.title,
        contribution: Contribution::parse(&row.contribution)?,
    })
}
