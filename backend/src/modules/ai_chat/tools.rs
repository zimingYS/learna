//! M12-C AI 只读工具注册表与执行器。
//!
//! 安全边界：
//! 1. 工具层只做 SELECT，不写任何表；写操作必须走 M12-D 提案；
//! 2. 所有查询强制 `owner_id` 过滤，禁止跨用户读取；
//! 3. 参数只接受 JSON Schema 声明的字段，未知工具直接拒绝。
//!
//! 说明：当前直接使用只读 SQL 作为「AI 数据投影层」，因为各模块 Service 的查询
//! DTO 面向页面而非工具；后续若抽出公共只读查询接口，可平滑替换而不改工具契约。

use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::shared::{AppError, AppResult};

#[derive(Debug, Clone, Serialize)]
pub struct ToolDefinition {
    pub r#type: &'static str,
    pub function: ToolFunction,
}

#[derive(Debug, Clone, Serialize)]
pub struct ToolFunction {
    pub name: &'static str,
    pub description: &'static str,
    pub parameters: Value,
}

fn tool(name: &'static str, description: &'static str, parameters: Value) -> ToolDefinition {
    ToolDefinition {
        r#type: "function",
        function: ToolFunction {
            name,
            description,
            parameters,
        },
    }
}

/// 当前全部只读工具。新增工具必须同步补权限级别（当前仅 read_only）。
pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        tool(
            "list_projects",
            "列出当前用户的学习项目（名称、类型、状态、截止日期）",
            json!({"type": "object", "properties": {}, "additionalProperties": false}),
        ),
        tool(
            "get_today_plan",
            "查看某一天（默认今天）的学习计划活动：活动类型、计划时长、状态",
            json!({
                "type": "object",
                "properties": {
                    "date": {"type": ["string", "null"], "description": "YYYY-MM-DD，缺省为今天"}
                },
                "additionalProperties": false
            }),
        ),
        tool(
            "list_tasks",
            "列出项目任务，可按项目与状态过滤",
            json!({
                "type": "object",
                "properties": {
                    "project_id": {"type": ["string", "null"], "description": "项目 UUID"},
                    "status": {"type": ["string", "null"], "description": "任务状态，如 todo / in_progress / done"}
                },
                "additionalProperties": false
            }),
        ),
        tool(
            "list_reviews",
            "查看复习项：内容标题、复习类型、状态、下次复习时间",
            json!({
                "type": "object",
                "properties": {
                    "status": {"type": ["string", "null"], "description": "active / paused / archived 等"},
                    "limit": {"type": ["integer", "null"], "minimum": 1, "maximum": 50}
                },
                "additionalProperties": false
            }),
        ),
        tool(
            "get_mastery_overview",
            "查看掌握度评价记录：内容标题、自评/系统/认定等级、确认时间",
            json!({"type": "object", "properties": {}, "additionalProperties": false}),
        ),
        tool(
            "list_todos",
            "查看轻量待办清单（未完成优先）",
            json!({
                "type": "object",
                "properties": {
                    "status": {"type": ["string", "null"], "description": "open / done"}
                },
                "additionalProperties": false
            }),
        ),
        tool(
            "propose_create_task",
            "当用户明确要求创建学习任务时，生成一条待用户确认的任务创建提案；本工具不会直接创建任务",
            json!({
                "type": "object",
                "properties": {
                    "project_id": {"type": "string", "description": "目标项目 UUID"},
                    "title": {"type": "string", "description": "任务标题"},
                    "description": {"type": ["string", "null"], "description": "任务描述"},
                    "stage_id": {"type": ["string", "null"], "description": "所属阶段 UUID"},
                    "priority": {"type": ["integer", "null"], "minimum": 1, "maximum": 5},
                    "estimated_minutes": {"type": ["integer", "null"], "minimum": 1}
                },
                "required": ["project_id", "title"],
                "additionalProperties": false
            }),
        ),
        tool(
            "list_contents",
            "列出知识库中的学习内容（标题、类型、状态）",
            json!({"type": "object", "properties": {}, "additionalProperties": false}),
        ),
        tool(
            "list_recent_sessions",
            "查看最近学习记录（时间、时长、关联项目）",
            json!({"type": "object", "properties": {}, "additionalProperties": false}),
        ),
        tool(
            "list_artifacts",
            "查看项目成果档案（标题、类型、所属项目）",
            json!({"type": "object", "properties": {}, "additionalProperties": false}),
        ),
    ]
}

pub async fn execute(
    pool: &PgPool,
    owner_id: Uuid,
    name: &str,
    arguments: &Value,
) -> AppResult<Value> {
    match name {
        "list_projects" => list_projects(pool, owner_id).await,
        "get_today_plan" => {
            let date = arguments
                .get("date")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(|value| {
                    NaiveDate::parse_from_str(value, "%Y-%m-%d")
                        .map_err(|_| AppError::Validation("date 必须是 YYYY-MM-DD".to_string()))
                })
                .transpose()?;
            get_today_plan(pool, owner_id, date).await
        }
        "list_tasks" => {
            let project_id = optional_uuid(arguments, "project_id")?;
            let status = optional_str(arguments, "status");
            list_tasks(pool, owner_id, project_id, status).await
        }
        "list_reviews" => {
            let status = optional_str(arguments, "status");
            let limit = arguments
                .get("limit")
                .and_then(Value::as_i64)
                .unwrap_or(30)
                .clamp(1, 50);
            list_reviews(pool, owner_id, status, limit).await
        }
        "get_mastery_overview" => get_mastery_overview(pool, owner_id).await,
        "list_todos" => {
            let status = optional_str(arguments, "status");
            list_todos(pool, owner_id, status).await
        }
        "list_contents" => list_contents(pool, owner_id).await,
        "list_recent_sessions" => list_recent_sessions(pool, owner_id).await,
        "list_artifacts" => list_artifacts(pool, owner_id).await,
        "propose_create_task" => propose_create_task(pool, owner_id, arguments).await,
        other => Err(AppError::Validation(format!("未知工具: {other}"))),
    }
}

fn optional_str<'a>(arguments: &'a Value, key: &str) -> Option<&'a str> {
    arguments
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn optional_uuid(arguments: &Value, key: &str) -> AppResult<Option<Uuid>> {
    optional_str(arguments, key)
        .map(|value| {
            Uuid::parse_str(value).map_err(|_| AppError::Validation(format!("{key} 必须是 UUID")))
        })
        .transpose()
}

async fn list_projects(pool: &PgPool, owner_id: Uuid) -> AppResult<Value> {
    let rows = sqlx::query_as::<_, (Uuid, String, String, String, Option<DateTime<Utc>>)>(
        "SELECT id, name, project_type, status, deadline_at \
         FROM learning_projects \
         WHERE owner_id = $1 AND status <> 'deleting' \
         ORDER BY updated_at DESC LIMIT 20",
    )
    .bind(owner_id)
    .fetch_all(pool)
    .await?;

    Ok(json!(
        rows.into_iter()
            .map(|(id, name, project_type, status, deadline_at)| json!({
                "id": id,
                "name": name,
                "project_type": project_type,
                "status": status,
                "deadline_at": deadline_at,
            }))
            .collect::<Vec<_>>()
    ))
}

async fn get_today_plan(
    pool: &PgPool,
    owner_id: Uuid,
    date: Option<NaiveDate>,
) -> AppResult<Value> {
    let rows = sqlx::query_as::<_, (Uuid, NaiveDate, Option<DateTime<Utc>>, i32, String, String)>(
        "SELECT id, scheduled_date, starts_at, planned_minutes, activity_type, status \
         FROM scheduled_activities \
         WHERE owner_id = $1 \
           AND scheduled_date = COALESCE($2::date, CURRENT_DATE) \
           AND status <> 'cancelled' \
         ORDER BY starts_at ASC NULLS LAST, id ASC",
    )
    .bind(owner_id)
    .bind(date)
    .fetch_all(pool)
    .await?;

    Ok(json!(
        rows.into_iter()
            .map(
                |(id, scheduled_date, starts_at, planned_minutes, activity_type, status)| json!({
                    "id": id,
                    "scheduled_date": scheduled_date,
                    "starts_at": starts_at,
                    "planned_minutes": planned_minutes,
                    "activity_type": activity_type,
                    "status": status,
                })
            )
            .collect::<Vec<_>>()
    ))
}

async fn list_tasks(
    pool: &PgPool,
    owner_id: Uuid,
    project_id: Option<Uuid>,
    status: Option<&str>,
) -> AppResult<Value> {
    let rows = sqlx::query_as::<_, (Uuid, Uuid, String, String, i16, Option<DateTime<Utc>>)>(
        "SELECT t.id, t.project_id, t.title, t.status, t.priority, t.due_at \
         FROM learning_tasks t \
         JOIN learning_projects p ON p.id = t.project_id \
         WHERE p.owner_id = $1 \
           AND t.deleted_at IS NULL \
           AND ($2::uuid IS NULL OR t.project_id = $2) \
           AND ($3::text IS NULL OR t.status = $3) \
         ORDER BY t.created_at DESC LIMIT 50",
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(status)
    .fetch_all(pool)
    .await?;

    Ok(json!(
        rows.into_iter()
            .map(|(id, project_id, title, status, priority, due_at)| json!({
                "id": id,
                "project_id": project_id,
                "title": title,
                "status": status,
                "priority": priority,
                "due_at": due_at,
            }))
            .collect::<Vec<_>>()
    ))
}

async fn list_reviews(
    pool: &PgPool,
    owner_id: Uuid,
    status: Option<&str>,
    limit: i64,
) -> AppResult<Value> {
    let rows = sqlx::query_as::<
        _,
        (
            Uuid,
            Option<Uuid>,
            String,
            String,
            String,
            Option<DateTime<Utc>>,
        ),
    >(
        "SELECT r.id, r.project_content_id, COALESCE(c.title, '') AS content_title, \
                r.review_type, r.status, r.next_review_at \
         FROM review_items r \
         LEFT JOIN learning_contents c ON c.id = r.content_id \
         WHERE r.owner_id = $1 AND ($2::text IS NULL OR r.status = $2) \
         ORDER BY r.next_review_at ASC NULLS LAST LIMIT $3",
    )
    .bind(owner_id)
    .bind(status)
    .bind(limit)
    .fetch_all(pool)
    .await?;

    Ok(json!(rows
        .into_iter()
        .map(|(id, project_content_id, content_title, review_type, status, next_review_at)| json!({
            "id": id,
            "project_content_id": project_content_id,
            "content_title": content_title,
            "review_type": review_type,
            "status": status,
            "next_review_at": next_review_at,
        }))
        .collect::<Vec<_>>()))
}

async fn get_mastery_overview(pool: &PgPool, owner_id: Uuid) -> AppResult<Value> {
    let rows = sqlx::query_as::<
        _,
        (
            String,
            Option<i16>,
            Option<i16>,
            Option<i16>,
            Option<DateTime<Utc>>,
        ),
    >(
        "SELECT c.title, ma.recognized_level, ma.self_level, ma.system_level, ma.confirmed_at \
         FROM mastery_assessments ma \
         JOIN project_contents pc ON pc.id = ma.project_content_id \
         JOIN learning_contents c ON c.id = pc.content_id \
         WHERE ma.owner_id = $1 \
         ORDER BY ma.created_at DESC LIMIT 50",
    )
    .bind(owner_id)
    .fetch_all(pool)
    .await?;

    Ok(json!(
        rows.into_iter()
            .map(
                |(content_title, recognized_level, self_level, system_level, confirmed_at)| json!({
                    "content_title": content_title,
                    "recognized_level": recognized_level,
                    "self_level": self_level,
                    "system_level": system_level,
                    "confirmed_at": confirmed_at,
                })
            )
            .collect::<Vec<_>>()
    ))
}

async fn list_todos(pool: &PgPool, owner_id: Uuid, status: Option<&str>) -> AppResult<Value> {
    let rows = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            String,
            Option<NaiveDate>,
            Option<DateTime<Utc>>,
        ),
    >(
        "SELECT id, title, status, due_date, completed_at \
         FROM todos \
         WHERE owner_id = $1 AND ($2::text IS NULL OR status = $2) \
         ORDER BY CASE WHEN status = 'open' THEN 0 ELSE 1 END, \
                  due_date ASC NULLS LAST, created_at DESC LIMIT 50",
    )
    .bind(owner_id)
    .bind(status)
    .fetch_all(pool)
    .await?;

    Ok(json!(
        rows.into_iter()
            .map(|(id, title, status, due_date, completed_at)| json!({
                "id": id,
                "title": title,
                "status": status,
                "due_date": due_date,
                "completed_at": completed_at,
            }))
            .collect::<Vec<_>>()
    ))
}

async fn propose_create_task(pool: &PgPool, owner_id: Uuid, arguments: &Value) -> AppResult<Value> {
    let project_id = optional_uuid(arguments, "project_id")?
        .ok_or_else(|| AppError::Validation("project_id 不能为空".to_string()))?;
    let title = optional_str(arguments, "title")
        .ok_or_else(|| AppError::Validation("title 不能为空".to_string()))?;
    let draft = crate::modules::plan_change::dto::PythonProposalDraft {
        proposal_type: "roadmap_change".to_string(),
        target_type: "learning_task".to_string(),
        target_id: None,
        reason: "由 AI 助手对话生成，等待用户确认后创建任务".to_string(),
        payload: json!({
            "action": "create_task",
            "project_id": project_id,
            "title": title,
            "description": optional_str(arguments, "description"),
            "stage_id": optional_uuid(arguments, "stage_id")?,
            "priority": arguments.get("priority").and_then(Value::as_i64),
            "estimated_minutes": arguments.get("estimated_minutes").and_then(Value::as_i64),
        }),
    };
    let proposal =
        crate::modules::plan_change::service::create_single(pool, owner_id, &draft).await?;
    Ok(json!({
        "proposal_id": proposal.id,
        "status": "pending",
        "message": "已生成任务创建提案，等待用户在 AI 建议收件箱确认"
    }))
}

async fn list_contents(pool: &PgPool, owner_id: Uuid) -> AppResult<Value> {
    let rows = sqlx::query_as::<_, (Uuid, String, String, String, DateTime<Utc>)>(
        "SELECT id, title, content_type, status, updated_at FROM learning_contents          WHERE owner_id = $1 AND status = 'active'          ORDER BY updated_at DESC LIMIT 50",
    )
    .bind(owner_id)
    .fetch_all(pool)
    .await?;
    Ok(json!(
        rows.into_iter()
            .map(|(id, title, content_type, status, updated_at)| json!({
                "id": id,
                "title": title,
                "content_type": content_type,
                "status": status,
                "updated_at": updated_at,
            }))
            .collect::<Vec<_>>()
    ))
}

async fn list_recent_sessions(pool: &PgPool, owner_id: Uuid) -> AppResult<Value> {
    let rows = sqlx::query_as::<
        _,
        (Uuid, Option<String>, String, DateTime<Utc>, i32, Option<String>),
    >(
        "SELECT s.id, s.title, s.activity_type, s.started_at, s.duration_minutes, p.name          FROM learning_sessions s          LEFT JOIN learning_projects p ON p.id = s.primary_project_id          WHERE s.owner_id = $1          ORDER BY s.started_at DESC LIMIT 20",
    )
    .bind(owner_id)
    .fetch_all(pool)
    .await?;
    Ok(json!(
        rows.into_iter()
            .map(
                |(id, title, activity_type, started_at, duration_minutes, project_name)| json!({
                    "id": id,
                    "title": title,
                    "activity_type": activity_type,
                    "started_at": started_at,
                    "duration_minutes": duration_minutes,
                    "project_name": project_name,
                })
            )
            .collect::<Vec<_>>()
    ))
}

async fn list_artifacts(pool: &PgPool, owner_id: Uuid) -> AppResult<Value> {
    let rows = sqlx::query_as::<_, (Uuid, String, String, String, DateTime<Utc>)>(
        "SELECT a.id, a.title, a.artifact_type, p.name, a.created_at          FROM artifacts a JOIN learning_projects p ON p.id = a.project_id          WHERE a.owner_id = $1          ORDER BY a.created_at DESC LIMIT 30",
    )
    .bind(owner_id)
    .fetch_all(pool)
    .await?;
    Ok(json!(
        rows.into_iter()
            .map(
                |(id, title, artifact_type, project_name, created_at)| json!({
                    "id": id,
                    "title": title,
                    "artifact_type": artifact_type,
                    "project_name": project_name,
                    "created_at": created_at,
                })
            )
            .collect::<Vec<_>>()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definitions_cover_core_modules() {
        let names: Vec<&str> = definitions()
            .iter()
            .map(|tool| tool.function.name)
            .collect();
        for expected in [
            "list_projects",
            "get_today_plan",
            "list_tasks",
            "list_reviews",
            "get_mastery_overview",
            "list_todos",
            "list_contents",
            "list_recent_sessions",
            "list_artifacts",
            "propose_create_task",
        ] {
            assert!(names.contains(&expected), "缺少工具 {expected}");
        }
    }

    #[test]
    fn all_tools_are_openai_functions() {
        assert!(definitions().iter().all(|tool| tool.r#type == "function"));
    }
}
