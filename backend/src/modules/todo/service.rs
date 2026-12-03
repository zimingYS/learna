//! M13 待办持久化。
//!
//! 三条边界：
//! 1. Todo 与项目任务完全独立，**不写 `learning_tasks`**，不参与项目进度；
//! 2. 完成写 `completed_at`、取消完成清空，绝不把删除当作完成；
//! 3. 所有查询都带 `owner_id`，`project_id` 只作可选关联且必须属于当前用户。

use chrono::NaiveDate;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::todo::dto::{
    CreateTodoRequest, TodoItem, TodoListData, TodoQuery, TodoRow, TodoSummary, UpdateTodoRequest,
};
use crate::modules::todo::rules::{self, TodoView};
use crate::shared::{AppError, AppResult, TodoStatus};

const TODO_COLUMNS: &str =
    "id, project_id, title, note, status, due_date, completed_at, created_at, updated_at";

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

async fn fetch_row(pool: &PgPool, owner_id: Uuid, todo_id: Uuid) -> AppResult<TodoRow> {
    let sql = format!("SELECT {TODO_COLUMNS} FROM todos WHERE id = $1 AND owner_id = $2");
    sqlx::query_as::<_, TodoRow>(sqlx::AssertSqlSafe(sql))
        .bind(todo_id)
        .bind(owner_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("待办不存在".to_string()))
}

/// 待办列表。`view=today` 只含今天到期；`overdue` 只含逾期未完成；
/// `all` 不按日期过滤。完成项排在未完成之后。
pub async fn list(
    pool: &PgPool,
    owner_id: Uuid,
    query: &TodoQuery,
    today: NaiveDate,
    limit: i64,
    offset: i64,
) -> AppResult<TodoListData> {
    let view = rules::parse_view(query.view.as_deref())?;
    let view_filter: Option<&str> = match view {
        TodoView::All => None,
        TodoView::Today => Some("today"),
        TodoView::Overdue => Some("overdue"),
    };
    let status_filter = query.status.map(|status| status.as_str().to_string());

    let where_sql = r#"
        WHERE owner_id = $1
          AND ($2::text IS NULL OR status = $2)
          AND (
              $3::text IS NULL
              OR ($3 = 'today' AND due_date = $4::date)
              OR ($3 = 'overdue' AND due_date < $4::date AND status = 'open')
          )
    "#;

    let sql = format!(
        "SELECT {TODO_COLUMNS} FROM todos {where_sql} \
         ORDER BY CASE WHEN status = 'open' THEN 0 ELSE 1 END, \
                  due_date ASC NULLS LAST, created_at DESC, id DESC \
         LIMIT $5 OFFSET $6"
    );
    let rows = sqlx::query_as::<_, TodoRow>(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(&status_filter)
        .bind(view_filter)
        .bind(today)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    let total_sql = format!("SELECT COUNT(*) FROM todos {where_sql}");
    let total = sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(total_sql))
        .bind(owner_id)
        .bind(&status_filter)
        .bind(view_filter)
        .bind(today)
        .fetch_one(pool)
        .await?;

    let items = rows
        .into_iter()
        .map(TodoItem::try_from)
        .collect::<AppResult<Vec<_>>>()?;

    let summary = sqlx::query_as::<_, TodoSummary>(
        r#"
        SELECT
            COUNT(*) FILTER (WHERE status = 'open')::bigint AS open,
            COUNT(*) FILTER (WHERE status = 'open' AND due_date = $2::date)::bigint AS today,
            COUNT(*) FILTER (WHERE status = 'open' AND due_date < $2::date)::bigint AS overdue,
            COUNT(*) FILTER (
                WHERE status = 'done'
                  AND completed_at >= $2::date
                  AND completed_at < ($2::date + INTERVAL '1 day')
            )::bigint AS done_today
        FROM todos
        WHERE owner_id = $1
        "#,
    )
    .bind(owner_id)
    .bind(today)
    .fetch_one(pool)
    .await?;

    Ok(TodoListData {
        items,
        total,
        summary,
    })
}

pub async fn create(
    pool: &PgPool,
    owner_id: Uuid,
    payload: CreateTodoRequest,
) -> AppResult<TodoItem> {
    let title = rules::normalize_title(&payload.title)?;
    let note = payload
        .note
        .as_deref()
        .map(rules::normalize_note)
        .transpose()?;

    if let Some(project_id) = payload.project_id {
        ensure_project_owned(pool, owner_id, project_id).await?;
    }

    let sql = format!(
        "INSERT INTO todos (owner_id, project_id, title, note, due_date) \
         VALUES ($1, $2, $3, $4, $5) RETURNING {TODO_COLUMNS}"
    );
    let row = sqlx::query_as::<_, TodoRow>(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(payload.project_id)
        .bind(title)
        .bind(note)
        .bind(payload.due_date)
        .fetch_one(pool)
        .await?;

    TodoItem::try_from(row)
}

/// 更新待办。`status` 切到 done 时写 `completed_at=now()`，切回 open 时清空。
pub async fn update(
    pool: &PgPool,
    owner_id: Uuid,
    todo_id: Uuid,
    payload: UpdateTodoRequest,
) -> AppResult<TodoItem> {
    let current = fetch_row(pool, owner_id, todo_id).await?;
    let current_status = TodoStatus::parse(&current.status)?;
    let target_status = payload.status.unwrap_or(current_status);

    let title = match payload.title.as_deref() {
        Some(value) => Some(rules::normalize_title(value)?),
        None => None,
    };

    let note_set = payload.note.is_some();
    let note = match payload.note {
        Some(Some(value)) => Some(rules::normalize_note(&value)?),
        Some(None) => None,
        None => None,
    };

    let due_set = payload.due_date.is_some();
    let due_date = payload.due_date.flatten();

    let project_set = payload.project_id.is_some();
    let project_id = payload.project_id.flatten();
    if let Some(project_id) = project_id {
        ensure_project_owned(pool, owner_id, project_id).await?;
    }

    let nothing_to_do =
        title.is_none() && !note_set && !due_set && !project_set && target_status == current_status;

    if nothing_to_do {
        return TodoItem::try_from(current);
    }

    let sql = format!(
        r#"
        UPDATE todos
        SET title = COALESCE($2::text, title),
            note = CASE WHEN $3::bool THEN $4::text ELSE note END,
            due_date = CASE WHEN $5::bool THEN $6::date ELSE due_date END,
            project_id = CASE WHEN $7::bool THEN $8::uuid ELSE project_id END,
            status = $9,
            completed_at = CASE
                WHEN $9 = 'done' AND completed_at IS NULL THEN now()
                WHEN $9 = 'open' THEN NULL
                ELSE completed_at
            END,
            updated_at = now()
        WHERE id = $1 AND owner_id = $10
        RETURNING {TODO_COLUMNS}
        "#
    );

    let row = sqlx::query_as::<_, TodoRow>(sqlx::AssertSqlSafe(sql))
        .bind(todo_id)
        .bind(title)
        .bind(note_set)
        .bind(note)
        .bind(due_set)
        .bind(due_date)
        .bind(project_set)
        .bind(project_id)
        .bind(target_status.as_str())
        .bind(owner_id)
        .fetch_one(pool)
        .await?;

    TodoItem::try_from(row)
}

/// 物理删除待办（删除是删除，不是完成；完成已由 completed_at 表达）。
pub async fn delete(pool: &PgPool, owner_id: Uuid, todo_id: Uuid) -> AppResult<()> {
    let result = sqlx::query("DELETE FROM todos WHERE id = $1 AND owner_id = $2")
        .bind(todo_id)
        .bind(owner_id)
        .execute(pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("待办不存在".to_string()));
    }
    Ok(())
}
