use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::config::AiProviderConfig;
use crate::shared::error::ServiceError;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Serialize)]
pub struct ProviderMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct ProviderReply {
    pub content: String,
    pub model: String,
}

pub fn is_configured(config: &AiProviderConfig) -> bool {
    !matches!(config, AiProviderConfig::Unconfigured)
}

/// Ask the configured chat provider for a complete (non-streaming) answer.
///
/// The route layer turns this answer into SSE deltas; the provider itself does
/// not write to the database.
pub async fn complete_chat(
    config: &AiProviderConfig,
    messages: &[ProviderMessage],
    source_count: usize,
) -> Result<ProviderReply, ServiceError> {
    match config {
        AiProviderConfig::Unconfigured => Err(ServiceError::AiNotConfigured),
        AiProviderConfig::Mock => Ok(mock_chat_reply(messages, source_count)),
        AiProviderConfig::OpenAi { .. } => send_chat(config, messages, false).await,
    }
}

/// Ask the provider for a JSON object. Only the OpenAI-compatible provider is
/// expected to answer this call; parse failures are handled by `parse.rs`.
pub async fn complete_json(
    config: &AiProviderConfig,
    messages: &[ProviderMessage],
) -> Result<ProviderReply, ServiceError> {
    match config {
        AiProviderConfig::Unconfigured => Err(ServiceError::AiNotConfigured),
        AiProviderConfig::Mock => Err(ServiceError::AiProviderError(
            "mock provider does not support structured JSON".to_owned(),
        )),
        AiProviderConfig::OpenAi { .. } => send_chat(config, messages, true).await,
    }
}

fn mock_chat_reply(messages: &[ProviderMessage], source_count: usize) -> ProviderReply {
    let user_text = messages
        .iter()
        .rev()
        .find(|message| message.role == "user")
        .map(|message| message.content.as_str())
        .unwrap_or("");
    let excerpt: String = user_text.chars().take(80).collect();

    let mut content = format!("（模拟回答）已收到你的问题：{excerpt}");
    if source_count > 0 {
        content.push_str(&format!(
            "。当前项目上下文共 {source_count} 条来源，以下回答仅依据这些来源 [1]"
        ));
        if source_count > 1 {
            content.push_str("、[2]");
        }
        content.push('。');
    } else {
        content.push_str("。当前项目数据不足，无法判断。");
    }

    ProviderReply {
        content,
        model: "mock/learna-mock".to_owned(),
    }
}

async fn send_chat(
    config: &AiProviderConfig,
    messages: &[ProviderMessage],
    json_mode: bool,
) -> Result<ProviderReply, ServiceError> {
    let AiProviderConfig::OpenAi {
        base_url,
        api_key,
        model,
    } = config
    else {
        return Err(ServiceError::AiNotConfigured);
    };

    let client = reqwest::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .build()
        .map_err(|error| ServiceError::AiProviderError(error.to_string()))?;
    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));

    let mut body = json!({
        "model": model,
        "messages": messages,
        "temperature": if json_mode { 0.0 } else { 0.3 },
        "stream": false,
    });
    if json_mode {
        body["response_format"] = json!({ "type": "json_object" });
    }

    let response = client
        .post(&url)
        .bearer_auth(api_key.expose())
        .json(&body)
        .send()
        .await
        .map_err(|error| ServiceError::AiProviderError(error.to_string()))?;

    let status = response.status();
    if !status.is_success() {
        return Err(ServiceError::AiProviderError(format!(
            "provider returned HTTP {status}"
        )));
    }

    let payload: OpenAiChatResponse = response
        .json()
        .await
        .map_err(|error| ServiceError::AiProviderError(error.to_string()))?;
    let content = payload
        .choices
        .into_iter()
        .next()
        .and_then(|choice| choice.message.content)
        .unwrap_or_default();
    if content.trim().is_empty() {
        return Err(ServiceError::AiProviderError(
            "provider returned an empty response".to_owned(),
        ));
    }

    let used_model = payload
        .model
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| model.clone());

    Ok(ProviderReply {
        content,
        model: format!("openai/{used_model}"),
    })
}

#[derive(Debug, Deserialize)]
struct OpenAiChatResponse {
    model: Option<String>,
    choices: Vec<OpenAiChoice>,
}

#[derive(Debug, Deserialize)]
struct OpenAiChoice {
    message: OpenAiMessage,
}

#[derive(Debug, Deserialize)]
struct OpenAiMessage {
    content: Option<String>,
}
