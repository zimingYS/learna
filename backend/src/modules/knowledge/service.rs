//! 知识库域持久化。
//!
//! 关键边界：
//! - 删除知识库 / 目录节点**不删除** `learning_contents`，只解除挂载；
//! - 目录成环与深度在事务外的递归查询里校验，数据库 `CHECK` 只兜底自引用；
//! - 项目级目标掌握等级留在 `project_contents`，本模块绝不写 `target_mastery_level`；
//! - 解除知识库与项目关联只清理 `source_collection_id` 指向该库的行。

use sqlx::PgPool;
use uuid::Uuid;

use crate::infrastructure::storage::LocalStorage;
use crate::infrastructure::storage::traits::Storage;
use crate::modules::artifact::asset_rules;
use crate::modules::content::dto::CreateContentRequest;
use crate::modules::content::service as content_service;
use crate::modules::knowledge::dto::{
    AttachContentRequest, CollectionItem, CollectionListData, CollectionProjectListData,
    CollectionQuery, CollectionRow, CollectionStatusFilter, CreateCollectionRequest,
    CreateNodeContentRequest, CreateNodeRequest, CreateResourceRequest, LinkProjectRequest,
    NodeContentCreateData, NodeItem, NodeRow, NodeTreeData, ProjectLinkItem, ProjectLinkRow,
    ResourceItem, ResourceListData, ResourceRow, ResourceType, TreeNode, UpdateCollectionRequest,
    UpdateNodeRequest, UploadResourceInput,
};
use crate::modules::knowledge::rules;
use crate::shared::{AppError, AppResult, ContentStatus};

const COLLECTION_COLUMNS: &str = r#"
    c.id,
    c.name,
    c.description,
    c.cover_color,
    c.source,
    c.status,
    (SELECT COUNT(*) FROM collection_nodes n WHERE n.collection_id = c.id)::bigint AS node_count,
    (SELECT COUNT(*) FROM collection_nodes n WHERE n.collection_id = c.id AND n.content_id IS NOT NULL)::bigint AS content_count,
    c.created_at,
    c.updated_at
"#;

const NODE_COLUMNS: &str = r#"
    n.id,
    n.collection_id,
    n.parent_id,
    n.node_kind,
    n.title,
    n.content_id,
    lc.title AS content_title,
    lc.content_type AS content_type,
    lc.status AS content_status,
    n.sort_order,
    n.created_at,
    n.updated_at
"#;

const RESOURCE_COLUMNS: &str = r#"
    id,
    collection_id,
    node_id,
    title,
    resource_type,
    url,
    description,
    file_name,
    mime_type,
    size_bytes,
    created_at
"#;

// ---------------------------------------------------------------------------
// 归属校验
// ---------------------------------------------------------------------------

async fn ensure_collection_owned(
    pool: &PgPool,
    owner_id: Uuid,
    collection_id: Uuid,
) -> AppResult<()> {
    let exists = sqlx::query_scalar::<_, i32>(
        "SELECT 1 FROM learning_collections WHERE id = $1 AND owner_id = $2",
    )
    .bind(collection_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .is_some();
    if !exists {
        return Err(AppError::NotFound("知识库不存在".to_string()));
    }
    Ok(())
}

async fn ensure_project_owned(pool: &PgPool, owner_id: Uuid, project_id: Uuid) -> AppResult<()> {
    let exists = sqlx::query_scalar::<_, i32>(
        "SELECT 1 FROM learning_projects WHERE id = $1 AND owner_id = $2",
    )
    .bind(project_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .is_some();
    if !exists {
        return Err(AppError::NotFound("项目不存在".to_string()));
    }
    Ok(())
}

async fn ensure_content_attachable(
    pool: &PgPool,
    owner_id: Uuid,
    content_id: Uuid,
) -> AppResult<()> {
    let status = sqlx::query_scalar::<_, String>(
        "SELECT status FROM learning_contents WHERE id = $1 AND owner_id = $2",
    )
    .bind(content_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?;
    match status.as_deref() {
        None => Err(AppError::NotFound("学习内容不存在".to_string())),
        Some("archived") => Err(AppError::Validation(
            "已归档的学习内容不能挂载到目录".to_string(),
        )),
        Some(_) => Ok(()),
    }
}

async fn fetch_collection_row(
    pool: &PgPool,
    owner_id: Uuid,
    collection_id: Uuid,
) -> AppResult<CollectionItem> {
    let sql = format!(
        "SELECT {COLLECTION_COLUMNS} FROM learning_collections c \
         WHERE c.id = $1 AND c.owner_id = $2"
    );
    let row = sqlx::query_as::<_, CollectionRow>(sqlx::AssertSqlSafe(sql))
        .bind(collection_id)
        .bind(owner_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("知识库不存在".to_string()))?;
    CollectionItem::try_from(row)
}

async fn fetch_node(pool: &PgPool, owner_id: Uuid, node_id: Uuid) -> AppResult<NodeItem> {
    let sql = format!(
        "SELECT {NODE_COLUMNS} FROM collection_nodes n \
         LEFT JOIN learning_contents lc ON lc.id = n.content_id \
         WHERE n.id = $1 AND n.owner_id = $2"
    );
    let row = sqlx::query_as::<_, NodeRow>(sqlx::AssertSqlSafe(sql))
        .bind(node_id)
        .bind(owner_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("目录节点不存在".to_string()))?;
    NodeItem::try_from(row)
}

async fn ensure_parent_in_collection(
    pool: &PgPool,
    owner_id: Uuid,
    collection_id: Uuid,
    parent_id: Uuid,
) -> AppResult<()> {
    let exists = sqlx::query_scalar::<_, i32>(
        "SELECT 1 FROM collection_nodes \
         WHERE id = $1 AND collection_id = $2 AND owner_id = $3",
    )
    .bind(parent_id)
    .bind(collection_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .is_some();
    if !exists {
        return Err(AppError::Validation("父节点必须属于同一知识库".to_string()));
    }
    Ok(())
}

async fn node_kind_of(pool: &PgPool, owner_id: Uuid, node_id: Uuid) -> AppResult<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT node_kind FROM collection_nodes WHERE id = $1 AND owner_id = $2",
    )
    .bind(node_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("目录节点不存在".to_string()))
}

async fn ensure_parent_is_folder(pool: &PgPool, owner_id: Uuid, parent_id: Uuid) -> AppResult<()> {
    let kind = node_kind_of(pool, owner_id, parent_id).await?;
    if kind == "section" {
        return Err(AppError::Validation(
            "学习小节下不能创建子节点，请选择目录".to_string(),
        ));
    }
    Ok(())
}

async fn node_has_children(pool: &PgPool, owner_id: Uuid, node_id: Uuid) -> AppResult<bool> {
    let count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM collection_nodes WHERE parent_id = $1 AND owner_id = $2",
    )
    .bind(node_id)
    .bind(owner_id)
    .fetch_one(pool)
    .await?;
    Ok(count > 0)
}

async fn node_depth(pool: &PgPool, owner_id: Uuid, node_id: Uuid) -> AppResult<i32> {
    let sql = r#"
        WITH RECURSIVE chain AS (
            SELECT id, parent_id, 0 AS depth
            FROM collection_nodes
            WHERE id = $1 AND owner_id = $2
            UNION ALL
            SELECT c.id, c.parent_id, chain.depth + 1
            FROM collection_nodes c
            JOIN chain ON c.id = chain.parent_id
            WHERE chain.depth < $3
        )
        SELECT COALESCE(MAX(depth), 0) FROM chain
    "#;
    let depth = sqlx::query_scalar::<_, i32>(sql)
        .bind(node_id)
        .bind(owner_id)
        .bind(rules::MAX_NODE_DEPTH + 2)
        .fetch_one(pool)
        .await?;
    Ok(depth)
}

// ---------------------------------------------------------------------------
// 知识库
// ---------------------------------------------------------------------------

pub async fn list_collections(
    pool: &PgPool,
    owner_id: Uuid,
    query: CollectionQuery,
) -> AppResult<CollectionListData> {
    let (limit, offset) = query.window();
    let status = match query.status.unwrap_or(CollectionStatusFilter::Active) {
        CollectionStatusFilter::Active => ContentStatus::Active.as_str(),
        CollectionStatusFilter::Archived => ContentStatus::Archived.as_str(),
        CollectionStatusFilter::All => "all",
    };
    let pattern = query.q.as_deref().map(rules::escape_like);

    let sql = format!(
        r#"
        SELECT {COLLECTION_COLUMNS}
        FROM learning_collections c
        WHERE c.owner_id = $1
          AND ($2::text = 'all' OR c.status = $2)
          AND ($3::text IS NULL OR c.name ILIKE '%' || $3 || '%' ESCAPE '\')
        ORDER BY c.updated_at DESC, c.id DESC
        LIMIT $4 OFFSET $5
        "#
    );
    let rows = sqlx::query_as::<_, CollectionRow>(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(status)
        .bind(pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    let total = sqlx::query_scalar::<_, i64>(
        r#"
        SELECT COUNT(*) FROM learning_collections c
        WHERE c.owner_id = $1
          AND ($2::text = 'all' OR c.status = $2)
          AND ($3::text IS NULL OR c.name ILIKE '%' || $3 || '%' ESCAPE '\')
        "#,
    )
    .bind(owner_id)
    .bind(status)
    .bind(query.q.as_deref().map(rules::escape_like))
    .fetch_one(pool)
    .await?;

    let items = rows
        .into_iter()
        .map(CollectionItem::try_from)
        .collect::<AppResult<Vec<_>>>()?;
    Ok(CollectionListData { items, total })
}

pub async fn create_collection(
    pool: &PgPool,
    owner_id: Uuid,
    payload: CreateCollectionRequest,
) -> AppResult<CollectionItem> {
    let name = rules::ensure_collection_name(&payload.name)?;
    let description = rules::normalize_description(payload.description)?;
    let cover_color = rules::normalize_cover_color(payload.cover_color)?;

    let collection_id = sqlx::query_scalar::<_, Uuid>(
        r#"
        INSERT INTO learning_collections (owner_id, name, description, cover_color)
        VALUES ($1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(owner_id)
    .bind(name)
    .bind(description)
    .bind(cover_color)
    .fetch_one(pool)
    .await?;

    fetch_collection_row(pool, owner_id, collection_id).await
}

pub async fn detail_collection(
    pool: &PgPool,
    owner_id: Uuid,
    collection_id: Uuid,
) -> AppResult<CollectionItem> {
    fetch_collection_row(pool, owner_id, collection_id).await
}

pub async fn update_collection(
    pool: &PgPool,
    owner_id: Uuid,
    collection_id: Uuid,
    payload: UpdateCollectionRequest,
) -> AppResult<CollectionItem> {
    let current = fetch_collection_row(pool, owner_id, collection_id).await?;

    let name = match payload.name.as_deref() {
        Some(value) => Some(rules::ensure_collection_name(value)?),
        None => None,
    };
    let description_set = payload.description.is_some();
    let description = match payload.description {
        Some(Some(value)) => rules::normalize_description(Some(value))?,
        Some(None) => None,
        None => None,
    };
    let cover_set = payload.cover_color.is_some();
    let cover_color = match payload.cover_color {
        Some(Some(value)) => rules::normalize_cover_color(Some(value))?,
        Some(None) => None,
        None => None,
    };
    let status = payload.status.unwrap_or(current.status);

    let nothing_to_do =
        name.is_none() && !description_set && !cover_set && status == current.status;
    if nothing_to_do {
        return Ok(current);
    }

    sqlx::query(
        r#"
        UPDATE learning_collections
        SET name = COALESCE($2::text, name),
            description = CASE WHEN $3::bool THEN $4::text ELSE description END,
            cover_color = CASE WHEN $5::bool THEN $6::text ELSE cover_color END,
            status = $7,
            updated_at = now()
        WHERE id = $1 AND owner_id = $8
        "#,
    )
    .bind(collection_id)
    .bind(name)
    .bind(description_set)
    .bind(description)
    .bind(cover_set)
    .bind(cover_color)
    .bind(status.as_str())
    .bind(owner_id)
    .execute(pool)
    .await?;

    fetch_collection_row(pool, owner_id, collection_id).await
}

/// 删除知识库：默认归档；`purge=true` 彻底删除，但项目仍有关联时必须先解除。
pub async fn delete_collection(
    pool: &PgPool,
    storage: &LocalStorage,
    owner_id: Uuid,
    collection_id: Uuid,
    purge: bool,
) -> AppResult<()> {
    fetch_collection_row(pool, owner_id, collection_id).await?;

    if purge {
        let links = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM project_collections WHERE collection_id = $1",
        )
        .bind(collection_id)
        .fetch_one(pool)
        .await?;
        if links > 0 {
            return Err(AppError::Conflict(
                "知识库仍关联项目，请先解除关联再彻底删除".to_string(),
            ));
        }
        // 数据库级联会删除资料行，对象存储需要显式清理；删除失败只记日志，不回滚已提交事实
        let keys = sqlx::query_scalar::<_, String>(
            "SELECT storage_key FROM collection_resources \
             WHERE collection_id = $1 AND storage_key IS NOT NULL",
        )
        .bind(collection_id)
        .fetch_all(pool)
        .await?;
        sqlx::query("DELETE FROM learning_collections WHERE id = $1 AND owner_id = $2")
            .bind(collection_id)
            .bind(owner_id)
            .execute(pool)
            .await?;
        delete_stored_objects(storage, keys).await;
        return Ok(());
    }

    sqlx::query(
        "UPDATE learning_collections SET status = $2, updated_at = now() \
         WHERE id = $1 AND owner_id = $3",
    )
    .bind(collection_id)
    .bind(ContentStatus::Archived.as_str())
    .bind(owner_id)
    .execute(pool)
    .await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// 目录树
// ---------------------------------------------------------------------------

pub async fn node_tree(
    pool: &PgPool,
    owner_id: Uuid,
    collection_id: Uuid,
) -> AppResult<NodeTreeData> {
    ensure_collection_owned(pool, owner_id, collection_id).await?;

    let sql = format!(
        r#"
        SELECT {NODE_COLUMNS}
        FROM collection_nodes n
        LEFT JOIN learning_contents lc ON lc.id = n.content_id
        WHERE n.collection_id = $1 AND n.owner_id = $2
        ORDER BY n.sort_order ASC, n.created_at ASC, n.id ASC
        "#
    );
    let rows = sqlx::query_as::<_, NodeRow>(sqlx::AssertSqlSafe(sql))
        .bind(collection_id)
        .bind(owner_id)
        .fetch_all(pool)
        .await?;

    let total = rows.len() as i64;
    let items = rows
        .into_iter()
        .map(NodeItem::try_from)
        .collect::<AppResult<Vec<_>>>()?;
    let tree = build_tree(None, &items);
    Ok(NodeTreeData { items: tree, total })
}

fn build_tree(parent: Option<Uuid>, items: &[NodeItem]) -> Vec<TreeNode> {
    items
        .iter()
        .filter(|item| item.parent_id == parent)
        .map(|item| TreeNode {
            item: item.clone(),
            children: build_tree(Some(item.id), items),
        })
        .collect()
}

// ---------------------------------------------------------------------------
// 目录节点
// ---------------------------------------------------------------------------

pub async fn create_node(
    pool: &PgPool,
    owner_id: Uuid,
    collection_id: Uuid,
    payload: CreateNodeRequest,
) -> AppResult<NodeItem> {
    ensure_collection_owned(pool, owner_id, collection_id).await?;
    let title = rules::ensure_node_title(&payload.title)?;
    let sort_order = rules::ensure_sort_order(payload.sort_order.unwrap_or(0))?;

    if let Some(parent_id) = payload.parent_id {
        ensure_parent_in_collection(pool, owner_id, collection_id, parent_id).await?;
        ensure_parent_is_folder(pool, owner_id, parent_id).await?;
        let depth = node_depth(pool, owner_id, parent_id).await? + 1;
        rules::ensure_depth_within_limit(depth)?;
    }

    let node_id = sqlx::query_scalar::<_, Uuid>(
        r#"
        INSERT INTO collection_nodes
            (collection_id, owner_id, parent_id, node_kind, title, sort_order)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id
        "#,
    )
    .bind(collection_id)
    .bind(owner_id)
    .bind(payload.parent_id)
    .bind(payload.node_kind.as_str())
    .bind(title)
    .bind(sort_order)
    .fetch_one(pool)
    .await?;

    touch_collection(pool, owner_id, collection_id).await?;
    fetch_node(pool, owner_id, node_id).await
}

pub async fn update_node(
    pool: &PgPool,
    owner_id: Uuid,
    node_id: Uuid,
    payload: UpdateNodeRequest,
) -> AppResult<NodeItem> {
    let current = fetch_node(pool, owner_id, node_id).await?;

    let title = match payload.title.as_deref() {
        Some(value) => Some(rules::ensure_node_title(value)?),
        None => None,
    };
    let node_kind = payload.node_kind.map(|kind| kind.as_str().to_string());
    let sort_order = match payload.sort_order {
        Some(value) => Some(rules::ensure_sort_order(value)?),
        None => None,
    };

    let parent_set = payload.parent_id.is_some();
    let parent_value = payload.parent_id.flatten();
    if let Some(parent_id) = parent_value
        && Some(parent_id) != current.parent_id
    {
        ensure_parent_in_collection(pool, owner_id, current.collection_id, parent_id).await?;
        ensure_parent_is_folder(pool, owner_id, parent_id).await?;
        ensure_node_parent_attachable(pool, owner_id, node_id, parent_id).await?;
    }
    if payload.node_kind == Some(crate::modules::knowledge::dto::NodeKind::Section)
        && node_has_children(pool, owner_id, node_id).await?
    {
        return Err(AppError::Validation(
            "含子节点的目录不能改为学习小节".to_string(),
        ));
    }

    let nothing_to_do =
        title.is_none() && node_kind.is_none() && !parent_set && sort_order.is_none();
    if nothing_to_do {
        return Ok(current);
    }

    sqlx::query(
        r#"
        UPDATE collection_nodes
        SET title = COALESCE($2::text, title),
            node_kind = COALESCE($3::text, node_kind),
            parent_id = CASE WHEN $4::bool THEN $5::uuid ELSE parent_id END,
            sort_order = COALESCE($6::int, sort_order),
            updated_at = now()
        WHERE id = $1 AND owner_id = $7
        "#,
    )
    .bind(node_id)
    .bind(title)
    .bind(node_kind)
    .bind(parent_set)
    .bind(parent_value)
    .bind(sort_order)
    .bind(owner_id)
    .execute(pool)
    .await?;

    touch_collection(pool, owner_id, current.collection_id).await?;
    fetch_node(pool, owner_id, node_id).await
}

/// 移动节点时同时检查成环与整棵子树深度。
async fn ensure_node_parent_attachable(
    pool: &PgPool,
    owner_id: Uuid,
    node_id: Uuid,
    parent_id: Uuid,
) -> AppResult<()> {
    if parent_id == node_id {
        return Err(AppError::Validation("节点不能以自身为父节点".to_string()));
    }

    let chain_sql = r#"
        WITH RECURSIVE chain AS (
            SELECT id, parent_id, 0 AS depth
            FROM collection_nodes
            WHERE id = $1 AND owner_id = $3
            UNION ALL
            SELECT c.id, c.parent_id, chain.depth + 1
            FROM collection_nodes c
            JOIN chain ON c.id = chain.parent_id
            WHERE chain.depth < $4
        )
        SELECT
            COUNT(*) FILTER (WHERE id = $2)::bigint AS hits,
            COALESCE(MAX(depth), 0) AS depth
        FROM chain
    "#;
    let (hits, parent_depth) = sqlx::query_as::<_, (i64, i32)>(chain_sql)
        .bind(parent_id)
        .bind(node_id)
        .bind(owner_id)
        .bind(rules::MAX_NODE_DEPTH + 2)
        .fetch_one(pool)
        .await?;
    if hits > 0 {
        return Err(AppError::Validation("parent_id 会形成目录环".to_string()));
    }

    let height_sql = r#"
        WITH RECURSIVE subtree AS (
            SELECT id, 0 AS height
            FROM collection_nodes
            WHERE id = $1 AND owner_id = $2
            UNION ALL
            SELECT c.id, s.height + 1
            FROM collection_nodes c
            JOIN subtree s ON c.parent_id = s.id
            WHERE s.height < $3
        )
        SELECT COALESCE(MAX(height), 0) FROM subtree
    "#;
    let height = sqlx::query_scalar::<_, i32>(height_sql)
        .bind(node_id)
        .bind(owner_id)
        .bind(rules::MAX_NODE_DEPTH + 2)
        .fetch_one(pool)
        .await?;

    rules::ensure_depth_within_limit(parent_depth + 1 + height)
}

/// 删除目录节点（子目录随数据库外键级联），但被挂载的学习内容保留为独立资产。
pub async fn delete_node(
    pool: &PgPool,
    storage: &LocalStorage,
    owner_id: Uuid,
    node_id: Uuid,
) -> AppResult<()> {
    let current = fetch_node(pool, owner_id, node_id).await?;
    let keys = sqlx::query_scalar::<_, String>(
        r#"
        WITH RECURSIVE subtree AS (
            SELECT id FROM collection_nodes WHERE id = $1 AND owner_id = $2
            UNION ALL
            SELECT c.id FROM collection_nodes c JOIN subtree s ON c.parent_id = s.id
        )
        SELECT r.storage_key
        FROM collection_resources r
        JOIN subtree s ON s.id = r.node_id
        WHERE r.storage_key IS NOT NULL
        "#,
    )
    .bind(node_id)
    .bind(owner_id)
    .fetch_all(pool)
    .await?;
    sqlx::query("DELETE FROM collection_nodes WHERE id = $1 AND owner_id = $2")
        .bind(node_id)
        .bind(owner_id)
        .execute(pool)
        .await?;
    delete_stored_objects(storage, keys).await;
    touch_collection(pool, owner_id, current.collection_id).await?;
    Ok(())
}

async fn delete_stored_objects(storage: &LocalStorage, keys: Vec<String>) {
    for key in keys {
        if let Err(error) = storage.delete(&key).await {
            tracing::warn!(storage_key = %key, error = %error, "删除资料对象失败");
        }
    }
}

// ---------------------------------------------------------------------------
// 节点上的学习内容
// ---------------------------------------------------------------------------

pub async fn attach_node_content(
    pool: &PgPool,
    owner_id: Uuid,
    node_id: Uuid,
    payload: AttachContentRequest,
) -> AppResult<NodeItem> {
    let node = fetch_node(pool, owner_id, node_id).await?;
    ensure_content_attachable(pool, owner_id, payload.content_id).await?;

    sqlx::query(
        "UPDATE collection_nodes SET content_id = $2, updated_at = now() \
         WHERE id = $1 AND owner_id = $3",
    )
    .bind(node_id)
    .bind(payload.content_id)
    .bind(owner_id)
    .execute(pool)
    .await?;

    propagate_content_to_projects(pool, owner_id, node.collection_id, payload.content_id).await?;
    touch_collection(pool, owner_id, node.collection_id).await?;
    fetch_node(pool, owner_id, node_id).await
}

pub async fn detach_node_content(
    pool: &PgPool,
    owner_id: Uuid,
    node_id: Uuid,
) -> AppResult<NodeItem> {
    let node = fetch_node(pool, owner_id, node_id).await?;
    sqlx::query(
        "UPDATE collection_nodes SET content_id = NULL, updated_at = now() \
         WHERE id = $1 AND owner_id = $2",
    )
    .bind(node_id)
    .bind(owner_id)
    .execute(pool)
    .await?;
    touch_collection(pool, owner_id, node.collection_id).await?;
    fetch_node(pool, owner_id, node_id).await
}

pub async fn create_node_content(
    pool: &PgPool,
    owner_id: Uuid,
    node_id: Uuid,
    payload: CreateNodeContentRequest,
) -> AppResult<NodeContentCreateData> {
    let create_payload = CreateContentRequest {
        title: payload.title,
        content_type: payload.content_type,
        description: payload.description,
        body: payload.body,
        body_format: payload.body_format,
        source_url: payload.source_url,
        parent_id: None,
        metadata: None,
    };
    let content = content_service::create(pool, owner_id, create_payload).await?;
    let node = attach_node_content(
        pool,
        owner_id,
        node_id,
        AttachContentRequest {
            content_id: content.item.item.id,
        },
    )
    .await?;
    Ok(NodeContentCreateData { node, content })
}

/// 新挂载的内容若知识库已关联项目，同步为项目内容；已存在的项目内容不覆盖用户设置。
async fn propagate_content_to_projects(
    pool: &PgPool,
    owner_id: Uuid,
    collection_id: Uuid,
    content_id: Uuid,
) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO project_contents (project_id, content_id, source_collection_id)
        SELECT pc.project_id, $2, $1
        FROM project_collections pc
        JOIN learning_projects p ON p.id = pc.project_id AND p.owner_id = $3
        WHERE pc.collection_id = $1
        ON CONFLICT (project_id, content_id) DO NOTHING
        "#,
    )
    .bind(collection_id)
    .bind(content_id)
    .bind(owner_id)
    .execute(pool)
    .await?;
    Ok(())
}

async fn touch_collection(pool: &PgPool, owner_id: Uuid, collection_id: Uuid) -> AppResult<()> {
    sqlx::query(
        "UPDATE learning_collections SET updated_at = now() WHERE id = $1 AND owner_id = $2",
    )
    .bind(collection_id)
    .bind(owner_id)
    .execute(pool)
    .await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// 学习资料
// ---------------------------------------------------------------------------

pub async fn list_node_resources(
    pool: &PgPool,
    owner_id: Uuid,
    node_id: Uuid,
) -> AppResult<ResourceListData> {
    fetch_node(pool, owner_id, node_id).await?;
    let sql = format!(
        "SELECT {RESOURCE_COLUMNS} FROM collection_resources \
         WHERE node_id = $1 AND owner_id = $2 \
         ORDER BY created_at DESC, id DESC"
    );
    let rows = sqlx::query_as::<_, ResourceRow>(sqlx::AssertSqlSafe(sql))
        .bind(node_id)
        .bind(owner_id)
        .fetch_all(pool)
        .await?;
    let total = rows.len() as i64;
    let items = rows
        .into_iter()
        .map(ResourceItem::try_from)
        .collect::<AppResult<Vec<_>>>()?;
    Ok(ResourceListData { items, total })
}

pub async fn create_resource(
    pool: &PgPool,
    owner_id: Uuid,
    node_id: Uuid,
    payload: CreateResourceRequest,
) -> AppResult<ResourceItem> {
    let node = fetch_node(pool, owner_id, node_id).await?;
    let title = rules::ensure_resource_title(&payload.title)?;

    if payload.resource_type == ResourceType::File {
        return Err(AppError::Validation("文件资料请使用上传接口".to_string()));
    }

    let url = rules::normalize_resource_url(payload.url)?;
    let description = rules::normalize_description(payload.description)?;

    match payload.resource_type {
        ResourceType::Link | ResourceType::Video if url.is_none() => {
            return Err(AppError::Validation("链接资料必须提供 url".to_string()));
        }
        ResourceType::Note if description.is_none() => {
            return Err(AppError::Validation("笔记资料必须填写说明".to_string()));
        }
        _ => {}
    }

    let sql = format!(
        "INSERT INTO collection_resources \
         (collection_id, node_id, owner_id, title, resource_type, url, description) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING {RESOURCE_COLUMNS}"
    );
    let row = sqlx::query_as::<_, ResourceRow>(sqlx::AssertSqlSafe(sql))
        .bind(node.collection_id)
        .bind(node_id)
        .bind(owner_id)
        .bind(title)
        .bind(payload.resource_type.as_str())
        .bind(url)
        .bind(description)
        .fetch_one(pool)
        .await?;

    touch_collection(pool, owner_id, node.collection_id).await?;
    ResourceItem::try_from(row)
}

pub async fn upload_resource(
    pool: &PgPool,
    storage: &LocalStorage,
    owner_id: Uuid,
    input: UploadResourceInput,
) -> AppResult<ResourceItem> {
    let node = fetch_node(pool, owner_id, input.node_id).await?;
    asset_rules::validate_size(input.data.len())?;
    asset_rules::validate_mime(&input.mime_type)?;
    let file_name = asset_rules::normalize_file_name(input.file_name.as_deref())?;
    let fallback = file_name
        .clone()
        .unwrap_or_else(|| "未命名资料".to_string());
    let title = rules::ensure_resource_title(input.title.as_deref().unwrap_or(&fallback))?;

    let extension = asset_rules::extension_for_mime(&input.mime_type);
    let resource_id = Uuid::new_v4();
    let storage_key = format!(
        "knowledge/{owner_id}/{}/{resource_id}.{extension}",
        node.collection_id
    );
    let size = input.data.len() as i64;
    let stored_key = storage.put(&storage_key, input.data).await?;

    let sql = format!(
        "INSERT INTO collection_resources \
         (id, collection_id, node_id, owner_id, title, resource_type, \
          storage_key, file_name, mime_type, size_bytes) \
         VALUES ($1, $2, $3, $4, $5, 'file', $6, $7, $8, $9) \
         RETURNING {RESOURCE_COLUMNS}"
    );
    let inserted = sqlx::query_as::<_, ResourceRow>(sqlx::AssertSqlSafe(sql))
        .bind(resource_id)
        .bind(node.collection_id)
        .bind(input.node_id)
        .bind(owner_id)
        .bind(title)
        .bind(&stored_key)
        .bind(file_name)
        .bind(&input.mime_type)
        .bind(size)
        .fetch_one(pool)
        .await;

    let row = match inserted {
        Ok(row) => row,
        Err(error) => {
            if let Err(clean) = storage.delete(&stored_key).await {
                tracing::warn!(storage_key = %stored_key, error = %clean, "资料登记失败后清理对象失败");
            }
            return Err(error.into());
        }
    };

    touch_collection(pool, owner_id, node.collection_id).await?;
    ResourceItem::try_from(row)
}

pub async fn delete_resource(
    pool: &PgPool,
    storage: &LocalStorage,
    owner_id: Uuid,
    resource_id: Uuid,
) -> AppResult<()> {
    let row = sqlx::query_as::<_, (Uuid, Option<String>)>(
        "SELECT collection_id, storage_key FROM collection_resources \
         WHERE id = $1 AND owner_id = $2",
    )
    .bind(resource_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("资料不存在".to_string()))?;

    if let Some(key) = row.1.clone()
        && let Err(error) = storage.delete(&key).await
    {
        tracing::warn!(storage_key = %key, error = %error, "删除资料对象失败");
    }

    sqlx::query("DELETE FROM collection_resources WHERE id = $1 AND owner_id = $2")
        .bind(resource_id)
        .bind(owner_id)
        .execute(pool)
        .await?;
    touch_collection(pool, owner_id, row.0).await?;
    Ok(())
}

pub async fn download_resource(
    pool: &PgPool,
    storage: &LocalStorage,
    owner_id: Uuid,
    resource_id: Uuid,
) -> AppResult<(Vec<u8>, String, Option<String>)> {
    let row = sqlx::query_as::<_, (Option<String>, Option<String>, Option<String>)>(
        "SELECT storage_key, mime_type, file_name FROM collection_resources \
         WHERE id = $1 AND owner_id = $2 AND resource_type = 'file'",
    )
    .bind(resource_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("文件资料不存在".to_string()))?;

    let key = row
        .0
        .ok_or_else(|| AppError::NotFound("该资料没有可下载文件".to_string()))?;
    let mime = row
        .1
        .unwrap_or_else(|| "application/octet-stream".to_string());
    let data = storage.get(&key).await?;
    Ok((data, mime, row.2))
}

// ---------------------------------------------------------------------------
// 项目关联
// ---------------------------------------------------------------------------

pub async fn list_collection_projects(
    pool: &PgPool,
    owner_id: Uuid,
    collection_id: Uuid,
) -> AppResult<CollectionProjectListData> {
    ensure_collection_owned(pool, owner_id, collection_id).await?;
    let rows = sqlx::query_as::<_, ProjectLinkRow>(
        r#"
        SELECT pc.project_id, p.name AS project_name, pc.linked_at
        FROM project_collections pc
        JOIN learning_projects p ON p.id = pc.project_id
        WHERE pc.collection_id = $1 AND p.owner_id = $2
        ORDER BY pc.linked_at DESC, p.name ASC
        "#,
    )
    .bind(collection_id)
    .bind(owner_id)
    .fetch_all(pool)
    .await?;
    let total = rows.len() as i64;
    let items = rows.into_iter().map(ProjectLinkItem::from).collect();
    Ok(CollectionProjectListData { items, total })
}

pub async fn link_collection_project(
    pool: &PgPool,
    owner_id: Uuid,
    collection_id: Uuid,
    payload: LinkProjectRequest,
) -> AppResult<ProjectLinkItem> {
    ensure_collection_owned(pool, owner_id, collection_id).await?;
    ensure_project_owned(pool, owner_id, payload.project_id).await?;

    sqlx::query(
        r#"
        INSERT INTO project_collections (project_id, collection_id)
        VALUES ($1, $2)
        ON CONFLICT (project_id, collection_id) DO NOTHING
        "#,
    )
    .bind(payload.project_id)
    .bind(collection_id)
    .execute(pool)
    .await?;

    // 只补建项目里还没有的内容关联；已有项目设置（目标等级、状态）原样保留。
    sqlx::query(
        r#"
        INSERT INTO project_contents (project_id, content_id, source_collection_id)
        SELECT $1, n.content_id, $2
        FROM collection_nodes n
        JOIN learning_contents lc ON lc.id = n.content_id AND lc.status = 'active'
        WHERE n.collection_id = $2 AND n.owner_id = $3 AND n.content_id IS NOT NULL
        ON CONFLICT (project_id, content_id) DO NOTHING
        "#,
    )
    .bind(payload.project_id)
    .bind(collection_id)
    .bind(owner_id)
    .execute(pool)
    .await?;

    let row = sqlx::query_as::<_, ProjectLinkRow>(
        r#"
        SELECT pc.project_id, p.name AS project_name, pc.linked_at
        FROM project_collections pc
        JOIN learning_projects p ON p.id = pc.project_id
        WHERE pc.collection_id = $1 AND pc.project_id = $2
        "#,
    )
    .bind(collection_id)
    .bind(payload.project_id)
    .fetch_one(pool)
    .await?;
    Ok(ProjectLinkItem::from(row))
}

pub async fn unlink_collection_project(
    pool: &PgPool,
    owner_id: Uuid,
    collection_id: Uuid,
    project_id: Uuid,
) -> AppResult<()> {
    ensure_collection_owned(pool, owner_id, collection_id).await?;
    ensure_project_owned(pool, owner_id, project_id).await?;

    sqlx::query(
        "DELETE FROM project_contents \
         WHERE project_id = $1 AND source_collection_id = $2",
    )
    .bind(project_id)
    .bind(collection_id)
    .execute(pool)
    .await?;

    sqlx::query("DELETE FROM project_collections WHERE project_id = $1 AND collection_id = $2")
        .bind(project_id)
        .bind(collection_id)
        .execute(pool)
        .await?;
    Ok(())
}
