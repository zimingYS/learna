//! 阶段目标与全局学习内容的关联。
//!
//! 关联只引用 `learning_contents`，不复制内容本体；解除关联不删除内容。
//! 目标归属通过项目 owner 校验，越权与不存在统一 404。

use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::roadmap::dto::{AddGoalContentRequest, GoalContentItem, GoalContentListData};
use crate::shared::{AppError, AppResult};

const GOAL_CONTENT_COLUMNS: &str = r#"
    c.id AS content_id, c.title, c.content_type, gc.created_at
"#;

async fn ensure_goal(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    goal_id: Uuid,
) -> AppResult<()> {
    let exists = sqlx::query_scalar::<_, i32>(
        r#"
        SELECT 1
        FROM project_goals g
        JOIN learning_projects p ON p.id = g.project_id
        WHERE g.id = $1 AND g.project_id = $2 AND p.owner_id = $3
        "#,
    )
    .bind(goal_id)
    .bind(project_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .is_some();

    if !exists {
        return Err(AppError::NotFound("目标不存在".to_string()));
    }
    Ok(())
}

/// 列出目标关联的学习内容
pub async fn list(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    goal_id: Uuid,
) -> AppResult<GoalContentListData> {
    ensure_goal(pool, owner_id, project_id, goal_id).await?;

    let sql = format!(
        r#"
        SELECT {GOAL_CONTENT_COLUMNS}
        FROM goal_contents gc
        JOIN learning_contents c ON c.id = gc.content_id
        WHERE gc.goal_id = $1
        ORDER BY gc.created_at ASC, c.id ASC
        "#
    );

    let items = sqlx::query_as::<_, GoalContentItem>(sqlx::AssertSqlSafe(sql))
        .bind(goal_id)
        .fetch_all(pool)
        .await?;

    Ok(GoalContentListData { items })
}

/// 添加目标内容关联；重复添加幂等返回现有记录。
pub async fn add(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    goal_id: Uuid,
    payload: AddGoalContentRequest,
) -> AppResult<GoalContentItem> {
    ensure_goal(pool, owner_id, project_id, goal_id).await?;

    let content_exists =
        sqlx::query_scalar::<_, i32>("SELECT 1 FROM learning_contents WHERE id = $1")
            .bind(payload.content_id)
            .fetch_optional(pool)
            .await?
            .is_some();

    if !content_exists {
        return Err(AppError::NotFound("学习内容不存在".to_string()));
    }

    sqlx::query(
        r#"
        INSERT INTO goal_contents (goal_id, content_id)
        VALUES ($1, $2)
        ON CONFLICT (goal_id, content_id) DO NOTHING
        "#,
    )
    .bind(goal_id)
    .bind(payload.content_id)
    .execute(pool)
    .await?;

    let sql = format!(
        r#"
        SELECT {GOAL_CONTENT_COLUMNS}
        FROM goal_contents gc
        JOIN learning_contents c ON c.id = gc.content_id
        WHERE gc.goal_id = $1 AND gc.content_id = $2
        "#
    );

    let item = sqlx::query_as::<_, GoalContentItem>(sqlx::AssertSqlSafe(sql))
        .bind(goal_id)
        .bind(payload.content_id)
        .fetch_one(pool)
        .await?;
    Ok(item)
}

/// 解除目标内容关联
pub async fn remove(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    goal_id: Uuid,
    content_id: Uuid,
) -> AppResult<()> {
    ensure_goal(pool, owner_id, project_id, goal_id).await?;

    sqlx::query("DELETE FROM goal_contents WHERE goal_id = $1 AND content_id = $2")
        .bind(goal_id)
        .bind(content_id)
        .execute(pool)
        .await?;

    Ok(())
}
