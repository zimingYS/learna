//! 任务与项目内容关联（TaskContent）：列表、关联、解除。
//!
//! 归属不落 `owner_id`，全部通过 task / project_content 所属项目推导（ADR-033 D-181）；
//! 写入前必须校验两者属于同一项目，跨项目关联一律 422。

use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::task::dto::{
    CreateTaskContentRequest, TaskContentItem, TaskContentListData, TaskContentRow,
};
use crate::modules::task::service::{ensure_project, fetch_row};
use crate::shared::{AppError, AppResult, TaskContentRelationType};

const SUMMARY_COLUMNS: &str = r#"
    tc.project_content_id, pc.content_id, c.title, pc.target_mastery_level,
    pc.current_status, tc.relation_type, tc.sequence_no, tc.created_at
"#;

const FROM_CLAUSE: &str = r#"
    FROM task_contents tc
    JOIN learning_tasks t ON t.id = tc.task_id
    JOIN learning_projects p ON p.id = t.project_id
    JOIN project_contents pc ON pc.id = tc.project_content_id
    JOIN learning_contents c ON c.id = pc.content_id
"#;

/// 任务关联的项目内容列表。按 `sequence_no` 升序展示，不承担依赖语义。
pub async fn list(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    task_id: Uuid,
) -> AppResult<TaskContentListData> {
    ensure_project(pool, owner_id, project_id).await?;
    fetch_row(pool, owner_id, project_id, task_id).await?;

    let sql = format!(
        r#"
        SELECT {SUMMARY_COLUMNS}
        {FROM_CLAUSE}
        WHERE tc.task_id = $1
          AND t.project_id = $2
          AND t.deleted_at IS NULL
          AND p.owner_id = $3
        ORDER BY tc.sequence_no ASC, tc.created_at ASC, tc.project_content_id ASC
        "#
    );

    let rows = sqlx::query_as::<_, TaskContentRow>(sqlx::AssertSqlSafe(sql))
        .bind(task_id)
        .bind(project_id)
        .bind(owner_id)
        .fetch_all(pool)
        .await?;

    let count_sql = format!(
        r#"
        SELECT COUNT(*)
        {FROM_CLAUSE}
        WHERE tc.task_id = $1
          AND t.project_id = $2
          AND t.deleted_at IS NULL
          AND p.owner_id = $3
        "#
    );

    let total = sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(count_sql))
        .bind(task_id)
        .bind(project_id)
        .bind(owner_id)
        .fetch_one(pool)
        .await?;

    let items = rows
        .into_iter()
        .map(TaskContentItem::try_from)
        .collect::<AppResult<Vec<_>>>()?;

    Ok(TaskContentListData { items, total })
}

/// 关联一条项目内容。重复关联按冲突处理（409），不做幂等覆盖。
pub async fn create(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    task_id: Uuid,
    payload: CreateTaskContentRequest,
) -> AppResult<TaskContentItem> {
    ensure_project(pool, owner_id, project_id).await?;
    let task = fetch_row(pool, owner_id, project_id, task_id).await?;

    let content_project_id =
        fetch_project_content_project(pool, owner_id, payload.project_content_id).await?;

    // 归属一致性的核心规则：任务与项目内容必须属于同一项目（D-181）
    if content_project_id != task.project_id {
        return Err(AppError::Validation(
            "project_content_id 不属于该任务所在项目".to_string(),
        ));
    }

    let relation_type = payload
        .relation_type
        .unwrap_or(TaskContentRelationType::Required);
    let sequence_no = payload.sequence_no.unwrap_or(1);
    ensure_sequence_no(sequence_no)?;

    let affected = sqlx::query(
        r#"
        INSERT INTO task_contents (task_id, project_content_id, relation_type, sequence_no)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (task_id, project_content_id) DO NOTHING
        "#,
    )
    .bind(task_id)
    .bind(payload.project_content_id)
    .bind(relation_type.as_str())
    .bind(sequence_no)
    .execute(pool)
    .await?
    .rows_affected();

    if affected == 0 {
        return Err(AppError::Conflict("任务已关联该项目内容".to_string()));
    }

    fetch_item(
        pool,
        owner_id,
        project_id,
        task_id,
        payload.project_content_id,
    )
    .await?
    .ok_or_else(|| AppError::NotFound("任务内容关联不存在".to_string()))
}

/// 解除关联：物理删关联行，不删任务或项目内容本身。
pub async fn delete(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    task_id: Uuid,
    project_content_id: Uuid,
) -> AppResult<()> {
    ensure_project(pool, owner_id, project_id).await?;
    fetch_row(pool, owner_id, project_id, task_id).await?;

    let affected = sqlx::query(
        r#"
        DELETE FROM task_contents tc
        USING learning_tasks t, learning_projects p
        WHERE tc.task_id = $1
          AND tc.project_content_id = $2
          AND t.id = tc.task_id
          AND t.project_id = $3
          AND t.deleted_at IS NULL
          AND p.id = t.project_id
          AND p.owner_id = $4
        "#,
    )
    .bind(task_id)
    .bind(project_content_id)
    .bind(project_id)
    .bind(owner_id)
    .execute(pool)
    .await?
    .rows_affected();

    if affected == 0 {
        return Err(AppError::NotFound("任务内容关联不存在".to_string()));
    }

    Ok(())
}

/// 读取项目内容所属项目；项目内容或项目不属于当前用户时统一 404。
async fn fetch_project_content_project(
    pool: &PgPool,
    owner_id: Uuid,
    project_content_id: Uuid,
) -> AppResult<Uuid> {
    sqlx::query_scalar::<_, Uuid>(
        r#"
        SELECT pc.project_id
        FROM project_contents pc
        JOIN learning_projects p ON p.id = pc.project_id
        WHERE pc.id = $1 AND p.owner_id = $2
        "#,
    )
    .bind(project_content_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("项目内容关联不存在".to_string()))
}

/// 取单条关联并带 ProjectContent 摘要；查询同样包含 owner 与项目条件。
async fn fetch_item(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    task_id: Uuid,
    project_content_id: Uuid,
) -> AppResult<Option<TaskContentItem>> {
    let sql = format!(
        r#"
        SELECT {SUMMARY_COLUMNS}
        {FROM_CLAUSE}
        WHERE tc.task_id = $1
          AND tc.project_content_id = $2
          AND t.project_id = $3
          AND t.deleted_at IS NULL
          AND p.owner_id = $4
        "#
    );

    let row = sqlx::query_as::<_, TaskContentRow>(sqlx::AssertSqlSafe(sql))
        .bind(task_id)
        .bind(project_content_id)
        .bind(project_id)
        .bind(owner_id)
        .fetch_optional(pool)
        .await?;

    row.map(TaskContentItem::try_from).transpose()
}

/// 任务内显示顺序 1–100（D-181）
fn ensure_sequence_no(value: i16) -> AppResult<()> {
    if !(1..=100).contains(&value) {
        return Err(AppError::Validation(
            "sequence_no 必须在 1–100 之间".to_string(),
        ));
    }
    Ok(())
}
