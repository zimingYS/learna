//! 学习数据取数。
//!
//! 三条硬约束贯穿本文件：
//! 1. 每条 SQL 都带 `owner_id`（或经 owner 校验的 `JOIN`），不依赖上层传参保证隔离；
//! 2. 一律排除软删行，否则 AI 会分析用户已经删掉的内容；
//! 3. 条数与文本长度都限量，避免超上下文窗口与数据过度外送（PRD §12.4）。

use sqlx::PgPool;
use sqlx::types::chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::ai_task::dto::{
    ContentDigest, ContentRow, EvidenceDigest, EvidenceRow, SessionDigest, SessionRow, TaskDigest,
    TaskRow, TotalsRow,
};
use crate::modules::ai_task::rules;
use crate::shared::AppResult;

/// 送进模型的数据快照（已归一、已截断）
#[derive(Debug)]
pub struct CollectedContext {
    pub sessions: Vec<SessionDigest>,
    pub contents: Vec<ContentDigest>,
    pub evidence: Vec<EvidenceDigest>,
    pub tasks: Vec<TaskDigest>,
    pub total_minutes: i64,
    pub session_count: i64,
    pub truncated: bool,
}

pub async fn collect(
    db: &PgPool,
    owner_id: Uuid,
    since: DateTime<Utc>,
    project_id: Option<Uuid>,
) -> AppResult<CollectedContext> {
    // 五个查询互不依赖，串行会让一次分析多付四份 RTT
    let (totals, sessions, contents, evidence, tasks) = tokio::try_join!(
        fetch_totals(db, owner_id, since, project_id),
        fetch_sessions(db, owner_id, since, project_id),
        fetch_contents(db, owner_id, project_id),
        fetch_evidence(db, owner_id, since),
        fetch_tasks(db, owner_id, project_id),
    )?;

    let truncated = totals.session_count > sessions.len() as i64
        || contents.len() as i64 == rules::MAX_CONTENTS
        || evidence.len() as i64 == rules::MAX_EVIDENCE
        || tasks.len() as i64 == rules::MAX_TASKS;

    Ok(CollectedContext {
        sessions: sessions.into_iter().map(to_session_digest).collect(),
        contents: contents.into_iter().map(to_content_digest).collect(),
        evidence: evidence.into_iter().map(to_evidence_digest).collect(),
        tasks: tasks.into_iter().map(to_task_digest).collect(),
        total_minutes: totals.total_minutes,
        session_count: totals.session_count,
        truncated,
    })
}

fn to_session_digest(row: SessionRow) -> SessionDigest {
    SessionDigest {
        title: row.title.map(|text| rules::truncate(&text, 200)),
        activity_type: row.activity_type,
        started_at: row.started_at.to_rfc3339(),
        duration_minutes: row.duration_minutes,
        project_name: row.project_name,
        summary: rules::normalize_text(row.summary.as_deref()),
        what_done: rules::normalize_text(row.what_done.as_deref()),
        problems: rules::normalize_text(row.problems.as_deref()),
        next_steps: rules::normalize_text(row.next_steps.as_deref()),
    }
}

fn to_content_digest(row: ContentRow) -> ContentDigest {
    ContentDigest {
        title: rules::truncate(&row.title, 200),
        content_type: row.content_type,
        status: row.status,
        project_name: row.project_name,
    }
}

fn to_evidence_digest(row: EvidenceRow) -> EvidenceDigest {
    EvidenceDigest {
        evidence_type: row.evidence_type,
        title: row.title.map(|text| rules::truncate(&text, 200)),
        description: rules::normalize_text(row.description.as_deref()),
    }
}

fn to_task_digest(row: TaskRow) -> TaskDigest {
    TaskDigest {
        title: rules::truncate(&row.title, 200),
        status: row.status,
        project_name: row.project_name,
    }
}

// 项目筛选条件在 totals 与 sessions 两处重复出现，刻意不抽常量：
// sqlx 0.9 只接受静态 SQL 字面量，`format!` 拼接会被判为动态 SQL 拒绝编译，
// 而用 `AssertSqlSafe` 绕过等于放弃这道静态检查。重复 8 行换「编译期可查」值得。

async fn fetch_totals(
    db: &PgPool,
    owner_id: Uuid,
    since: DateTime<Utc>,
    project_id: Option<Uuid>,
) -> AppResult<TotalsRow> {
    // 总量必须基于全量算，不能用被 LIMIT 截断的 sessions 求和；
    // 否则「累计 1200 分钟」会变成「最近 30 条共 400 分钟」，结论全错
    let row = sqlx::query_as::<_, TotalsRow>(
        r#"
        SELECT COALESCE(SUM(s.duration_minutes), 0)::BIGINT AS total_minutes,
               COUNT(*)::BIGINT AS session_count
        FROM learning_sessions s
        WHERE s.owner_id = $1
          AND s.deleted_at IS NULL
          AND s.started_at >= $2
          AND (
              $3::uuid IS NULL
              OR s.primary_project_id = $3
              OR EXISTS (
                  SELECT 1 FROM session_projects sp
                  WHERE sp.session_id = s.id AND sp.project_id = $3
              )
          )
        "#,
    )
    .bind(owner_id)
    .bind(since)
    .bind(project_id)
    .fetch_one(db)
    .await?;

    Ok(row)
}

async fn fetch_sessions(
    db: &PgPool,
    owner_id: Uuid,
    since: DateTime<Utc>,
    project_id: Option<Uuid>,
) -> AppResult<Vec<SessionRow>> {
    let rows = sqlx::query_as::<_, SessionRow>(
        r#"
        SELECT s.title,
               s.activity_type,
               s.started_at,
               s.duration_minutes,
               p.name AS project_name,
               s.summary,
               s.what_done,
               s.problems,
               s.next_steps
        FROM learning_sessions s
        LEFT JOIN learning_projects p ON p.id = s.primary_project_id
        WHERE s.owner_id = $1
          AND s.deleted_at IS NULL
          AND s.started_at >= $2
          AND (
              $3::uuid IS NULL
              OR s.primary_project_id = $3
              OR EXISTS (
                  SELECT 1 FROM session_projects sp
                  WHERE sp.session_id = s.id AND sp.project_id = $3
              )
          )
        ORDER BY s.started_at DESC, s.id DESC
        LIMIT $4
        "#,
    )
    .bind(owner_id)
    .bind(since)
    .bind(project_id)
    .bind(rules::MAX_SESSIONS)
    .fetch_all(db)
    .await?;

    Ok(rows)
}

async fn fetch_contents(
    db: &PgPool,
    owner_id: Uuid,
    project_id: Option<Uuid>,
) -> AppResult<Vec<ContentRow>> {
    // 一条内容可能挂多个项目，直接 JOIN 会重复出行；用 LATERAL 取「最近关联的那个」
    // 作为展示上下文，既避免重复也不丢内容
    let rows = sqlx::query_as::<_, ContentRow>(
        r#"
        SELECT c.title,
               c.content_type,
               pc.current_status AS status,
               pc.project_name
        FROM learning_contents c
        LEFT JOIN LATERAL (
            SELECT pcs.current_status, pcs.project_id, p.name AS project_name
            FROM project_contents pcs
            JOIN learning_projects p ON p.id = pcs.project_id
            WHERE pcs.content_id = c.id AND p.owner_id = c.owner_id
            ORDER BY p.updated_at DESC
            LIMIT 1
        ) pc ON TRUE
        WHERE c.owner_id = $1
          AND c.status = 'active'
          AND ($2::uuid IS NULL OR pc.project_id = $2)
        ORDER BY c.updated_at DESC, c.id DESC
        LIMIT $3
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(rules::MAX_CONTENTS)
    .fetch_all(db)
    .await?;

    Ok(rows)
}

async fn fetch_evidence(
    db: &PgPool,
    owner_id: Uuid,
    since: DateTime<Utc>,
) -> AppResult<Vec<EvidenceRow>> {
    // 证据是 owner 级资源（ERD §5.3：只有 owner_id + 可空 session_id），
    // 没有项目归属；按项目筛选时不做臆测性过滤，宁可多给也不漏掉用户写的证据
    let rows = sqlx::query_as::<_, EvidenceRow>(
        r#"
        SELECT evidence_type, title, description
        FROM learning_evidence
        WHERE owner_id = $1
          AND created_at >= $2
        ORDER BY created_at DESC, id DESC
        LIMIT $3
        "#,
    )
    .bind(owner_id)
    .bind(since)
    .bind(rules::MAX_EVIDENCE)
    .fetch_all(db)
    .await?;

    Ok(rows)
}

async fn fetch_tasks(
    db: &PgPool,
    owner_id: Uuid,
    project_id: Option<Uuid>,
) -> AppResult<Vec<TaskRow>> {
    // 未完成、被阻塞的排前面：AI 的「下一步建议」最需要这部分
    let rows = sqlx::query_as::<_, TaskRow>(
        r#"
        SELECT t.title, t.status, p.name AS project_name
        FROM learning_tasks t
        JOIN learning_projects p ON p.id = t.project_id
        WHERE p.owner_id = $1
          AND t.deleted_at IS NULL
          AND ($2::uuid IS NULL OR t.project_id = $2)
        ORDER BY CASE t.status
                     WHEN 'blocked' THEN 0
                     WHEN 'in_progress' THEN 1
                     WHEN 'todo' THEN 2
                     ELSE 3
                 END,
                 t.updated_at DESC,
                 t.id DESC
        LIMIT $3
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(rules::MAX_TASKS)
    .fetch_all(db)
    .await?;

    Ok(rows)
}
