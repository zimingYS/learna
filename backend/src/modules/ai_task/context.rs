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
    ArtifactDigest, ArtifactRow, ContentDigest, ContentRow, EvidenceDigest, EvidenceRow,
    GoalDigest, GoalRow, MasteryDigest, MasteryRow, ProjectDigest, ProjectRow, ProjectStageRow,
    ReviewDigest, ReviewRow, RoadmapDigest, RoadmapRow, SessionDigest, SessionRow, StageDigest,
    TaskDigest, TaskRow, TotalsRow,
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
    pub project: Option<ProjectDigest>,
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
    // 查询互不依赖，串行会让一次分析多付多份 RTT
    let (totals, sessions, contents, evidence, tasks, project) = tokio::try_join!(
        fetch_totals(db, owner_id, since, project_id),
        fetch_sessions(db, owner_id, since, project_id),
        fetch_contents(db, owner_id, project_id),
        fetch_evidence(db, owner_id, since, project_id),
        fetch_tasks(db, owner_id, project_id),
        collect_project(db, owner_id, project_id),
    )?;

    let truncated = totals.session_count > sessions.len() as i64
        || contents.len() as i64 == rules::MAX_CONTENTS
        || evidence.len() as i64 == rules::MAX_EVIDENCE
        || tasks.len() as i64 == rules::MAX_TASKS
        || project.as_ref().is_some_and(|item| {
            item.goals.len() as i64 == rules::MAX_PROJECT_GOALS
                || item.stages.len() as i64 == rules::MAX_PROJECT_STAGES
                || item.mastery.len() as i64 == rules::MAX_PROJECT_MASTERY
                || item.reviews.len() as i64 == rules::MAX_PROJECT_REVIEWS
                || item.artifacts.len() as i64 == rules::MAX_PROJECT_ARTIFACTS
        });

    Ok(CollectedContext {
        sessions: sessions.into_iter().map(to_session_digest).collect(),
        contents: contents.into_iter().map(to_content_digest).collect(),
        evidence: evidence.into_iter().map(to_evidence_digest).collect(),
        tasks: tasks.into_iter().map(to_task_digest).collect(),
        project,
        total_minutes: totals.total_minutes,
        session_count: totals.session_count,
        truncated,
    })
}

/// 项目级结构上下文。`project_id` 为空（全局分析）时返回 `None`；
/// 项目不存在或不属于该 owner 时同样返回 `None`，由调用方决定 404 还是直接忽略。
pub async fn collect_project(
    db: &PgPool,
    owner_id: Uuid,
    project_id: Option<Uuid>,
) -> AppResult<Option<ProjectDigest>> {
    let Some(project_id) = project_id else {
        return Ok(None);
    };

    let (project, goals, roadmap, stages, mastery, reviews, artifacts) = tokio::try_join!(
        fetch_project(db, owner_id, project_id),
        fetch_goals(db, owner_id, project_id),
        fetch_roadmap(db, owner_id, project_id),
        fetch_stages(db, owner_id, project_id),
        fetch_mastery(db, owner_id, project_id),
        fetch_reviews(db, owner_id, project_id),
        fetch_artifacts(db, owner_id, project_id),
    )?;

    let Some(project) = project else {
        return Ok(None);
    };

    Ok(Some(ProjectDigest {
        name: rules::truncate(&project.name, 160),
        description: rules::normalize_text(project.description.as_deref()),
        project_type: project.project_type,
        status: project.status,
        deadline_type: project.deadline_type,
        deadline_at: project.deadline_at.map(|value| value.to_rfc3339()),
        goals: goals.into_iter().map(to_goal_digest).collect(),
        roadmap: roadmap.map(to_roadmap_digest),
        stages: stages.into_iter().map(to_stage_digest).collect(),
        mastery: mastery.into_iter().map(to_mastery_digest).collect(),
        reviews: reviews.into_iter().map(to_review_digest).collect(),
        artifacts: artifacts.into_iter().map(to_artifact_digest).collect(),
    }))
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

fn to_goal_digest(row: GoalRow) -> GoalDigest {
    GoalDigest {
        title: rules::truncate(&row.title, 200),
        description: rules::normalize_text(row.description.as_deref()),
        goal_type: row.goal_type,
        status: row.status,
        target_at: row.target_at.map(|value| value.to_rfc3339()),
    }
}

fn to_roadmap_digest(row: RoadmapRow) -> RoadmapDigest {
    RoadmapDigest {
        version: row.version,
        status: row.status,
        source: row.source,
        change_summary: rules::normalize_text(row.change_summary.as_deref()),
    }
}

fn to_stage_digest(row: ProjectStageRow) -> StageDigest {
    StageDigest {
        name: rules::truncate(&row.name, 160),
        description: rules::normalize_text(row.description.as_deref()),
        sequence_no: row.sequence_no,
        status: row.status,
    }
}

fn to_mastery_digest(row: MasteryRow) -> MasteryDigest {
    MasteryDigest {
        content_title: rules::truncate(&row.content_title, 200),
        current_status: row.current_status,
        target_mastery_level: row.target_mastery_level,
        recognized_level: row.recognized_level,
        self_level: row.self_level,
        system_level: row.system_level,
        assessed_at: row.assessed_at.map(|value| value.to_rfc3339()),
        assessment_method: row.assessment_method.map(|text| rules::truncate(&text, 80)),
    }
}

fn to_review_digest(row: ReviewRow) -> ReviewDigest {
    ReviewDigest {
        content_title: rules::truncate(&row.content_title, 200),
        review_type: row.review_type,
        status: row.status,
        next_review_at: row.next_review_at.map(|value| value.to_rfc3339()),
        interval_seconds: row.interval_seconds,
        repetition_count: row.repetition_count,
    }
}

fn to_artifact_digest(row: ArtifactRow) -> ArtifactDigest {
    ArtifactDigest {
        title: rules::truncate(&row.title, 200),
        artifact_type: row.artifact_type,
        description: rules::normalize_text(row.description.as_deref()),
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
            ORDER BY (pcs.project_id = $2::uuid) DESC NULLS LAST, p.updated_at DESC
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
    project_id: Option<Uuid>,
) -> AppResult<Vec<EvidenceRow>> {
    // 证据本身只有 owner_id + 可空 session_id，但挂到 session 后即可推导项目归属。
    // 指定项目时必须沿 session 过滤：否则同 owner 其他项目的证据会混入本次上下文。
    // 无 session 的证据无法确定归属，项目分析时宁可少给也不跨项目外送。
    let rows = sqlx::query_as::<_, EvidenceRow>(
        r#"
        SELECT e.evidence_type, e.title, e.description
        FROM learning_evidence e
        WHERE e.owner_id = $1
          AND e.created_at >= $2
          AND (
              $3::uuid IS NULL
              OR EXISTS (
                  SELECT 1 FROM learning_sessions s
                  WHERE s.id = e.session_id
                    AND s.owner_id = e.owner_id
                    AND (
                        s.primary_project_id = $3
                        OR EXISTS (
                            SELECT 1 FROM session_projects sp
                            WHERE sp.session_id = s.id AND sp.project_id = $3
                        )
                    )
              )
          )
        ORDER BY e.created_at DESC, e.id DESC
        LIMIT $4
        "#,
    )
    .bind(owner_id)
    .bind(since)
    .bind(project_id)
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

async fn fetch_project(
    db: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<Option<ProjectRow>> {
    let row = sqlx::query_as::<_, ProjectRow>(
        r#"
        SELECT name, description, project_type, status, deadline_type, deadline_at
        FROM learning_projects
        WHERE id = $2 AND owner_id = $1
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .fetch_optional(db)
    .await?;

    Ok(row)
}

async fn fetch_goals(db: &PgPool, owner_id: Uuid, project_id: Uuid) -> AppResult<Vec<GoalRow>> {
    let rows = sqlx::query_as::<_, GoalRow>(
        r#"
        SELECT g.title, g.description, g.goal_type, g.status, g.target_at
        FROM project_goals g
        JOIN learning_projects p ON p.id = g.project_id
        WHERE p.owner_id = $1
          AND g.project_id = $2
          AND g.status <> 'cancelled'
        ORDER BY g.created_at ASC, g.id ASC
        LIMIT $3
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(rules::MAX_PROJECT_GOALS)
    .fetch_all(db)
    .await?;

    Ok(rows)
}

async fn fetch_roadmap(
    db: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<Option<RoadmapRow>> {
    // 优先当前生效路线；没有 active 时退到最新 draft，避免把即将被取代的旧版本当上下文
    let row = sqlx::query_as::<_, RoadmapRow>(
        r#"
        SELECT r.version, r.status, r.source, r.change_summary
        FROM roadmaps r
        JOIN learning_projects p ON p.id = r.project_id
        WHERE p.owner_id = $1 AND r.project_id = $2
        ORDER BY CASE r.status WHEN 'active' THEN 0 WHEN 'draft' THEN 1 ELSE 2 END,
                 r.version DESC
        LIMIT 1
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .fetch_optional(db)
    .await?;

    Ok(row)
}

async fn fetch_stages(
    db: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<Vec<ProjectStageRow>> {
    let rows = sqlx::query_as::<_, ProjectStageRow>(
        r#"
        WITH current_roadmap AS (
            SELECT r.id
            FROM roadmaps r
            JOIN learning_projects p ON p.id = r.project_id
            WHERE p.owner_id = $1 AND r.project_id = $2
            ORDER BY CASE r.status WHEN 'active' THEN 0 WHEN 'draft' THEN 1 ELSE 2 END,
                     r.version DESC
            LIMIT 1
        )
        SELECT s.name, s.description, s.sequence_no, s.status
        FROM stages s
        JOIN current_roadmap cr ON cr.id = s.roadmap_id
        ORDER BY s.sequence_no ASC, s.id ASC
        LIMIT $3
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(rules::MAX_PROJECT_STAGES)
    .fetch_all(db)
    .await?;

    Ok(rows)
}

async fn fetch_mastery(
    db: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<Vec<MasteryRow>> {
    let rows = sqlx::query_as::<_, MasteryRow>(
        r#"
        SELECT c.title AS content_title,
               pc.current_status,
               pc.target_mastery_level,
               latest.recognized_level,
               latest.self_level,
               latest.system_level,
               latest.assessed_at,
               latest.assessment_method
        FROM project_contents pc
        JOIN learning_projects p ON p.id = pc.project_id
        JOIN learning_contents c ON c.id = pc.content_id AND c.owner_id = p.owner_id
        LEFT JOIN LATERAL (
            SELECT ma.recognized_level, ma.self_level, ma.system_level,
                   ma.assessed_at, ma.assessment_method
            FROM mastery_assessments ma
            WHERE ma.project_content_id = pc.id AND ma.owner_id = p.owner_id
            ORDER BY ma.assessed_at DESC, ma.id DESC
            LIMIT 1
        ) latest ON TRUE
        WHERE p.owner_id = $1 AND pc.project_id = $2
        ORDER BY pc.updated_at DESC, pc.id DESC
        LIMIT $3
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(rules::MAX_PROJECT_MASTERY)
    .fetch_all(db)
    .await?;

    Ok(rows)
}

async fn fetch_reviews(db: &PgPool, owner_id: Uuid, project_id: Uuid) -> AppResult<Vec<ReviewRow>> {
    let rows = sqlx::query_as::<_, ReviewRow>(
        r#"
        SELECT c.title AS content_title,
               ri.review_type,
               ri.status,
               ri.next_review_at,
               ri.interval_seconds,
               ri.repetition_count
        FROM review_items ri
        JOIN project_contents pc ON pc.id = ri.project_content_id
        JOIN learning_projects p ON p.id = pc.project_id
        JOIN learning_contents c ON c.id = ri.content_id AND c.owner_id = p.owner_id
        WHERE p.owner_id = $1
          AND ri.owner_id = $1
          AND pc.project_id = $2
          AND ri.status IN ('active', 'paused')
        ORDER BY ri.next_review_at ASC NULLS LAST, ri.updated_at DESC, ri.id DESC
        LIMIT $3
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(rules::MAX_PROJECT_REVIEWS)
    .fetch_all(db)
    .await?;

    Ok(rows)
}

async fn fetch_artifacts(
    db: &PgPool,
    owner_id: Uuid,
    project_id: Uuid,
) -> AppResult<Vec<ArtifactRow>> {
    let rows = sqlx::query_as::<_, ArtifactRow>(
        r#"
        SELECT a.title, a.artifact_type, a.description
        FROM artifacts a
        JOIN learning_projects p ON p.id = a.project_id
        WHERE p.owner_id = $1 AND a.owner_id = $1 AND a.project_id = $2
        ORDER BY a.updated_at DESC, a.id DESC
        LIMIT $3
        "#,
    )
    .bind(owner_id)
    .bind(project_id)
    .bind(rules::MAX_PROJECT_ARTIFACTS)
    .fetch_all(db)
    .await?;

    Ok(rows)
}
