//! AI-generated project template drafts.
//!
//! Drafts are never persisted: the user reviews them and saves through the
//! normal template API. Generation respects account AI switches and P0
//! redaction, and writes an account-level audit entry without prompt content.

use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::AiProviderConfig;
use crate::modules::privacy;
use crate::modules::templates::{
    TemplateChecklistItem, TemplateGoal, TemplateSnapshot, TemplateStage, TemplateTask,
    validate_snapshot,
};
use crate::shared::error::ServiceError;

use super::p0;
use super::provider::{self, ProviderMessage};

const PROMPT_MAX_CHARS: usize = 1000;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateDraftRequest {
    pub prompt: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateDraftResponse {
    pub name: String,
    pub description: String,
    pub project_type: String,
    pub snapshot: TemplateSnapshot,
    pub model: String,
    pub redactions: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProviderDraft {
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    project_type: Option<String>,
    snapshot: TemplateSnapshot,
}

pub async fn create_template_draft(
    pool: &PgPool,
    config: &AiProviderConfig,
    user_id: Uuid,
    request: TemplateDraftRequest,
) -> Result<TemplateDraftResponse, ServiceError> {
    if !provider::is_configured(config) {
        return Err(ServiceError::AiNotConfigured);
    }
    let external = matches!(config, AiProviderConfig::OpenAi { .. });
    let settings = privacy::get_account_ai_settings(pool, user_id).await?;
    if (external && !settings.allow_external_ai) || (!external && !settings.allow_internal_ai) {
        return Err(ServiceError::forbidden(if external {
            "当前账户已关闭外部 AI 服务"
        } else {
            "当前账户已关闭内部 AI 服务"
        }));
    }

    let prompt = request.prompt.unwrap_or_default();
    let trimmed = prompt.trim();
    let length = trimmed.chars().count();
    if length == 0 || length > PROMPT_MAX_CHARS {
        return Err(ServiceError::validation(
            "prompt",
            format!("prompt 长度需为 1–{PROMPT_MAX_CHARS} 个字符"),
        ));
    }
    let redaction = p0::redact(trimmed);

    let (draft, model) = match config {
        AiProviderConfig::Mock => (mock_draft(), "mock/learna-mock".to_owned()),
        AiProviderConfig::OpenAi { .. } => {
            let messages = vec![
                ProviderMessage {
                    role: "system".to_owned(),
                    content: "你是 Learna 的学习项目规划助手。根据用户目标生成学习项目模板草案，只返回 JSON 对象，字段为 name、description、projectType（exam/skill/short_term/other 之一）、snapshot。snapshot 含 schemaVersion=1、stages、goals、tasks；各对象使用 ref 作为稳定引用，短横线命名；日期用相对项目开始日的 startOffsetDays/dueOffsetDays。结构必须与 Learna 模板快照一致，不生成学习记录、进度或知识库内容。".to_owned(),
                },
                ProviderMessage {
                    role: "user".to_owned(),
                    content: redaction.text.clone(),
                },
            ];
            let reply = provider::complete_json(config, &messages).await?;
            let payload = parse_json_payload::<ProviderDraft>(&reply.content)?;
            (
                TemplateDraftResponse {
                    name: validate_name(&payload.name)?,
                    description: validate_description(&payload.description)?,
                    project_type: validate_project_type(payload.project_type.as_deref())?,
                    snapshot: payload.snapshot,
                    model: reply.model.clone(),
                    redactions: Vec::new(),
                },
                reply.model,
            )
        }
        AiProviderConfig::Unconfigured => return Err(ServiceError::AiNotConfigured),
    };

    let redactions = p0::ordered_categories(&redaction.categories);
    validate_snapshot(&draft.snapshot)?;
    let response = TemplateDraftResponse {
        name: validate_name(&draft.name)?,
        description: validate_description(&draft.description)?,
        project_type: validate_project_type(Some(&draft.project_type))?,
        snapshot: draft.snapshot,
        model,
        redactions,
    };

    privacy::log_audit(
        pool,
        user_id,
        None,
        "ai.template_draft",
        Some("template_draft"),
        None,
        "user",
        serde_json::json!({
            "external": external,
            "model": &response.model,
            "redactions": &response.redactions,
        }),
    )
    .await?;

    Ok(response)
}

fn validate_name(raw: &str) -> Result<String, ServiceError> {
    let value = raw.trim();
    if value.is_empty() || value.chars().count() > 80 {
        return Err(ServiceError::validation("name", "模板名称需为 1–80 个字符"));
    }
    Ok(value.to_owned())
}

fn validate_description(raw: &str) -> Result<String, ServiceError> {
    let value = raw.trim();
    if value.chars().count() > 500 {
        return Err(ServiceError::validation(
            "description",
            "模板描述不能超过 500 个字符",
        ));
    }
    Ok(value.to_owned())
}

fn validate_project_type(raw: Option<&str>) -> Result<String, ServiceError> {
    match raw.unwrap_or("other") {
        "exam" => Ok("exam".to_owned()),
        "skill" => Ok("skill".to_owned()),
        "short_term" => Ok("short_term".to_owned()),
        "other" => Ok("other".to_owned()),
        _ => Err(ServiceError::validation(
            "projectType",
            "projectType 只能是 exam、skill、short_term 或 other",
        )),
    }
}

fn parse_json_payload<T: for<'de> Deserialize<'de>>(raw: &str) -> Result<T, ServiceError> {
    let trimmed = raw.trim();
    let body = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .and_then(|value| value.strip_suffix("```"))
        .map(str::trim)
        .unwrap_or(trimmed);
    serde_json::from_str(body).map_err(|error| {
        ServiceError::AiProviderError(format!("template draft JSON parse failed: {error}"))
    })
}

fn mock_draft() -> TemplateDraftResponse {
    TemplateDraftResponse {
        name: "AI 学习计划草案".to_owned(),
        description: "由 AI 生成的入门学习计划草案，请审核后保存为模板。".to_owned(),
        project_type: "skill".to_owned(),
        model: "mock/learna-mock".to_owned(),
        redactions: Vec::new(),
        snapshot: TemplateSnapshot {
            schema_version: 1,
            stages: vec![TemplateStage {
                reference: "stage-foundation".to_owned(),
                name: "基础阶段".to_owned(),
                description: "建立整体认识与基础能力".to_owned(),
                priority: Some(2),
                start_offset_days: Some(0),
                due_offset_days: Some(7),
                is_required: true,
                weight: 1.0,
                position: Some(0),
            }],
            goals: vec![TemplateGoal {
                reference: "goal-basics".to_owned(),
                stage_ref: Some("stage-foundation".to_owned()),
                parent_ref: None,
                title: "完成基础知识学习".to_owned(),
                description: String::new(),
                criterion_type: "checklist".to_owned(),
                priority: Some(2),
                due_offset_days: Some(7),
                is_required: true,
                weight: 1.0,
                target_value: None,
                unit: None,
                checklist_items: vec![TemplateChecklistItem {
                    title: "阅读核心材料".to_owned(),
                    is_required: true,
                    weight: 1.0,
                }],
            }],
            tasks: vec![TemplateTask {
                reference: "task-read".to_owned(),
                goal_ref: Some("goal-basics".to_owned()),
                title: "阅读入门材料并整理笔记".to_owned(),
                notes: String::new(),
                priority: Some(2),
                estimated_minutes: Some(60),
                buffer_minutes: 10,
                is_required: true,
                weight: 1.0,
                depends_on_refs: Vec::new(),
            }],
        },
    }
}
