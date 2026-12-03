//! AI 对话的字段校验与标题生成（纯函数 + 单测）。

use crate::shared::{AppError, AppResult};

pub const DEFAULT_TITLE: &str = "新对话";
pub const HISTORY_LIMIT: i64 = 20;

pub fn normalize_title(value: Option<&str>) -> AppResult<String> {
    let trimmed = value.map(str::trim).filter(|value| !value.is_empty());
    let Some(title) = trimmed else {
        return Ok(DEFAULT_TITLE.to_string());
    };
    if title.chars().count() > 100 {
        return Err(AppError::Validation(
            "会话标题不能超过 100 字符".to_string(),
        ));
    }
    Ok(title.to_string())
}

pub fn normalize_message(value: &str) -> AppResult<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("消息内容不能为空".to_string()));
    }
    if trimmed.chars().count() > 4000 {
        return Err(AppError::Validation(
            "消息内容不能超过 4000 字符".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

pub fn normalize_reply(value: &str) -> AppResult<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Upstream("AI 未返回有效回复".to_string()));
    }
    if trimmed.chars().count() > 20_000 {
        return Err(AppError::Upstream("AI 回复过长".to_string()));
    }
    Ok(trimmed.to_string())
}

/// 首条消息自动生成会话标题：取第一行前 24 个字符。
pub fn auto_title(content: &str) -> String {
    let first_line = content.lines().next().unwrap_or("").trim();
    let title: String = first_line.chars().take(24).collect();
    if title.is_empty() {
        DEFAULT_TITLE.to_string()
    } else {
        title
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_defaults_and_rejects_overlong() {
        assert_eq!(normalize_title(None).unwrap(), DEFAULT_TITLE);
        assert_eq!(normalize_title(Some("  ")).unwrap(), DEFAULT_TITLE);
        assert_eq!(normalize_title(Some(" 学习计划 ")).unwrap(), "学习计划");
        assert!(normalize_title(Some(&"a".repeat(101))).is_err());
    }

    #[test]
    fn message_rejects_blank_and_overlong() {
        assert!(normalize_message("  ").is_err());
        assert!(normalize_message(&"a".repeat(4001)).is_err());
        assert_eq!(normalize_message(" 你好 ").unwrap(), "你好");
    }

    #[test]
    fn auto_title_uses_first_line_and_caps() {
        assert_eq!(auto_title("帮我安排今天的复习"), "帮我安排今天的复习");
        assert_eq!(auto_title("第一行\n第二行"), "第一行");
        let long = "a".repeat(30);
        assert_eq!(auto_title(&long).chars().count(), 24);
    }
}
