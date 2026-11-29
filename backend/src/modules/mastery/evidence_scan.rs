//! M06 证据扫描：从真实学习记录汇总判定信号（ADR-011 D1/D2）。
//!
//! 三类来源按可信度区分（任务书二.2）：
//! - `objective_result`：`test_result` 证据——最强，但现阶段录入仍是用户行为；
//! - `learning_record`：活动信号（practiced/covered）+ 挂在活动上的证据——中；
//! - `self_report`：独立证据（`session_id IS NULL` 的 note/link）——最弱。
//!
//! **适配边界（M07/M08 完成后接入，明确标记）**：
//! - [`objective_results`] 是 M08 接入点：现阶段 `test_result` 证据在主路径汇总，
//!   M08 的练习判分/正确率接入后在该函数并入，评分公式不改（只消费 `objective_count`）；
//! - [`review_signals`] 是 M07 接入点：现阶段返回空集。**即使接入也只作正向证据**——
//!   未复习不等于遗忘，不得因「未复习」产生负项（任务书约束 6）。
//!
//! **证据归属范围（任务书约束 4，项目间评价独立）**：活动须满足
//! `primary_project_id = 本项目 OR NULL`（NULL = 未归属活动，按内容关联计入）；
//! 其他项目的活动一律排除。独立证据取挂在本 `project_content` 历史评价上的行。

use sqlx::{PgConnection, Row};
use uuid::Uuid;

use crate::modules::mastery::dto::PythonEvidenceDigest;
use crate::modules::mastery::rules::EvidenceSignals;
use crate::shared::AppResult;

/// 扫描结果：判定信号 + 三类证据 id（供建议行挂载，一律取自真实 DB 行）
#[derive(Debug, Default)]
pub struct EvidenceScan {
    pub signals: EvidenceSignals,
    /// `test_result` 证据 id（objective_result）
    pub objective_ids: Vec<Uuid>,
    /// 挂在范围内活动上的 note/link 证据 id（learning_record）
    pub record_ids: Vec<Uuid>,
    /// 独立 note/link 证据 id（self_report）
    pub report_ids: Vec<Uuid>,
    /// 三类证据的摘要（供 AI 提示词引用；id 不外送，防伪造引用）
    pub digests: Vec<PythonEvidenceDigest>,
}

impl EvidenceScan {
    /// 全部证据 id（去重、稳定顺序：客观 → 记录 → 自述），供 `mastery_assessment_evidence` 挂载
    pub fn all_evidence_ids(&self) -> Vec<Uuid> {
        let mut ids: Vec<Uuid> = Vec::new();
        for id in self
            .objective_ids
            .iter()
            .chain(self.record_ids.iter())
            .chain(self.report_ids.iter())
        {
            push_unique(&mut ids, *id);
        }
        ids
    }

    /// 送给 AI 的证据摘要列表
    pub fn evidence_digests(&self) -> Vec<PythonEvidenceDigest> {
        self.digests.clone()
    }
}

/// 汇总某个「项目中的内容」的全部证据信号。
///
/// `content_id` 走 `session_contents` 找活动；`project_id` 用于过滤活动归属。
/// 接 `&mut PgConnection`：既可在事务里调（`&mut *tx` 解引用强转），也可用池连接。
pub async fn scan(
    conn: &mut PgConnection,
    owner_id: Uuid,
    content_id: Uuid,
    project_id: Uuid,
) -> AppResult<EvidenceScan> {
    // 范围内活动：与本内容关联，且 primary_project_id = 本项目 OR NULL，排除软删
    let session_rows = sqlx::query(
        r#"
        SELECT DISTINCT s.id, s.started_at::date::text AS active_day,
               sc.contribution_type
        FROM learning_sessions s
        JOIN session_contents sc ON sc.session_id = s.id
        WHERE s.owner_id = $1
          AND sc.content_id = $2
          AND s.deleted_at IS NULL
          AND (s.primary_project_id = $3 OR s.primary_project_id IS NULL)
        "#,
    )
    .bind(owner_id)
    .bind(content_id)
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await?;

    let mut session_ids: Vec<Uuid> = Vec::new();
    let mut practiced: Vec<Uuid> = Vec::new();
    let mut days: Vec<String> = Vec::new();

    for row in &session_rows {
        let session_id: Uuid = row.get("id");
        push_unique(&mut session_ids, session_id);

        let day: String = row.get("active_day");
        push_unique(&mut days, day);

        let contribution: String = row.get("contribution_type");
        if contribution == "practiced" {
            push_unique(&mut practiced, session_id);
        }
    }

    let mut objective_ids: Vec<Uuid> = Vec::new();
    let mut record_ids: Vec<Uuid> = Vec::new();
    let mut digests: Vec<PythonEvidenceDigest> = Vec::new();

    // 活动上的证据：test_result → 客观；note/link → 实际学习记录
    if !session_ids.is_empty() {
        let rows = sqlx::query(
            "SELECT id, evidence_type, title, description FROM learning_evidence
             WHERE owner_id = $1 AND session_id = ANY($2)",
        )
        .bind(owner_id)
        .bind(&session_ids)
        .fetch_all(&mut *conn)
        .await?;
        for row in rows {
            let id: Uuid = row.get("id");
            let kind: String = row.get("evidence_type");
            if kind == "test_result" {
                push_unique(&mut objective_ids, id);
            } else {
                push_unique(&mut record_ids, id);
            }
            digests.push(digest_of(&row, &kind));
        }
    }

    // 独立证据：挂在本 project_content 历史评价上、不属于任何活动的证据
    let report_rows = sqlx::query(
        r#"
        SELECT DISTINCT e.id, e.evidence_type, e.title, e.description
        FROM mastery_assessment_evidence mae
        JOIN mastery_assessments ma ON ma.id = mae.assessment_id
        JOIN learning_evidence e ON e.id = mae.evidence_id
        WHERE ma.project_content_id = (
                SELECT id FROM project_contents
                WHERE project_id = $1 AND content_id = $2
            )
          AND e.owner_id = $3
          AND e.session_id IS NULL
        "#,
    )
    .bind(project_id)
    .bind(content_id)
    .bind(owner_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut report_ids: Vec<Uuid> = Vec::new();
    for row in report_rows {
        let id: Uuid = row.get("id");
        let kind: String = row.get("evidence_type");
        // 独立的 test_result 同样是客观结果（D1 按来源可信度归类，不按是否挂活动）
        if kind == "test_result" {
            push_unique(&mut objective_ids, id);
        } else {
            push_unique(&mut report_ids, id);
        }
        digests.push(digest_of(&row, &kind));
    }

    // M08 接入点：客观结果补口（现阶段返回空集）
    for id in objective_results(conn, owner_id, content_id, project_id).await? {
        push_unique(&mut objective_ids, id);
    }
    // M07 接入点：复习信号（现阶段空集）。接入后作**正向**学习记录证据——
    // 未复习不等于遗忘，绝不因缺席复习产生负项
    for id in review_signals().await {
        push_unique(&mut record_ids, id);
    }

    let evidence_count = (objective_ids.len() + record_ids.len() + report_ids.len()) as i64;

    Ok(EvidenceScan {
        signals: EvidenceSignals {
            objective_count: objective_ids.len() as i64,
            practice_sessions: practiced.len() as i64,
            session_count: session_ids.len() as i64,
            active_days: days.len() as i64,
            evidence_count,
        },
        objective_ids,
        record_ids,
        report_ids,
        digests,
    })
}

/// M08 接入点：客观练习结果。
///
/// 现阶段 `test_result` 证据已在 scan 主路径按活动/独立两条路汇总，本函数返回空集；
/// M08 的练习判分/正确率落地后在此并入系统判分结果，**评分公式不改**。
async fn objective_results(
    conn: &mut PgConnection,
    owner_id: Uuid,
    content_id: Uuid,
    project_id: Uuid,
) -> AppResult<Vec<Uuid>> {
    let _ = (conn, owner_id, content_id, project_id);
    Ok(Vec::new())
}

/// M07 接入点：复习反馈信号（现阶段恒为空集）。
///
/// 即使接入也**只允许作为正向证据**：不得因「未复习」产生负项（任务书约束 6——
/// 未复习不等于遗忘，不得自动扣减掌握等级）。
async fn review_signals() -> Vec<Uuid> {
    Vec::new()
}

fn push_unique<T: PartialEq>(items: &mut Vec<T>, item: T) {
    if !items.contains(&item) {
        items.push(item);
    }
}

fn digest_of(row: &sqlx::postgres::PgRow, kind: &str) -> PythonEvidenceDigest {
    PythonEvidenceDigest {
        evidence_type: kind.to_string(),
        title: row.get("title"),
        description: row.get("description"),
    }
}
