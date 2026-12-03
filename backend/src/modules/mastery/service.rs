//! M06 掌握度评价编排：自评 → 系统评价建议 → 确认/拒绝 → 联动项目内容状态。
//!
//! 三条结构性约束：
//! 1. **只追加**：任何操作都不改历史行的等级字段。确认时追加一行认定结果，原建议行
//!    只打 `confirmed_at`；拒绝只打 `rejected_at`（消费标记是状态机，不是历史篡改）；
//! 2. **评价与状态联动必须同事务**：否则会出现「等级已认定、项目内容还是 learning」；
//! 3. **建议行不直接改认定**（任务书约束 2/10）：系统/AI 产出只落建议行，
//!    `recognized_level` 只在自评（=用户自己的认定）与确认（=用户决策）时变更。

use std::collections::HashMap;

use sqlx::{Executor, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::evidence::dto::EvidenceItem;
use crate::modules::mastery::dto::{
    AssessmentEvidenceRow, AssessmentItem, AssessmentListData, AssessmentQuery, AssessmentRow,
    ContextRow, CreateAssessmentRequest, EvidenceSignalsView, PythonMasteryEnvelope,
    PythonMasteryRequest, RejectRequest, SuggestRequest, SuggestionData,
};
use crate::modules::mastery::{evidence_scan, rules};
use crate::shared::{AppError, AppResult, ContentType, ProjectContentStatus};

/// 记录一次自评。
///
/// 首次评价时认定等级初始采用自评（PRD §7.2）——自评行本身就是用户自己的认定，
/// 因此 `confirmed_at` 一并写入；系统评价变化只生成建议行（`confirmed_at = NULL`），
/// 用户确认后才追加新的认定行。三个等级各记各的（ADR-011 D5 快照语义）：
/// `self_level` = 本次提交、`system_level` = 当时系统评价快照（若有）、
/// `recognized_level` = 自评值。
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

    // 当时系统评价快照（若有）→ 与本次自评一起冻结分歧（ADR-011 D5/D6）
    let system_snapshot = latest_system_level(&mut tx, context.project_content_id).await?;
    let disagreement = rules::disagreement(Some(self_level), system_snapshot);

    if !evidence_ids.is_empty() {
        ensure_evidence_owned(&mut tx, owner_id, &evidence_ids).await?;
    }

    let row = sqlx::query_as::<_, AssessmentRow>(
        r#"
        INSERT INTO mastery_assessments (
            owner_id, project_content_id, self_level, system_level, recognized_level,
            disagreement_status, assessment_reason, assessment_method, confirmed_at
        ) VALUES ($1, $2, $3, $4, $3, $5, $6, $7, now())
        RETURNING id, project_content_id, self_level, system_level, recognized_level,
                  confidence::float8 AS confidence, disagreement_status, assessment_reason,
                  assessment_method, evidence_adequacy, evidence_summary,
                  assessed_at, confirmed_at, rejected_at, reject_reason
        "#,
    )
    .bind(owner_id)
    .bind(context.project_content_id)
    .bind(self_level)
    .bind(system_snapshot)
    .bind(disagreement.map(|d| d.as_str()))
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

/// 系统评价（规则引擎，ADR-011 D3/D4）：按真实证据产出建议行，不改认定。
///
/// 证据不足时**不落行、不产出等级**，明确返回「证据不足」（任务书约束 9）——
/// 强行给等级就是虚构。触发时机为用户主动（D4）：不挂活动钩子、不加定时任务。
pub async fn evaluate_system(
    pool: &PgPool,
    owner_id: Uuid,
    payload: SuggestRequest,
) -> AppResult<SuggestionData> {
    rules::reject_direct_write("system_level", payload.system_level.is_some())?;
    rules::reject_direct_write("recognized_level", payload.recognized_level.is_some())?;
    rules::reject_direct_write("self_level", payload.self_level.is_some())?;
    rules::reject_direct_write("confidence", payload.confidence.is_some())?;

    let mut tx = pool.begin().await?;
    let context = fetch_context_locked(&mut tx, owner_id, payload.project_content_id).await?;
    let content_type = ContentType::parse(&context.content_type)?;

    let scan =
        evidence_scan::scan(&mut tx, owner_id, context.content_id, context.project_id).await?;
    let verdict = rules::score_level(scan.signals, content_type);

    let signals_view = EvidenceSignalsView {
        objective_count: scan.signals.objective_count,
        practice_sessions: scan.signals.practice_sessions,
        session_count: scan.signals.session_count,
        active_days: scan.signals.active_days,
        evidence_count: scan.signals.evidence_count,
    };

    // 证据不足：明确返回，不产出等级、不落行、不调 AI（约束 9）
    let Some(level) = verdict.level else {
        tx.commit().await?;
        return Ok(SuggestionData {
            assessment: None,
            evidence_adequacy: verdict.adequacy,
            signals: signals_view,
            message: Some(
                "证据不足：现有学习记录尚不足以判定掌握等级，请补充学习活动或练习结果后再试"
                    .to_string(),
            ),
        });
    };

    // 三等级快照（ADR-011 D5）：自评/认定取当时值，system_level 是本次产出
    let self_snapshot = latest_self_level(&mut tx, context.project_content_id).await?;
    let recognized_snapshot = latest_recognized_level(&mut tx, context.project_content_id).await?;
    let disagreement = rules::disagreement(self_snapshot, Some(level));

    let (reason, summary) = build_rule_notes(&scan, verdict, content_type);

    let row = sqlx::query_as::<_, AssessmentRow>(
        r#"
        INSERT INTO mastery_assessments (
            owner_id, project_content_id, self_level, system_level, recognized_level,
            confidence, disagreement_status, assessment_reason, assessment_method,
            evidence_adequacy, evidence_summary
        ) VALUES ($1, $2, $3, $4, $5, NULL, $6, $7, $8, $9, $10)
        RETURNING id, project_content_id, self_level, system_level, recognized_level,
                  confidence::float8 AS confidence, disagreement_status, assessment_reason,
                  assessment_method, evidence_adequacy, evidence_summary,
                  assessed_at, confirmed_at, rejected_at, reject_reason
        "#,
    )
    .bind(owner_id)
    .bind(context.project_content_id)
    .bind(self_snapshot)
    .bind(level)
    .bind(recognized_snapshot)
    .bind(disagreement.map(|d| d.as_str()))
    .bind(&reason)
    .bind(rules::METHOD_SYSTEM_RULE)
    .bind(verdict.adequacy.as_str())
    .bind(&summary)
    .fetch_one(&mut *tx)
    .await?;

    // 证据来源记录：挂真实 DB 行（任务书约束 8——AI/规则都不虚构证据）
    link_evidence(&mut tx, row.id, &scan.all_evidence_ids()).await?;

    let mut evidence = load_evidence(&mut *tx, &[row.id]).await?;
    let attached = evidence.remove(&row.id).unwrap_or_default();

    tx.commit().await?;
    Ok(SuggestionData {
        assessment: Some(AssessmentItem::assemble(row, attached)?),
        evidence_adequacy: verdict.adequacy,
        signals: signals_view,
        message: None,
    })
}

/// AI 掌握度建议（ADR-011 D8）：规则引擎先算充分程度，AI 只在 ≥ limited 时参与。
///
/// 三条边界：
/// 1. **insufficient 短路不调 AI**（约束 9 的最可靠保证，且省 token）；
/// 2. **AI 输出经业务规则二次校验**（等级越界/超过证据上限/可信度越界 → 502 整体拒绝）；
/// 3. **防虚构是结构性的**：建议行挂载的证据 id 一律取自 `evidence_scan` 的真实 DB 行，
///    AI 只产文本。`suggested_level = null` 视同证据不足，不落行。
///
/// 外部 HTTP 不进事务（README §6.3）：取数事务与落库事务分开，中间放模型往返。
pub async fn evaluate_ai(
    state: &AppState,
    owner_id: Uuid,
    payload: SuggestRequest,
) -> AppResult<SuggestionData> {
    rules::reject_direct_write("system_level", payload.system_level.is_some())?;
    rules::reject_direct_write("recognized_level", payload.recognized_level.is_some())?;
    rules::reject_direct_write("self_level", payload.self_level.is_some())?;
    rules::reject_direct_write("confidence", payload.confidence.is_some())?;

    // ---- 取数（只读事务）----
    let mut tx = state.db.begin().await?;
    let context = fetch_context_locked(&mut tx, owner_id, payload.project_content_id).await?;
    let content_type = ContentType::parse(&context.content_type)?;
    let scan =
        evidence_scan::scan(&mut tx, owner_id, context.content_id, context.project_id).await?;
    let self_snapshot = latest_self_level(&mut tx, context.project_content_id).await?;
    let recognized_snapshot = latest_recognized_level(&mut tx, context.project_content_id).await?;
    tx.commit().await?;

    let verdict = rules::score_level(scan.signals, content_type);
    let signals_view = EvidenceSignalsView {
        objective_count: scan.signals.objective_count,
        practice_sessions: scan.signals.practice_sessions,
        session_count: scan.signals.session_count,
        active_days: scan.signals.active_days,
        evidence_count: scan.signals.evidence_count,
    };

    // insufficient 短路：不调 AI、不落行、明确返回（任务书约束 9）
    if verdict.level.is_none() {
        return Ok(SuggestionData {
            assessment: None,
            evidence_adequacy: verdict.adequacy,
            signals: signals_view,
            message: Some(
                "证据不足：现有学习记录尚不足以判定掌握等级，请补充学习活动或练习结果后再试"
                    .to_string(),
            ),
        });
    }

    // ---- 调 AI（事务外）----
    let body = PythonMasteryRequest {
        content_title: context.title.clone(),
        content_type: content_type.as_str().to_string(),
        self_level: self_snapshot,
        recognized_level: recognized_snapshot,
        evidence_adequacy: verdict.adequacy.as_str().to_string(),
        objective_count: scan.signals.objective_count,
        practice_sessions: scan.signals.practice_sessions,
        session_count: scan.signals.session_count,
        active_days: scan.signals.active_days,
        evidence_count: scan.signals.evidence_count,
        evidence: scan.evidence_digests(),
    };

    let llm = crate::modules::ai_config::service::load_override(state, owner_id).await?;
    let envelope: PythonMasteryEnvelope = state
        .ai_client
        .post_internal_with_llm("/internal/mastery/suggest", &body, llm.as_ref())
        .await?;
    let data = envelope
        .data
        .ok_or_else(|| AppError::Upstream("ai-service 未返回建议结果".to_string()))?;

    // suggested_level = null 视同证据不足：明确返回，不落行
    let Some(suggested) = data.suggested_level else {
        return Ok(SuggestionData {
            assessment: None,
            evidence_adequacy: verdict.adequacy,
            signals: signals_view,
            message: Some("AI 认为证据不足以判定掌握等级，未生成建议".to_string()),
        });
    };

    // 业务规则二次校验：不过按上游错误（502）整体拒绝，不静默截断
    let level = rules::validate_ai_level(suggested, data.confidence, scan.signals)?;
    let disagreement = rules::disagreement(self_snapshot, Some(level));

    // AI 只产文本；证据 id 一律取自真实 DB 行（任务书约束 8）
    let mut summary = data.evidence_summary;
    if let Some(note) = data
        .data_note
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        summary.push_str(&format!("\n\n数据说明：{note}"));
    }

    let method = ai_method(&data.model);

    // ---- 落库（第二个事务）：只写建议行，不动认定与项目状态 ----
    let mut tx = state.db.begin().await?;
    let row = sqlx::query_as::<_, AssessmentRow>(
        r#"
        INSERT INTO mastery_assessments (
            owner_id, project_content_id, self_level, system_level, recognized_level,
            confidence, disagreement_status, assessment_reason, assessment_method,
            evidence_adequacy, evidence_summary
        ) VALUES ($1, $2, $3, $4, $5, CAST($6 AS NUMERIC), $7, $8, $9, $10, $11)
        RETURNING id, project_content_id, self_level, system_level, recognized_level,
                  confidence::float8 AS confidence, disagreement_status, assessment_reason,
                  assessment_method, evidence_adequacy, evidence_summary,
                  assessed_at, confirmed_at, rejected_at, reject_reason
        "#,
    )
    .bind(owner_id)
    .bind(context.project_content_id)
    .bind(self_snapshot)
    .bind(level)
    .bind(recognized_snapshot)
    .bind(data.confidence)
    .bind(disagreement.map(|d| d.as_str()))
    .bind(&data.rationale)
    .bind(&method)
    .bind(verdict.adequacy.as_str())
    .bind(&summary)
    .fetch_one(&mut *tx)
    .await?;

    link_evidence(&mut tx, row.id, &scan.all_evidence_ids()).await?;
    let mut evidence = load_evidence(&mut *tx, &[row.id]).await?;
    let attached = evidence.remove(&row.id).unwrap_or_default();
    tx.commit().await?;

    Ok(SuggestionData {
        assessment: Some(AssessmentItem::assemble(row, attached)?),
        evidence_adequacy: verdict.adequacy,
        signals: signals_view,
        message: None,
    })
}

/// AI 建议行的 method 标签（ADR-011 D8：`ai:<模型名>`）；DB 列限 80 字符
fn ai_method(model: &str) -> String {
    let mut method = format!("ai:{}", model.trim());
    method.truncate(rules::MAX_METHOD_CHARS);
    method
}
///
/// **不提供「确认成任意值」的入口**——确认的含义是接受系统的结论，允许改值就等于
/// 让用户替系统下结论。已消费（确认过或已拒绝）→ 409。
pub async fn confirm(pool: &PgPool, owner_id: Uuid, id: Uuid) -> AppResult<AssessmentItem> {
    let mut tx = pool.begin().await?;

    let source = fetch(&mut *tx, owner_id, id).await?;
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

    // 条件更新即乐观并发：并发确认/拒绝同一条建议时，后到的那次拿不到行
    let claimed = sqlx::query(
        r#"
        UPDATE mastery_assessments
        SET confirmed_at = now()
        WHERE id = $1 AND owner_id = $2
          AND confirmed_at IS NULL AND rejected_at IS NULL
        "#,
    )
    .bind(id)
    .bind(owner_id)
    .execute(&mut *tx)
    .await?
    .rows_affected();

    if claimed == 0 {
        return Err(AppError::Conflict("该条评价已确认或已拒绝".to_string()));
    }

    let row = sqlx::query_as::<_, AssessmentRow>(
        r#"
        INSERT INTO mastery_assessments (
            owner_id, project_content_id, self_level, system_level, recognized_level,
            confidence, disagreement_status, assessment_reason, assessment_method,
            evidence_adequacy, evidence_summary, confirmed_at
        )
        SELECT owner_id, project_content_id, self_level, system_level, system_level,
               confidence, disagreement_status, assessment_reason, $2,
               evidence_adequacy, evidence_summary, now()
        FROM mastery_assessments
        WHERE id = $1
        RETURNING id, project_content_id, self_level, system_level, recognized_level,
                  confidence::float8 AS confidence, disagreement_status, assessment_reason,
                  assessment_method, evidence_adequacy, evidence_summary,
                  assessed_at, confirmed_at, rejected_at, reject_reason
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

/// 拒绝系统评价建议（ADR-011 D7）：只打消费标记，不改认定、不追加行。
///
/// 「坚持不同等级」不需要专门动作——拒绝后 `recognized_level` 保持用户认定，
/// 分歧由建议行的 `disagreement_status` 永久保留（任务书二.4「保留真实差异」）。
/// 已消费（确认过或已拒绝）→ 409。
pub async fn reject(
    pool: &PgPool,
    owner_id: Uuid,
    id: Uuid,
    payload: RejectRequest,
) -> AppResult<AssessmentItem> {
    let reason = rules::normalize_reason(payload.reason.as_deref())?;

    let mut tx = pool.begin().await?;

    let claimed = sqlx::query(
        r#"
        UPDATE mastery_assessments
        SET rejected_at = now(), reject_reason = $3
        WHERE id = $1 AND owner_id = $2
          AND confirmed_at IS NULL AND rejected_at IS NULL
        "#,
    )
    .bind(id)
    .bind(owner_id)
    .bind(&reason)
    .execute(&mut *tx)
    .await?
    .rows_affected();

    if claimed == 0 {
        return Err(AppError::Conflict("该条评价已确认或已拒绝".to_string()));
    }

    let row = fetch(&mut *tx, owner_id, id).await?;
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
               ma.recognized_level, ma.confidence::float8 AS confidence,
               ma.disagreement_status, ma.assessment_reason,
               ma.assessment_method, ma.evidence_adequacy, ma.evidence_summary,
               ma.assessed_at, ma.confirmed_at, ma.rejected_at, ma.reject_reason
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
    let row = fetch(pool, owner_id, id).await?;

    let mut evidence = load_evidence(pool, &[id]).await?;
    let attached = evidence.remove(&id).unwrap_or_default();

    AssessmentItem::assemble(row, attached)
}

const ROW_COLUMNS: &str = r#"
    id, project_content_id, self_level, system_level, recognized_level,
    confidence::float8 AS confidence, disagreement_status, assessment_reason,
    assessment_method, evidence_adequacy, evidence_summary,
    assessed_at, confirmed_at, rejected_at, reject_reason
"#;

/// 取关联行并锁住；归属通过所属项目判定，越权与不存在同为 404
async fn fetch_context_locked(
    tx: &mut Transaction<'_, Postgres>,
    owner_id: Uuid,
    project_content_id: Uuid,
) -> AppResult<ContextRow> {
    sqlx::query_as::<_, ContextRow>(
        r#"
        SELECT pc.id AS project_content_id, pc.project_id, pc.content_id,
               lc.content_type, lc.title, pc.current_status,
               pc.target_mastery_level, pc.achieved_at
        FROM project_contents pc
        JOIN learning_projects p ON p.id = pc.project_id
        JOIN learning_contents lc ON lc.id = pc.content_id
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

/// 单条评价（不加锁；确认/拒绝流程靠条件更新串行化）
async fn fetch<'e, E>(executor: E, owner_id: Uuid, id: Uuid) -> AppResult<AssessmentRow>
where
    E: Executor<'e, Database = Postgres>,
{
    let sql =
        format!("SELECT {ROW_COLUMNS} FROM mastery_assessments WHERE id = $1 AND owner_id = $2");
    sqlx::query_as::<_, AssessmentRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(owner_id)
        .fetch_optional(executor)
        .await?
        .ok_or_else(|| AppError::NotFound("评价不存在".to_string()))
}

/// 当时自评快照：最近一次自评的等级（建议行携带的是快照，不算自评事件）
async fn latest_self_level(
    tx: &mut Transaction<'_, Postgres>,
    project_content_id: Uuid,
) -> AppResult<Option<i16>> {
    Ok(sqlx::query_scalar::<_, i16>(
        "SELECT self_level FROM mastery_assessments
         WHERE project_content_id = $1 AND self_level IS NOT NULL
         ORDER BY assessed_at DESC, id DESC LIMIT 1",
    )
    .bind(project_content_id)
    .fetch_optional(&mut **tx)
    .await?)
}

/// 当时系统评价快照：最近一次系统产出的等级
async fn latest_system_level(
    tx: &mut Transaction<'_, Postgres>,
    project_content_id: Uuid,
) -> AppResult<Option<i16>> {
    Ok(sqlx::query_scalar::<_, i16>(
        "SELECT system_level FROM mastery_assessments
         WHERE project_content_id = $1 AND system_level IS NOT NULL
         ORDER BY assessed_at DESC, id DESC LIMIT 1",
    )
    .bind(project_content_id)
    .fetch_optional(&mut **tx)
    .await?)
}

/// 当时认定快照：最近一条认定事件（自评行或确认行）的 recognized_level
async fn latest_recognized_level(
    tx: &mut Transaction<'_, Postgres>,
    project_content_id: Uuid,
) -> AppResult<Option<i16>> {
    Ok(sqlx::query_scalar::<_, i16>(
        "SELECT recognized_level FROM mastery_assessments
         WHERE project_content_id = $1 AND recognized_level IS NOT NULL
         ORDER BY assessed_at DESC, id DESC LIMIT 1",
    )
    .bind(project_content_id)
    .fetch_optional(&mut **tx)
    .await?)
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

/// 规则评价的确定性文案：理由（方法/得分/门槛）+ 证据摘要（三类来源计数）。
///
/// 全部由扫描结果拼出，不含任何模型生成内容——规则行的「证据来源」必须可复核。
fn build_rule_notes(
    scan: &evidence_scan::EvidenceScan,
    verdict: rules::SystemVerdict,
    content_type: ContentType,
) -> (String, String) {
    let s = scan.signals;
    let (l3, l2, l1) = rules::thresholds(content_type);
    let reason = format!(
        "规则判定（{}）：客观结果×2({}) + 实做×2({}) + 活动({}) + 活跃天({}) = 得分{}；\
         {} 门槛 L3≥{}/L2≥{}/L1≥{}，判为 L{}；证据充分程度 {}",
        rules::METHOD_SYSTEM_RULE,
        s.objective_count.min(3),
        s.practice_sessions.min(3),
        s.session_count.min(5),
        s.active_days.min(5),
        verdict.score,
        content_type,
        l3,
        l2,
        l1,
        verdict.level.unwrap_or(0),
        verdict.adequacy,
    );

    let summary = format!(
        "客观结果 {} 条、实际学习记录 {} 条、用户自述 {} 条；\
         学习活动 {} 次（实做 {} 次）、活跃 {} 天",
        scan.objective_ids.len(),
        scan.record_ids.len(),
        scan.report_ids.len(),
        s.session_count,
        s.practice_sessions,
        s.active_days,
    );

    (reason, summary)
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
