//! 用户 AI 配置的字段校验与脱敏（纯函数 + 单测）。

use crate::shared::{AppError, AppResult};

/// 允许的 provider 取值。底层均走 OpenAI 兼容协议，取值只作展示与预设区分。
pub const PROVIDERS: &[&str] = &["openai_compatible", "deepseek", "openai", "custom"];
pub const DEFAULT_PROVIDER: &str = "openai_compatible";

pub fn normalize_provider(value: Option<&str>) -> AppResult<String> {
    let provider = value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(DEFAULT_PROVIDER);

    if !PROVIDERS.contains(&provider) {
        return Err(AppError::Validation(format!(
            "不支持的 AI 服务商: {provider}"
        )));
    }
    Ok(provider.to_string())
}

pub fn normalize_base_url(value: &str) -> AppResult<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("Base URL 不能为空".to_string()));
    }
    let lower = trimmed.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err(AppError::Validation(
            "Base URL 必须以 http:// 或 https:// 开头".to_string(),
        ));
    }
    if trimmed.chars().count() > 500 {
        return Err(AppError::Validation("Base URL 过长".to_string()));
    }
    // 末尾斜杠会在拼 /chat/completions 时重复
    Ok(trimmed.trim_end_matches('/').to_string())
}

pub fn normalize_model(value: &str) -> AppResult<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("模型名称不能为空".to_string()));
    }
    if trimmed.chars().count() > 120 {
        return Err(AppError::Validation("模型名称过长".to_string()));
    }
    Ok(trimmed.to_string())
}

pub fn normalize_api_key(value: &str) -> AppResult<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("API Key 不能为空".to_string()));
    }
    if trimmed.chars().count() > 512 {
        return Err(AppError::Validation("API Key 过长".to_string()));
    }
    Ok(trimmed.to_string())
}

/// 取密钥末四位用于脱敏展示；不足四位时全部返回。
pub fn last4(api_key: &str) -> String {
    let chars: Vec<char> = api_key.chars().collect();
    let start = chars.len().saturating_sub(4);
    chars[start..].iter().collect()
}

/// 脱敏展示：`••••••abcd`。前端只会拿到这个形式，永远拿不到明文。
pub fn mask(last4: &str) -> String {
    format!("••••••{last4}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_defaults_and_rejects_unknown() {
        assert_eq!(normalize_provider(None).unwrap(), DEFAULT_PROVIDER);
        assert_eq!(normalize_provider(Some(" ")).unwrap(), DEFAULT_PROVIDER);
        assert_eq!(normalize_provider(Some("deepseek")).unwrap(), "deepseek");
        assert!(normalize_provider(Some("anthropic")).is_err());
    }

    #[test]
    fn base_url_requires_scheme_and_trims_slash() {
        assert_eq!(
            normalize_base_url("https://api.deepseek.com/").unwrap(),
            "https://api.deepseek.com"
        );
        assert!(normalize_base_url("api.deepseek.com").is_err());
        assert!(normalize_base_url("   ").is_err());
    }

    #[test]
    fn model_and_key_reject_blank() {
        assert!(normalize_model("  ").is_err());
        assert!(normalize_api_key("  ").is_err());
        assert_eq!(normalize_model(" deepseek-chat ").unwrap(), "deepseek-chat");
    }

    #[test]
    fn last4_and_mask() {
        assert_eq!(last4("sk-1234567890abcd"), "abcd");
        assert_eq!(last4("ab"), "ab");
        assert_eq!(mask("abcd"), "••••••abcd");
    }
}
