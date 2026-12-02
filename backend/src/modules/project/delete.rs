//! M02 项目的删除语义：草稿物理删除与 `purge` 强制删除（ADR-006）。
//!
//! 从 `service.rs` 拆出：删除路径需要「删前计数 + 依赖顺序 + 单事务」三步，
//! 与生命周期动作是两条独立的编排线；拆分后 `service.rs` 只保留 CRUD / 状态机 / 改期。

use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::audit::{self, AuditEvent};
use crate::modules::project::dto::PurgeProjectRequest;
use crate::shared::{AppError, AppResult, ProjectStatus};

/// 规划域各子对象计数（删除前统计，用于日志与影响面）
#[derive(Debug, sqlx::FromRow)]
struct PlanningCounts {
    goals: i64,
    roadmaps: i64,
    stages: i64,
    milestones: i64,
    tasks: i64,
}

async fn count_planning(
    tx: &mut Transaction<'_, Postgres>,
    project_id: Uuid,
) -> AppResult<PlanningCounts> {
    let counts = sqlx::query_as::<_, PlanningCounts>(
        r#"
        SELECT
            (SELECT COUNT(*) FROM project_goals WHERE project_id = $1) AS goals,
            (SELECT COUNT(*) FROM roadmaps WHERE project_id = $1) AS roadmaps,
            (SELECT COUNT(*) FROM stages s
                JOIN roadmaps r ON r.id = s.roadmap_id
                WHERE r.project_id = $1) AS stages,
            (SELECT COUNT(*) FROM milestones m
                JOIN stages s ON s.id = m.stage_id
                JOIN roadmaps r ON r.id = s.roadmap_id
                WHERE r.project_id = $1) AS milestones,
            (SELECT COUNT(*) FROM learning_tasks WHERE project_id = $1) AS tasks
        "#,
    )
    .bind(project_id)
    .fetch_one(&mut **tx)
    .await?;

    Ok(counts)
}

/// 按依赖顺序物理删除项目的全部规划域数据。
///
/// DB 的 `ON DELETE CASCADE` 能兜住同样的结果，但显式删除让顺序与计数可控——
/// 将来加审计快照时，需要「删之前」的数字，级联不提供。
async fn cascade_delete_planning(
    tx: &mut Transaction<'_, Postgres>,
    project_id: Uuid,
) -> AppResult<PlanningCounts> {
    let counts = count_planning(tx, project_id).await?;

    // 依赖行最先：两个外键都指向 learning_tasks
    sqlx::query(
        r#"
        DELETE FROM task_dependencies d
        USING learning_tasks t
        WHERE (d.task_id = t.id OR d.depends_on_task_id = t.id)
          AND t.project_id = $1
        "#,
    )
    .bind(project_id)
    .execute(&mut **tx)
    .await?;

    sqlx::query("DELETE FROM learning_tasks WHERE project_id = $1")
        .bind(project_id)
        .execute(&mut **tx)
        .await?;

    sqlx::query(
        r#"
        DELETE FROM goal_stages gs
        USING project_goals g
        WHERE gs.goal_id = g.id AND g.project_id = $1
        "#,
    )
    .bind(project_id)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        r#"
        DELETE FROM milestones m
        USING stages s, roadmaps r
        WHERE m.stage_id = s.id AND s.roadmap_id = r.id AND r.project_id = $1
        "#,
    )
    .bind(project_id)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        r#"
        DELETE FROM stages s
        USING roadmaps r
        WHERE s.roadmap_id = r.id AND r.project_id = $1
        "#,
    )
    .bind(project_id)
    .execute(&mut **tx)
    .await?;

    sqlx::query("DELETE FROM roadmaps WHERE project_id = $1")
        .bind(project_id)
        .execute(&mut **tx)
        .await?;

    sqlx::query("DELETE FROM project_goals WHERE project_id = $1")
        .bind(project_id)
        .execute(&mut **tx)
        .await?;

    Ok(counts)
}

/// 删除草稿项目（D-02a）。仅 `status=draft`，级联物理删除，单事务。
///
/// 草稿不因存在子数据而拒绝（D-03）：草稿内子数据均为编辑中空壳，故无 `cascade` 参数。
pub async fn delete_draft(pool: &PgPool, owner_id: Uuid, project_id: Uuid) -> AppResult<()> {
    let mut tx = pool.begin().await?;

    let status = sqlx::query_scalar::<_, String>(
        "SELECT status FROM learning_projects WHERE id = $1 AND owner_id = $2 FOR UPDATE",
    )
    .bind(project_id)
    .bind(owner_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("项目不存在".to_string()))?;

    if ProjectStatus::parse(&status)? != ProjectStatus::Draft {
        return Err(AppError::Conflict(
            "仅草稿项目可直接删除；已实施项目请归档，或调用 purge 强制删除".to_string(),
        ));
    }

    let counts = cascade_delete_planning(&mut tx, project_id).await?;

    sqlx::query("DELETE FROM learning_projects WHERE id = $1 AND owner_id = $2")
        .bind(project_id)
        .bind(owner_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    tracing::info!(
        project_id = %project_id,
        goals = counts.goals,
        roadmaps = counts.roadmaps,
        stages = counts.stages,
        milestones = counts.milestones,
        tasks = counts.tasks,
        "删除草稿项目"
    );

    Ok(())
}

/// 强制删除项目（D-02b）。任意状态，须重输项目名，单事务。
pub async fn purge(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    payload: PurgeProjectRequest,
    request_id: &str,
) -> AppResult<()> {
    let mut tx = pool.begin().await?;

    let row = sqlx::query_as::<_, (String, String)>(
        "SELECT name, status FROM learning_projects WHERE id = $1 AND owner_id = $2 FOR UPDATE",
    )
    .bind(project_id)
    .bind(owner_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("项目不存在".to_string()))?;

    let (name, _status) = row;

    if payload.confirm_name != name {
        return Err(AppError::Validation(
            "confirm_name 与项目名称不一致".to_string(),
        ));
    }

    // deleting 只作行锁标记，随事务结束消失；常规写入一律拒绝该值（ADR-006 §2）
    sqlx::query("UPDATE learning_projects SET status = 'deleting' WHERE id = $1")
        .bind(project_id)
        .execute(&mut *tx)
        .await?;

    let counts = cascade_delete_planning(&mut tx, project_id).await?;

    audit::record(
        &mut tx,
        AuditEvent {
            actor_id: owner_id,
            action: audit::ACTION_PROJECT_PURGE,
            target_type: "project",
            target_id: Some(project_id),
            metadata: serde_json::json!({
                "name": name,
                "goals": counts.goals,
                "roadmaps": counts.roadmaps,
                "stages": counts.stages,
                "milestones": counts.milestones,
                "tasks": counts.tasks,
            }),
            request_id,
        },
    )
    .await?;

    sqlx::query("DELETE FROM learning_projects WHERE id = $1 AND owner_id = $2")
        .bind(project_id)
        .bind(owner_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    // 审计行与业务删除同事务；结构化日志继续保留，便于本地排查
    tracing::warn!(
        project_id = %project_id,
        name = name.as_str(),
        goals = counts.goals,
        roadmaps = counts.roadmaps,
        stages = counts.stages,
        milestones = counts.milestones,
        tasks = counts.tasks,
        "purge 项目（含规划域全部数据）"
    );

    Ok(())
}
