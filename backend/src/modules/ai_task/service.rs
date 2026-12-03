//! AI 分析编排：校验 → 取数 → 调 ai-service → 二次确认 → 返回。
//!
//! 两条结构性约束：
//! 1. 外部 HTTP **不进事务**（README §6.3）——一次模型往返可能几十秒，长事务会持锁；
//! 2. 本模块**不写任何业务表**。ERD 没有 AI 分析结果表，M12 §10 明令不为将来建空表，
//!    因此「AI 结论未经确认改动学习数据」在结构上就不可能发生，无需靠纪律保证。

use chrono::{Duration, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::modules::ai_task::dto::{
    AiStatusData, AnalysisData, AnalyzeRequest, ContextSummary, LearningContext,
    PythonAnalysisData, PythonAnalyzeRequest, PythonEnvelope, PythonStatusData,
};
use crate::modules::ai_task::{context, rules};
use crate::shared::{AppError, AppResult};

pub async fn analyze(
    state: &AppState,
    owner_id: Uuid,
    payload: AnalyzeRequest,
) -> AppResult<AnalysisData> {
    let analysis_type = rules::parse_analysis_type(&payload.analysis_type)?;
    let period_days = rules::resolve_period_days(payload.period_days)?;
    let focus = rules::normalize_focus(payload.focus.as_deref());

    // 项目归属先于取数：越权与不存在同为 404，不给探测留口子
    if let Some(project_id) = payload.project_id {
        ensure_project_owned(&state.db, owner_id, project_id).await?;
    }

    let since = Utc::now() - Duration::days(i64::from(period_days));
    let collected = context::collect(&state.db, owner_id, since, payload.project_id).await?;

    rules::ensure_has_data(
        collected.session_count,
        collected.contents.len(),
        collected.evidence.len(),
        collected.tasks.len(),
    )?;

    let summary = ContextSummary {
        period_days,
        project_id: payload.project_id,
        session_count: collected.session_count,
        total_minutes: collected.total_minutes,
        content_count: collected.contents.len() as i64,
        evidence_count: collected.evidence.len() as i64,
        task_count: collected.tasks.len() as i64,
        truncated: collected.truncated,
    };

    let body = PythonAnalyzeRequest {
        analysis_type: analysis_type.as_str(),
        period_days,
        focus,
        context: LearningContext {
            period_days,
            total_minutes: collected.total_minutes,
            session_count: collected.session_count,
            sessions: collected.sessions,
            contents: collected.contents,
            evidence: collected.evidence,
            tasks: collected.tasks,
            project: collected.project,
        },
    };

    // 用户级配置优先；未配置则回退到 ai-service 全局配置（llm=None）
    let llm = crate::modules::ai_config::service::load_override(state, owner_id).await?;
    let envelope: PythonEnvelope<PythonAnalysisData> = state
        .ai_client
        .post_internal_with_llm("/internal/learning/analyze", &body, llm.as_ref())
        .await?;

    let data = envelope
        .data
        .ok_or_else(|| AppError::Upstream("ai-service 未返回分析结果".to_string()))?;

    // 第二道闸：Python 已做严格结构校验，这里再确认回显类型与请求一致，
    // 防止端点错配时用户拿到另一类分析却以为是本次请求的结果
    if data.analysis_type != analysis_type.as_str() {
        return Err(AppError::Upstream(format!(
            "ai-service 返回的分析类型 {} 与请求 {} 不一致",
            data.analysis_type,
            analysis_type.as_str()
        )));
    }

    Ok(AnalysisData {
        analysis_type,
        headline: data.headline,
        findings: data.findings,
        problems: data.problems,
        suggestions: data.suggestions,
        data_note: data.data_note,
        model: data.model,
        generated_at: Utc::now(),
        context: summary,
    })
}

/// AI 能力状态。
///
/// 这里刻意**不返回 Err**：状态查询是给前端做降级提示用的，若它自己也 502，
/// 前端就只能显示一个通用错误，无法告诉用户「是模型没配」还是「服务挂了」。
pub async fn status(state: &AppState, owner_id: Uuid) -> AiStatusData {
    // 用户级配置优先；未配置则用 ai-service 全局配置判断可用性
    let llm = match crate::modules::ai_config::service::load_override(state, owner_id).await {
        Ok(value) => value,
        Err(error) => {
            tracing::warn!(error = %error, "load user ai config failed");
            return AiStatusData {
                available: false,
                model: None,
                reason: Some("AI 配置不可用，请在设置中重新保存密钥".to_string()),
            };
        }
    };

    let result = state
        .ai_client
        .get_internal_with_llm::<PythonEnvelope<PythonStatusData>>("/internal/status", llm.as_ref())
        .await;

    match result {
        Ok(envelope) => match envelope.data {
            Some(data) => AiStatusData {
                available: data.llm_configured,
                model: data.model,
                reason: if data.llm_configured {
                    None
                } else {
                    Some(
                        "模型未配置：请在服务器端启用 AI 模型服务，核心学习功能不受影响"
                            .to_string(),
                    )
                },
            },
            None => AiStatusData {
                available: false,
                model: None,
                reason: Some("ai-service 未返回状态数据".to_string()),
            },
        },
        Err(error) => {
            tracing::warn!(error = %error, "ai-service status unavailable");
            AiStatusData {
                available: false,
                model: None,
                reason: Some("AI 服务当前不可用，学习记录等功能不受影响".to_string()),
            }
        }
    }
}

async fn ensure_project_owned(db: &PgPool, owner_id: Uuid, project_id: Uuid) -> AppResult<()> {
    let found = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM learning_projects WHERE id = $1 AND owner_id = $2",
    )
    .bind(project_id)
    .bind(owner_id)
    .fetch_one(db)
    .await?;

    if found == 0 {
        return Err(AppError::NotFound("项目不存在".to_string()));
    }

    Ok(())
}
