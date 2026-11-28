//! M06 掌握度评价编排：写评价 → 投影认定 → 联动项目内容状态。
//!
//! 两条结构性约束：
//! 1. **只追加**：任何操作都不改历史行的等级字段。用户确认系统评价时追加一行认定结果，
//!    原建议行只被打上 `confirmed_at`（「这条建议已被消费」），等级原样保留；
//! 2. **评价与状态联动必须同事务**：否则会出现「等级已认定、项目内容还是 learning」。

use std::collections::HashMap;

use sqlx::{Executor, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::evidence::dto::EvidenceItem;
use crate::modules::mastery::dto::{
    AssessmentEvidenceRow, AssessmentItem, AssessmentListData, AssessmentQuery, AssessmentRow,
    ContextRow, CreateAssessmentRequest,
};
use crate::modules::mastery::rules;
use crate::shared::{AppError, AppResult, ProjectContentStatus};

/// 记录一次自评。
///
/// 首次评价时认定等级初始采用自评（PRD §7.2）——自评行本身就是用户自己的认定，
/// 因此 `confirmed_at` 一并写入；系统评价变化只会生成建议行（`confirmed_at = NULL`），
/// 用户确认后才追加新的认定行。
pub async fn create(
    pool: &PgPool,
    owner_id: Uuid,
    payload: CreateAssessmentRequest,
) -> AppResult<AssessmentItem> {
    let self_level = rules::ensure_level(payload.self_level)?;
    rules::reject_direct_write("system_level", payload.system_level.is_some())?;
    rules::reject_direct_write("recognized_level", payload.recognized_level.is_some())?;

    let reason = rules::normalize_reason(payload.assessment_reason.as_deref())?;
    let evidence_ids = rules::normalize_evidence_ids(payload.evidence_ids)?;

    let mut tx = pool.begin().await?;

    // 先锁关联行，把「读当前态 → 判达标 → 写状态」固定成一次原子决策
    let context = fetch_context_locked(&mut tx, owner_id, payload.project_content_id).await?;
    let current_status = ProjectContentStatus::parse(&context.current_status)?;
    let plan = rules::plan_status(
        context.target_mastery_level,
        self_level,
        current_status,
        payload.declare_achieved,
    )?;

    if !evidence_ids.is_empty() {
        ensure_evidence_owned(&mut tx, owner_id, &evidence_ids).await?;
    }

    let row = sqlx::query_as::<_, AssessmentRow>(
        r#"
        INSERT INTO mastery_assessments (
            owner_id, project_content_id, self_level, recognized_level,
            assessment_reason, assessment_method, confirmed_at
        ) VALUES ($1, $2, $3, $3, $4, $5, now())
        RETURNING id, project_content_id, self_level, system_level, recognized_level,
                  disagreement_status, assessment_reason, assessment_method,
                  assessed_at, confirmed_at
        "#,
    )
    .bind(owner_id)
    .bind(context.project_content_id)
    .bind(self_level)
    .bind(&reason)
    .bind(rules::METHOD_SELF_REPORT)
    .fetch_one(&mut *tx)
    .await?;

    link_evidence(&mut tx, row.id, &evidence_ids).await?;
    apply_status(&mut tx, context.project_content_id, plan).await?;

    let mut evidence = load_evidence(&mut *tx, &[row.id]).await?;
    let attached = evidence.remove(&row.id).unwrap_or_default();

    tx.commit().await?;
    AssessmentItem::assemble(row, attached)
}

/// 确认系统评价：追加一条认定行，原建议行标记为已消费。
///
/// 阶段一没有系统评价（L0–L4 阈值未定），因此真实数据上这里只会返回 409；阶段二接上
/// 算法后直接可用。**不提供「确认成任意值」的入口**——确认的含义是接受系统的结论，
/// 允许改值就等于让用户替系统下结论。
pub async fn confirm(pool: &PgPool, owner_id: Uuid, id: Uuid) -> AppResult<AssessmentItem> {
    let mut tx = pool.begin().await?;

    let source = fetch(&mut tx, owner_id, id).await?;
    let Some(system_level) = source.system_level else {
        return Err(AppError::Conflict(
            "该条评价不含系统评价，没有可确认的内容".to_string(),
        ));
    };

    // 先锁关联行：确认与自评都要改 project_contents，锁顺序一致才不会互相卡死
    let context = fetch_context_locked(&mut tx, owner_id, source.project_content_id).await?;
    let current_status = ProjectContentStatus::parse(&context.current_status)?;
    let plan = rules::plan_status(
        context.target_mastery_level,
        system_level,
        current_status,
        false,
    )?;

    // 条件更新即乐观并发：并发确认同一条建议时，后到的那次拿不到行
    let claimed = sqlx::query(
        r#"
        UPDATE mastery_assessments
        SET confirmed_at = now()
        WHERE id = $1 AND owner_id = $2 AND confirmed_at IS NULL
        "#,
    )
    .bind(id)
    .bind(owner_id)
    .execute(&mut *tx)
    .await?
    .rows_affected();

    if claimed == 0 {
        return Err(AppError::Conflict("该条评价已确认过".to_string()));
    }

    let row = sqlx::query_as::<_, AssessmentRow>(
        r#"
        INSERT INTO mastery_assessments (
            owner_id, project_content_id, self_level, system_level, recognized_level,
            confidence, disagreement_status, assessment_reason, assessment_method, confirmed_at
        )
        SELECT owner_id, project_content_id, self_level, system_level, system_level,
               confidence, disagreement_status, assessment_reason, $2, now()
        FROM mastery_assessments
        WHERE id = $1
        RETURNING id, project_content_id, self_level, system_level, recognized_level,
                  disagreement_status, assessment_reason, assessment_method,
                  assessed_at, confirmed_at
        "#,
    )
    .bind(id)
    .bind(rules::METHOD_USER_CONFIRM)
    .fetch_one(&mut *tx)
    .await?;

    // 证据随认定行一起延续，否则「确认后的认定」会丢掉当初的依据
    sqlx::query(
        r#"
        INSERT INTO mastery_assessment_evidence (assessment_id, evidence_id)
        SELECT $1, evidence_id FROM mastery_assessment_evidence WHERE assessment_id = $2
        "#,
    )
    .bind(row.id)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    apply_status(&mut tx, context.project_content_id, plan).await?;

    let mut evidence = load_evidence(&mut *tx, &[row.id]).await?;
    let attached = evidence.remove(&row.id).unwrap_or_default();

    tx.commit().await?;
    AssessmentItem::assemble(row, attached)
}

/// 评价历史：`assessed_at DESC, id DESC`，最新一条即当前认定
pub async fn list(
    pool: &PgPool,
    owner_id: Uuid,
    query: AssessmentQuery,
) -> AppResult<AssessmentListData> {
    let (limit, offset) = query.window();

    let filter = r#"
        FROM mastery_assessments ma
        JOIN project_contents pc ON pc.id = ma.project_content_id
        WHERE ma.owner_id = $1
          AND ($2::uuid IS NULL OR ma.project_content_id = $2)
          AND ($3::uuid IS NULL OR pc.content_id = $3)
          AND ($4::uuid IS NULL OR pc.project_id = $4)
    "#;

    let page_sql = format!(
        r#"
        SELECT ma.id, ma.project_content_id, ma.self_level, ma.system_level,
               ma.recognized_level, ma.disagreement_status, ma.assessment_reason,
               ma.assessment_method, ma.assessed_at, ma.confirmed_at
        {filter}
        ORDER BY ma.assessed_at DESC, ma.id DESC
        LIMIT $5 OFFSET $6
        "#
    );
    let count_sql = format!("SELECT COUNT(*) {filter}");

    let rows = sqlx::query_as::<_, AssessmentRow>(sqlx::AssertSqlSafe(page_sql))
        .bind(owner_id)
        .bind(query.project_content_id)
        .bind(query.content_id)
        .bind(query.project_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    let total = sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(count_sql))
        .bind(owner_id)
        .bind(query.project_content_id)
        .bind(query.content_id)
        .bind(query.project_id)
        .fetch_one(pool)
        .await?;

    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let mut evidence = load_evidence(pool, &ids).await?;

    let items = rows
        .into_iter()
        .map(|row| {
            let attached = evidence.remove(&row.id).unwrap_or_default();
            AssessmentItem::assemble(row, attached)
        })
        .collect::<AppResult<Vec<_>>>()?;

    Ok(AssessmentListData { items, total })
}

/// 评价详情
pub async fn detail(pool: &PgPool, owner_id: Uuid, id: Uuid) -> AppResult<AssessmentItem> {
    let row = sqlx::query_as::<_, AssessmentRow>(
        r#"
        SELECT id, project_content_id, self_level, system_level, recognized_level,
               disagreement_status, assessment_reason, assessment_method,
               assessed_at, confirmed_at
        FROM mastery_assessments
        WHERE id = $1 AND owner_id = $2
        "#,
    )
    .bind(id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("评价不存在".to_string()))?;

    let mut evidence = load_evidence(pool, &[id]).await?;
    let attached = evidence.remove(&id).unwrap_or_default();

    AssessmentItem::assemble(row, attached)
}

/// 取关联行并锁住；归属通过所属项目判定，越权与不存在同为 404
async fn fetch_context_locked(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    project_content_id: Uuid,
) -> AppResult<ContextRow> {
    sqlx::query_as::<_, ContextRow>(
        r#"
        SELECT pc.id AS project_content_id, pc.project_id, pc.current_status,
               pc.target_mastery_level, pc.achieved_at
        FROM project_contents pc
        JOIN learning_projects p ON p.id = pc.project_id
        WHERE pc.id = $1 AND p.owner_id = $2
        FOR UPDATE OF pc
        "#,
    )
    .bind(project_content_id)
    .bind(owner_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| AppError::NotFound("项目内容关联不存在".to_string()))
}

/// 单条评价（不加锁；确认流程靠关联行锁串行化）
async fn fetch(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    id: Uuid,
) -> AppResult<AssessmentRow> {
    sqlx::query_as::<_, AssessmentRow>(
        r#"
        SELECT id, project_content_id, self_level, system_level, recognized_level,
               disagreement_status, assessment_reason, assessment_method,
               assessed_at, confirmed_at
        FROM mastery_assessments
        WHERE id = $1 AND owner_id = $2
        "#,
    )
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| AppError::NotFound("评价不存在".to_string()))
}

/// 证据必须全部属于当前用户；任一不属于即 404（与项目/内容一致，不给探测留口子）
async fn ensure_evidence_owned(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    evidence_ids: &[Uuid],
) -> AppResult<()> {
    let found = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM learning_evidence WHERE owner_id = $1 AND id = ANY($2)",
    )
    .bind(owner_id)
    .bind(evidence_ids)
    .fetch_one(&mut **tx)
    .await?;

    if found != evidence_ids.len() as i64 {
        return Err(AppError::NotFound("证据不存在".to_string()));
    }

    Ok(())
}

async fn link_evidence(
    tx: &mut Transaction<'_, Postgres>,
    assessment_id: Uuid,
    evidence_ids: &[Uuid],
) -> AppResult<()> {
    for evidence_id in evidence_ids {
        sqlx::query(
            "INSERT INTO mastery_assessment_evidence (assessment_id, evidence_id) VALUES ($1, $2)",
        )
        .bind(assessment_id)
        .bind(evidence_id)
        .execute(&mut **tx)
        .await?;
    }

    Ok(())
}

/// 按评价 id 批量取证据：一页 20 条评价也只多一次查询，不会退化成 N+1
async fn load_evidence<'e, E>(
    executor: E,
    assessment_ids: &[Uuid],
) -> AppResult<HashMap<Uuid, Vec<EvidenceItem>>>
where
    E: Executor<'e, Database = Postgres>,
{
    if assessment_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let rows = sqlx::query_as::<_, AssessmentEvidenceRow>(
        r#"
        SELECT mae.assessment_id, e.id, e.session_id, e.evidence_type,
               e.title, e.description, e.external_url, e.created_at
        FROM mastery_assessment_evidence mae
        JOIN learning_evidence e ON e.id = mae.evidence_id
        WHERE mae.assessment_id = ANY($1)
        ORDER BY e.created_at DESC, e.id DESC
        "#,
    )
    .bind(assessment_ids)
    .fetch_all(executor)
    .await?;

    let mut grouped: HashMap<Uuid, Vec<EvidenceItem>> = HashMap::new();
    for row in rows {
        let (assessment_id, item) = row.into_pair()?;
        grouped.entry(assessment_id).or_default().push(item);
    }

    Ok(grouped)
}

/// 联动项目内容状态。
///
/// `Achieve` 只在首次达成时写 `achieved_at`（`COALESCE`）：「什么时候第一次达成」
/// 与「现在是不是达成」是两个事实；`RevertToLearning` 刻意保留 `achieved_at`（ERD §5.4）。
async fn apply_status(
    tx: &mut Transaction<'_, Postgres>,
    project_content_id: Uuid,
    plan: rules::StatusPlan,
) -> AppResult<()> {
    match plan {
        rules::StatusPlan::Keep => {}
        rules::StatusPlan::Achieve => {
            sqlx::query(
                r#"
                UPDATE project_contents
                SET current_status = 'achieved',
                    achieved_at = COALESCE(achieved_at, now()),
                    updated_at = now()
                WHERE id = $1 AND current_status <> 'achieved'
                "#,
            )
            .bind(project_content_id)
            .execute(&mut **tx)
            .await?;
        }
        rules::StatusPlan::RevertToLearning => {
            sqlx::query(
                r#"
                UPDATE project_contents
                SET current_status = 'learning', updated_at = now()
                WHERE id = $1 AND current_status = 'achieved'
                "#,
            )
            .bind(project_content_id)
            .execute(&mut **tx)
            .await?;
        }
    }

    Ok(())
}
