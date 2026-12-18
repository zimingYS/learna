use std::collections::BTreeSet;
use std::sync::LazyLock;

use chrono::{Duration, NaiveDate, Utc};
use regex::Regex;
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::AiProviderConfig;
use crate::modules::{attachments, kb, planning, privacy, projects, records, reports, sharing};
use crate::shared::clock::current_learning_date;
use crate::shared::error::ServiceError;
use crate::shared::id::new_id;
use crate::shared::parse::parse_learning_date;

use super::actions;
use super::context::{BuiltContext, ContextExtras, build_context};
use super::model::{
    ChatMessage, ChatRequest, ChatSessionDetail, ChatSessionList, Citation, ParseRecordRequest,
    ParseRecordResponse,
};
use super::p0;
use super::parse;
use super::provider::{self, ProviderMessage};
use super::repo;

const CHAT_RECENT_MESSAGE_LIMIT: i64 = 30;
const CHAT_MESSAGE_MAX_CHARS: usize = 4000;
const PLAN_CONTEXT_DAYS: i64 = 14;
const RECORD_CONTEXT_DAYS: i64 = 30;
const SESSION_TITLE_MAX_CHARS: usize = 60;

static CITATION_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[(\d+)\]").expect("valid citation regex"));

/// Everything the SSE handler needs after the user message has been saved.
pub struct ReportAnalysis {
    pub content: String,
    pub model: String,
    pub citations: Vec<Citation>,
}

pub struct PreparedChat {
    pub session_id: Uuid,
    pub user_message: ChatMessage,
    pub model_messages: Vec<ProviderMessage>,
    pub source_count: usize,
    pub redactions: Vec<String>,
    pub sources: Vec<Citation>,
}

pub async fn list_sessions(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<ChatSessionList, ServiceError> {
    projects::fetch_project_ref(pool, user_id, project_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    Ok(ChatSessionList {
        items: repo::list_sessions(pool, user_id, project_id).await?,
    })
}

pub async fn list_account_sessions(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<ChatSessionList, ServiceError> {
    Ok(ChatSessionList {
        items: repo::list_account_sessions(pool, user_id).await?,
    })
}

pub async fn get_session_detail(
    pool: &PgPool,
    user_id: Uuid,
    session_id: Uuid,
) -> Result<ChatSessionDetail, ServiceError> {
    let session = repo::find_session(pool, user_id, session_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    let messages = repo::list_messages(pool, session_id).await?;
    Ok(ChatSessionDetail { session, messages })
}

pub async fn delete_session(
    pool: &PgPool,
    user_id: Uuid,
    session_id: Uuid,
) -> Result<(), ServiceError> {
    let affected = repo::delete_session(pool, user_id, session_id).await?;
    if affected == 0 {
        return Err(ServiceError::NotFound);
    }
    Ok(())
}

fn make_session_title(raw: &str) -> String {
    let collapsed = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        return "新对话".to_owned();
    }
    let title: String = collapsed.chars().take(SESSION_TITLE_MAX_CHARS).collect();
    if title.is_empty() {
        "新对话".to_owned()
    } else {
        title
    }
}

fn validate_message(raw: Option<String>) -> Result<String, ServiceError> {
    let message = raw.unwrap_or_default();
    let trimmed = message.trim();
    let length = trimmed.chars().count();
    if length == 0 || length > CHAT_MESSAGE_MAX_CHARS {
        return Err(ServiceError::validation(
            "message",
            format!("message 长度需为 1–{CHAT_MESSAGE_MAX_CHARS} 个字符"),
        ));
    }
    Ok(trimmed.to_owned())
}

async fn recent_plan_items(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    today: NaiveDate,
    project_id: Uuid,
) -> Result<Vec<planning::PlanItem>, ServiceError> {
    let mut items = Vec::new();
    let mut date = today - Duration::days(PLAN_CONTEXT_DAYS - 1);
    while date <= today {
        let date_text = date.format("%Y-%m-%d").to_string();
        let plan = planning::get_plan(
            pool,
            user_id,
            timezone,
            Some(date_text.as_str()),
            Some(project_id),
        )
        .await?;
        items.extend(plan.items);
        date += Duration::days(1);
    }
    Ok(items)
}

async fn recent_record_entries(
    pool: &PgPool,
    user_id: Uuid,
    today: NaiveDate,
    project_id: Uuid,
) -> Result<Vec<(NaiveDate, records::ArchiveEntry)>, ServiceError> {
    let mut entries = Vec::new();
    let mut date = today - Duration::days(RECORD_CONTEXT_DAYS - 1);
    while date <= today {
        let date_text = date.format("%Y-%m-%d").to_string();
        let archive = records::get_archive(pool, user_id, &date_text).await?;
        for section in archive.sections {
            if section.project.id != project_id {
                continue;
            }
            for entry in section.entries {
                entries.push((date, entry));
            }
        }
        date += Duration::days(1);
    }
    Ok(entries)
}

fn build_system_prompt(context_prompt: &str) -> String {
    format!(
        "你是 Learna 的学习助手。请只依据下面带编号的来源回答与当前学习项目有关的问题。\n\
引用来源时必须使用 [n] 形式，n 必须是下面存在的来源编号；不要编造来源。\n\
如果来源不足以回答，请明确说明无法判断，不要补充未提供的事实。\n\n{prompt}",
        prompt = context_prompt
    )
}

fn build_account_system_prompt(context_prompt: &str) -> String {
    format!(
        "你是 Learna 的学习助手。下面是当前学习账户内可用于 AI 的项目与目标概况，请只依据这些来源回答跨项目的问题。\n\
引用来源时必须使用 [n] 形式，n 必须是下面存在的来源编号；不要编造来源。\n\
如果来源不足以回答，请明确说明无法判断，不要补充未提供的事实。\n\n{prompt}",
        prompt = context_prompt
    )
}

fn message_mention(message: &str) -> Option<String> {
    let start = message.find('@')?;
    let token: String = message[start + 1..]
        .chars()
        .take_while(|ch| {
            !ch.is_whitespace()
                && !matches!(
                    ch,
                    '，' | '。' | ',' | '?' | '？' | '!' | '！' | ';' | '；' | ':' | '：'
                )
        })
        .collect();
    if token.is_empty() { None } else { Some(token) }
}

/// Account-level conversations only see projects the user has allowed for this
/// AI purpose; P0/P1 without grant are skipped instead of failing the chat.
/// An `@项目名` mention in the message narrows the context to matching projects.
async fn build_account_context(
    pool: &PgPool,
    user_id: Uuid,
    external: bool,
    message: &str,
) -> Result<BuiltContext, ServiceError> {
    let projects = projects::list_projects(pool, user_id, None).await?;
    let mention = message_mention(message).map(|value| value.to_lowercase());
    let mut lines = Vec::new();
    let mut sources: Vec<Citation> = Vec::new();
    let mut index = 0i32;
    for project in projects.iter() {
        if let Some(mention) = mention.as_deref()
            && !project.name.to_lowercase().contains(mention)
        {
            continue;
        }
        if sources.iter().filter(|item| item.kind == "project").count() >= 20 {
            break;
        }
        if !privacy::is_ai_allowed(pool, user_id, project.id, external).await? {
            continue;
        }
        let detail = projects::get_project_detail(pool, user_id, project.id).await?;
        index += 1;
        sources.push(Citation {
            index,
            kind: "project".to_owned(),
            id: project.id,
            label: project.name.clone(),
            href: format!("/projects/{}", project.id),
            version: None,
        });
        lines.push(format!(
            "[{index}] 项目「{}」（类型 {}）",
            project.name, project.project_type
        ));
        for goal in detail.goals.iter().take(10) {
            index += 1;
            sources.push(Citation {
                index,
                kind: "goal".to_owned(),
                id: goal.id,
                label: goal.title.clone(),
                href: format!("/projects/{}#goals", project.id),
                version: None,
            });
            let progress = goal
                .progress
                .percent
                .map(|value| {
                    format!(
                        "{value}%{}",
                        if goal.progress.ai_estimated {
                            "（含 AI 估计）"
                        } else {
                            ""
                        }
                    )
                })
                .unwrap_or_else(|| "未知/待评估".to_owned());
            let due = goal
                .due_date
                .map(|date| date.to_string())
                .unwrap_or_else(|| "未设置".to_owned());
            lines.push(format!(
                "[{index}] 目标「{}」（项目「{}」）：进度 {}，截止 {due}",
                goal.title, project.name, progress
            ));
        }
    }
    if lines.is_empty() {
        lines.push("当前账户暂无可供 AI 使用的学习数据。".to_owned());
    }
    let joined = lines.join("\n");
    let redaction = p0::redact(&joined);
    Ok(BuiltContext {
        sources,
        prompt: redaction.text,
        redactions: redaction.categories,
    })
}

/// Chat for account-level conversations that are not bound to a project.
pub async fn prepare_account_chat(
    pool: &PgPool,
    config: &AiProviderConfig,
    user_id: Uuid,
    timezone: &str,
    request: ChatRequest,
) -> Result<PreparedChat, ServiceError> {
    if !provider::is_configured(config) {
        return Err(ServiceError::AiNotConfigured);
    }
    let external_provider = matches!(config, AiProviderConfig::OpenAi { .. });
    let settings = privacy::get_account_ai_settings(pool, user_id).await?;
    if external_provider && !settings.allow_external_ai {
        return Err(ServiceError::forbidden("当前账户已关闭外部 AI 服务"));
    }
    if !external_provider && !settings.allow_internal_ai {
        return Err(ServiceError::forbidden("当前账户已关闭内部 AI 服务"));
    }

    let ChatRequest {
        session_id: requested_session_id,
        message,
    } = request;
    let message = validate_message(message)?;

    if let Some(session_id) = requested_session_id {
        let session = repo::find_session(pool, user_id, session_id)
            .await?
            .ok_or(ServiceError::NotFound)?;
        if session.project_id.is_some() {
            return Err(ServiceError::NotFound);
        }
    }

    let session_id = requested_session_id.unwrap_or_else(new_id);
    let now = Utc::now();
    let mut transaction = pool.begin().await?;
    if requested_session_id.is_none() {
        let title = make_session_title(&message);
        repo::insert_session_tx(&mut transaction, user_id, None, session_id, &title, now).await?;
    }
    let user_message = repo::insert_message_tx(
        &mut transaction,
        new_id(),
        session_id,
        "user",
        &message,
        &[],
        None,
        now,
    )
    .await?;
    repo::touch_session_tx(&mut transaction, session_id, now).await?;
    transaction.commit().await?;
    if let Err(error) = actions::compact_history(pool, config, session_id).await {
        tracing::warn!(%error, "account chat history compaction skipped");
    }

    let today_text = current_learning_date(timezone, Utc::now())
        .map_err(|error| ServiceError::internal(error.to_string()))?;
    let _today = parse_learning_date(&today_text, "date")?;
    let context = build_account_context(pool, user_id, external_provider, &message).await?;
    let mut categories: Vec<&'static str> = Vec::new();
    p0::merge_categories(&mut categories, &context.redactions);
    let mut system_prompt = build_account_system_prompt(&context.prompt);
    let summary = actions::session_summary(pool, session_id).await?;
    if let Some(summary) = summary {
        let redaction = p0::redact(&summary);
        p0::merge_categories(&mut categories, &redaction.categories);
        system_prompt.push_str("\n\n[更早对话的非事实摘要（仅供理解话题，不得当作事实依据）]\n");
        system_prompt.push_str(&redaction.text);
    }
    let memories: Vec<String> = sqlx::query_scalar(
        "SELECT content FROM ai_memories \
         WHERE user_id = $1 AND project_id IS NULL \
         ORDER BY updated_at DESC, id ASC LIMIT 20",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    if !memories.is_empty() {
        system_prompt.push_str("\n\n[用户偏好记忆（用户显式保存，仅供参考）]\n");
        for memory in memories {
            let redaction = p0::redact(&memory);
            p0::merge_categories(&mut categories, &redaction.categories);
            system_prompt.push_str("- ");
            system_prompt.push_str(&redaction.text);
            system_prompt.push('\n');
        }
    }

    let mut model_messages = Vec::with_capacity(CHAT_RECENT_MESSAGE_LIMIT as usize + 1);
    model_messages.push(ProviderMessage {
        role: "system".to_owned(),
        content: system_prompt,
    });
    let history = repo::recent_messages(pool, session_id, CHAT_RECENT_MESSAGE_LIMIT).await?;
    for history_message in history {
        let redaction = p0::redact(&history_message.content);
        p0::merge_categories(&mut categories, &redaction.categories);
        model_messages.push(ProviderMessage {
            role: history_message.role,
            content: redaction.text,
        });
    }

    let redactions = p0::ordered_categories(&categories);
    let source_count = context.sources.len();
    Ok(PreparedChat {
        session_id,
        user_message,
        model_messages,
        source_count,
        redactions,
        sources: context.sources,
    })
}

pub async fn prepare_chat(
    pool: &PgPool,
    config: &AiProviderConfig,
    user_id: Uuid,
    timezone: &str,
    project_id: Uuid,
    request: ChatRequest,
) -> Result<PreparedChat, ServiceError> {
    let detail = projects::get_project_detail(pool, user_id, project_id).await?;
    if detail.project.ai_excluded {
        return Err(ServiceError::AiExcluded);
    }
    if !provider::is_configured(config) {
        return Err(ServiceError::AiNotConfigured);
    }
    let external_provider = matches!(config, AiProviderConfig::OpenAi { .. });
    privacy::ensure_ai_allowed(pool, user_id, project_id, external_provider).await?;

    let ChatRequest {
        session_id: requested_session_id,
        message,
    } = request;
    let message = validate_message(message)?;

    if let Some(session_id) = requested_session_id {
        repo::find_session_in_project(pool, user_id, project_id, session_id)
            .await?
            .ok_or(ServiceError::NotFound)?;
    }

    let session_id = requested_session_id.unwrap_or_else(new_id);
    let now = Utc::now();
    let mut transaction = pool.begin().await?;
    if requested_session_id.is_none() {
        let title = make_session_title(&message);
        repo::insert_session_tx(
            &mut transaction,
            user_id,
            Some(project_id),
            session_id,
            &title,
            now,
        )
        .await?;
    }
    let user_message = repo::insert_message_tx(
        &mut transaction,
        new_id(),
        session_id,
        "user",
        &message,
        &[],
        None,
        now,
    )
    .await?;
    repo::touch_session_tx(&mut transaction, session_id, now).await?;
    transaction.commit().await?;
    if let Err(error) = actions::compact_history(pool, config, session_id).await {
        tracing::warn!(%error, "chat history compaction skipped");
    }

    let today_text = current_learning_date(timezone, Utc::now())
        .map_err(|error| ServiceError::internal(error.to_string()))?;
    let today = parse_learning_date(&today_text, "date")?;
    let plan_items = recent_plan_items(pool, user_id, timezone, today, project_id).await?;
    let record_entries = recent_record_entries(pool, user_id, today, project_id).await?;
    let documents = kb::service::list_ai_documents(pool, user_id, project_id).await?;
    let reports = reports::service::list_reports(pool, user_id, project_id)
        .await?
        .items;
    let attachment_texts =
        attachments::service::list_ai_attachments(pool, user_id, project_id).await?;
    let shared_entries = sharing::repo::list_ai_shared_entries(pool, user_id, project_id).await?;
    let extras = ContextExtras {
        reports: &reports,
        attachments: &attachment_texts,
        shared_entries: &shared_entries,
    };
    let context = build_context(
        &detail,
        &plan_items,
        &record_entries,
        &documents,
        &extras,
        today,
    );

    let mut categories: Vec<&'static str> = Vec::new();
    p0::merge_categories(&mut categories, &context.redactions);
    let mut system_prompt = build_system_prompt(&context.prompt);
    let summary = actions::session_summary(pool, session_id).await?;
    if let Some(summary) = summary {
        let redaction = p0::redact(&summary);
        p0::merge_categories(&mut categories, &redaction.categories);
        system_prompt.push_str("\n\n[更早对话的非事实摘要（仅供理解话题，不得当作事实依据）]\n");
        system_prompt.push_str(&redaction.text);
    }
    let memories = actions::prompt_memories(pool, user_id, project_id).await?;
    if !memories.is_empty() {
        system_prompt.push_str("\n\n[用户偏好记忆（用户显式保存，仅供参考）]\n");
        for memory in memories {
            let redaction = p0::redact(&memory);
            p0::merge_categories(&mut categories, &redaction.categories);
            system_prompt.push_str("- ");
            system_prompt.push_str(&redaction.text);
            system_prompt.push('\n');
        }
    }

    let mut model_messages = Vec::with_capacity(CHAT_RECENT_MESSAGE_LIMIT as usize + 1);
    model_messages.push(ProviderMessage {
        role: "system".to_owned(),
        content: system_prompt,
    });
    let history = repo::recent_messages(pool, session_id, CHAT_RECENT_MESSAGE_LIMIT).await?;
    for history_message in history {
        let redaction = p0::redact(&history_message.content);
        p0::merge_categories(&mut categories, &redaction.categories);
        model_messages.push(ProviderMessage {
            role: history_message.role,
            content: redaction.text,
        });
    }

    let redactions = p0::ordered_categories(&categories);
    let source_count = context.sources.len();
    Ok(PreparedChat {
        session_id,
        user_message,
        model_messages,
        source_count,
        redactions,
        sources: context.sources,
    })
}

/// Optional AI section for a rule-generated analysis report. Returns `None`
/// when no provider is configured or the project's privacy level disallows AI;
/// the caller then keeps the deterministic report as-is.
pub async fn generate_report_analysis(
    pool: &PgPool,
    config: &AiProviderConfig,
    user_id: Uuid,
    project_id: Uuid,
    report_md: &str,
) -> Result<Option<ReportAnalysis>, ServiceError> {
    if !provider::is_configured(config) {
        return Ok(None);
    }
    let external = matches!(config, AiProviderConfig::OpenAi { .. });
    let detail = projects::get_project_detail(pool, user_id, project_id).await?;
    if detail.project.ai_excluded {
        return Ok(None);
    }
    if !privacy::is_ai_allowed(pool, user_id, project_id, external).await? {
        return Ok(None);
    }

    let mut sources = vec![Citation {
        index: 1,
        kind: "project".to_owned(),
        id: detail.project.id,
        label: detail.project.name.clone(),
        href: format!("/projects/{}", detail.project.id),
        version: None,
    }];
    let mut source_lines = vec![format!("[1] 项目「{}」", detail.project.name)];
    for goal in detail.goals.iter().take(20) {
        let index = sources.len() as i32 + 1;
        sources.push(Citation {
            index,
            kind: "goal".to_owned(),
            id: goal.id,
            label: goal.title.clone(),
            href: format!("/projects/{}#goals", detail.project.id),
            version: None,
        });
        source_lines.push(format!("[{index}] 目标「{}」", goal.title));
    }

    let raw_user = format!(
        "## 规则报告\n{report_md}\n\n## 可用来源\n{}",
        source_lines.join("\n")
    );
    let redaction = p0::redact(&raw_user);
    let messages = vec![
        ProviderMessage {
            role: "system".to_owned(),
            content: "你是 Learna 的学习分析助手。请根据给定的规则报告与编号来源，用中文写一段 Markdown 分析：\
指出值得关注的观察、潜在风险，以及 2–3 条具体可执行的下一步建议。\
只能依据给定的报告与来源，不要编造数据；引用来源时使用 [n] 形式。"
                .to_owned(),
        },
        ProviderMessage {
            role: "user".to_owned(),
            content: redaction.text,
        },
    ];
    let reply = provider::complete_chat(config, &messages, sources.len()).await?;
    let citations = resolve_citations(&reply.content, &sources);
    Ok(Some(ReportAnalysis {
        content: reply.content,
        model: reply.model,
        citations,
    }))
}

pub async fn save_assistant_message(
    pool: &PgPool,
    session_id: Uuid,
    content: &str,
    citations: Vec<Citation>,
    model: &str,
) -> Result<ChatMessage, ServiceError> {
    let now = Utc::now();
    let mut transaction = pool.begin().await?;
    let message = repo::insert_message_tx(
        &mut transaction,
        new_id(),
        session_id,
        "assistant",
        content,
        &citations,
        Some(model),
        now,
    )
    .await?;
    repo::touch_session_tx(&mut transaction, session_id, now).await?;
    transaction.commit().await?;
    Ok(message)
}

/// Keep only citations whose index exists in this request's source list.
pub fn resolve_citations(content: &str, sources: &[Citation]) -> Vec<Citation> {
    let mut indices = BTreeSet::new();
    for captures in CITATION_RE.captures_iter(content) {
        if let Some(value) = captures.get(1)
            && let Ok(index) = value.as_str().parse::<i32>()
        {
            indices.insert(index);
        }
    }

    indices
        .into_iter()
        .filter_map(|index| sources.iter().find(|source| source.index == index).cloned())
        .collect()
}

pub async fn parse_record(
    pool: &PgPool,
    config: &AiProviderConfig,
    user_id: Uuid,
    request: ParseRecordRequest,
) -> Result<ParseRecordResponse, ServiceError> {
    if !provider::is_configured(config) {
        return Err(ServiceError::AiNotConfigured);
    }

    let raw_text = request.text.unwrap_or_default();
    let text = raw_text.trim();
    let length = text.chars().count();
    if length == 0 || length > CHAT_MESSAGE_MAX_CHARS {
        return Err(ServiceError::validation(
            "text",
            format!("text 长度需为 1–{CHAT_MESSAGE_MAX_CHARS} 个字符"),
        ));
    }

    let projects = projects::list_projects(pool, user_id, None)
        .await?
        .into_iter()
        .filter(|project| !project.ai_excluded)
        .map(|project| projects::ProjectRef {
            id: project.id,
            name: project.name,
        })
        .collect::<Vec<_>>();
    let redaction = p0::redact(text);
    let redactions = p0::ordered_categories(&redaction.categories);
    let (candidate, model) = parse::parse_with_provider(config, &redaction.text, &projects).await?;

    Ok(ParseRecordResponse {
        candidate,
        redactions,
        model,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_session_title_from_collapsed_text() {
        assert_eq!(
            make_session_title("  第一行\n\n第二行\t第三行  "),
            "第一行 第二行 第三行"
        );
        assert_eq!(make_session_title("   "), "新对话");
        assert_eq!(make_session_title(&"字".repeat(80)).chars().count(), 60);
    }

    #[test]
    fn resolves_only_citations_present_in_sources() {
        let first_id = Uuid::now_v7();
        let second_id = Uuid::now_v7();
        let sources = vec![
            Citation {
                index: 1,
                kind: "project".to_owned(),
                id: first_id,
                label: "数学".to_owned(),
                href: "/projects/x".to_owned(),
                version: None,
            },
            Citation {
                index: 2,
                kind: "goal".to_owned(),
                id: second_id,
                label: "目标".to_owned(),
                href: "/projects/x#goals".to_owned(),
                version: None,
            },
        ];

        let resolved = resolve_citations("看 [2] 和 [1]，忽略 [99] 与 [0]", &sources);
        assert_eq!(
            resolved
                .iter()
                .map(|source| source.index)
                .collect::<Vec<_>>(),
            vec![1, 2]
        );
    }

    #[test]
    fn empty_answer_has_no_citations() {
        assert!(resolve_citations("没有引用", &[]).is_empty());
    }
}
