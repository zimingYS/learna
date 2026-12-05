//! AI 批量拆解阶段目标为任务草案。
//!
//! 只做项目/目标归属校验、上下文组装与输出校验；不写任何业务表。
//! 用户确认后才由任务业务接口创建正式任务。

use std::collections::HashSet;

use sqlx::PgPool;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::ai_task::context;
use crate::modules::ai_task::dto::PythonEnvelope;
use crate::modules::ai_task::task_breakdown_dto::{
    PythonTaskBreakdownRequest, PythonTaskBreakdownResponse, TaskBreakdownData, TaskDraftItem,
};
use crate::shared::{AppError, AppResult};

pub const MAX_TASKS: usize = 12;
pub const MAX_TITLE_CHARS: usize = 160;
pub const MAX_DESCRIPTION_CHARS: usize = 1000;
pub const MAX_RATIONALE_CHARS: usize = 500;

pub async fn generate(
    state: &AppState,
    owner_id: Uuid,
    payload: crate::modules::ai_task::task_breakdown_dto::TaskBreakdownRequest,
) -> AppResult<TaskBreakdownData> {
    let goal = fetch_goal(&state.db, owner_id, payload.project_id, payload.goal_id).await?;
    let existing_titles =
        fetch_existing_task_titles(&state.db, payload.project_id, payload.goal_id).await?;
    let project_context =
        context::collect_project(&state.db, owner_id, Some(payload.project_id)).await?;

    let completion_criteria = goal
        .target_definition
        .as_ref()
        .and_then(|value| value.get("completion_criteria"))
        .and_then(|value| value.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let body = PythonTaskBreakdownRequest {
        project_name: project_context
            .as_ref()
            .map(|item| item.name.clone())
            .unwrap_or_default(),
        goal_title: goal.title.trim().to_string(),
        goal_description: goal.description.clone(),
        completion_criteria,
        existing_task_titles: existing_titles,
        project_context,
    };

    let llm = crate::modules::ai_config::service::load_override(state, owner_id).await?;
    let envelope: PythonEnvelope<PythonTaskBreakdownResponse> = state
        .ai_client
        .post_internal_with_llm("/internal/tasks/breakdown", &body, llm.as_ref())
        .await?;
    let data = envelope
        .data
        .ok_or_else(|| AppError::Upstream("ai-service 未返回任务拆解草案".to_string()))?;

    validate_tasks(&data.tasks, &body.existing_task_titles)?;

    Ok(TaskBreakdownData {
        tasks: data
            .tasks
            .into_iter()
            .map(|task| TaskDraftItem {
                title: task.title.trim().to_string(),
                description: task
                    .description
                    .map(|text| text.trim().to_string())
                    .filter(|text| !text.is_empty()),
                estimated_minutes: task.estimated_minutes,
                priority: task.priority.unwrap_or(3),
                rationale: task
                    .rationale
                    .map(|text| text.trim().to_string())
                    .filter(|text| !text.is_empty()),
            })
            .collect(),
        model: data.model,
        generated_at: chrono::Utc::now(),
    })
}

async fn fetch_goal(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
    goal_id: Uuid,
) -> AppResult<crate::modules::ai_task::task_breakdown_dto::GoalContextRow> {
    let row = sqlx::query_as::<_, (String, Option<String>, Option<serde_json::Value>)>(
        r#"
        SELECT g.title, g.description, g.target_definition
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
    .ok_or_else(|| AppError::NotFound("目标不存在".to_string()))?;

    Ok(
        crate::modules::ai_task::task_breakdown_dto::GoalContextRow {
            title: row.0,
            description: row.1,
            target_definition: row.2,
        },
    )
}

async fn fetch_existing_task_titles(
    pool: &PgPool,
    project_id: Uuid,
    goal_id: Uuid,
) -> AppResult<Vec<String>> {
    let rows = sqlx::query_as::<_, (String,)>(
        "SELECT title FROM learning_tasks WHERE project_id = $1 AND goal_id = $2 AND deleted_at IS NULL",
    )
    .bind(project_id)
    .bind(goal_id)
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(|row| row.0).collect())
}

fn validate_tasks(
    tasks: &[crate::modules::ai_task::task_breakdown_dto::PythonTaskDraft],
    existing_titles: &[String],
) -> AppResult<()> {
    if tasks.is_empty() || tasks.len() > MAX_TASKS {
        return Err(AppError::Upstream(format!(
            "ai-service 返回的任务数量必须在 1–{MAX_TASKS} 之间"
        )));
    }
    let mut seen = HashSet::with_capacity(tasks.len());
    for task in tasks {
        let title = task.title.trim();
        if title.is_empty() || title.chars().count() > MAX_TITLE_CHARS {
            return Err(AppError::Upstream("任务名称长度不合法".to_string()));
        }
        if !seen.insert(title.to_string()) {
            return Err(AppError::Upstream(
                "ai-service 返回了重复的任务名称".to_string(),
            ));
        }
        if existing_titles.iter().any(|item| item == title) {
            return Err(AppError::Upstream("任务名称与已有任务重复".to_string()));
        }
        if let Some(description) = &task.description
            && description.chars().count() > MAX_DESCRIPTION_CHARS
        {
            return Err(AppError::Upstream("任务描述长度不合法".to_string()));
        }
        if let Some(minutes) = task.estimated_minutes
            && !(1..=1440).contains(&minutes)
        {
            return Err(AppError::Upstream("任务预计时长不合法".to_string()));
        }
        if let Some(priority) = task.priority
            && !(1..=5).contains(&priority)
        {
            return Err(AppError::Upstream("任务优先级不合法".to_string()));
        }
        if let Some(rationale) = &task.rationale
            && rationale.chars().count() > MAX_RATIONALE_CHARS
        {
            return Err(AppError::Upstream("任务理由长度不合法".to_string()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::ai_task::task_breakdown_dto::PythonTaskDraft;

    fn task(title: &str) -> PythonTaskDraft {
        PythonTaskDraft {
            title: title.to_string(),
            description: None,
            estimated_minutes: Some(60),
            priority: Some(3),
            rationale: None,
        }
    }

    #[test]
    fn validates_task_count_and_title() {
        assert!(validate_tasks(&[], &[]).is_err());
        assert!(validate_tasks(&[task("学习极限")], &[]).is_ok());
        assert!(validate_tasks(&[task("")], &[]).is_err());
    }

    #[test]
    fn rejects_duplicate_and_existing() {
        assert!(validate_tasks(&[task("学习极限"), task("学习极限")], &[]).is_err());
        assert!(validate_tasks(&[task("学习极限")], &["学习极限".to_string()]).is_err());
    }
}
