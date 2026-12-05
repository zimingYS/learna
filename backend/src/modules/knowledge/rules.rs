//! 知识库域的字段校验与树边界。
//!
//! 这里只做纯函数：名称/说明/颜色、节点标题与排序、资料链接协议；
//! 目录树深度与成环检测在 service 内用递归 SQL 完成（需要数据库事实）。

use crate::shared::{AppError, AppResult};

/// 目录树技术保护上限；界面建议 3–5 层，但不在这里拒绝更深的合法结构。
pub const MAX_NODE_DEPTH: i32 = 20;

pub fn ensure_collection_name(value: &str) -> AppResult<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("知识库名称不能为空".to_string()));
    }
    if trimmed.chars().count() > 120 {
        return Err(AppError::Validation(
            "知识库名称长度不能超过 120 个字符".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

pub fn normalize_description(value: Option<String>) -> AppResult<Option<String>> {
    match value {
        None => Ok(None),
        Some(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if trimmed.chars().count() > 2000 {
                return Err(AppError::Validation(
                    "description 长度不能超过 2000 个字符".to_string(),
                ));
            }
            Ok(Some(trimmed.to_string()))
        }
    }
}

pub fn normalize_cover_color(value: Option<String>) -> AppResult<Option<String>> {
    match value {
        None => Ok(None),
        Some(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if trimmed.chars().count() > 20 {
                return Err(AppError::Validation(
                    "cover_color 长度不能超过 20 个字符".to_string(),
                ));
            }
            Ok(Some(trimmed.to_string()))
        }
    }
}

pub fn ensure_node_title(value: &str) -> AppResult<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("节点标题不能为空".to_string()));
    }
    if trimmed.chars().count() > 200 {
        return Err(AppError::Validation(
            "节点标题长度不能超过 200 个字符".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

pub fn ensure_sort_order(value: i32) -> AppResult<i32> {
    if !(0..=100_000).contains(&value) {
        return Err(AppError::Validation(
            "sort_order 必须在 0–100000 之间".to_string(),
        ));
    }
    Ok(value)
}

pub fn ensure_resource_title(value: &str) -> AppResult<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("资料标题不能为空".to_string()));
    }
    if trimmed.chars().count() > 200 {
        return Err(AppError::Validation(
            "资料标题长度不能超过 200 个字符".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

/// 资料链接：仅 http(s)、≤2048；`note` 允许没有链接。
pub fn normalize_resource_url(value: Option<String>) -> AppResult<Option<String>> {
    match value {
        None => Ok(None),
        Some(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if trimmed.chars().count() > 2048 {
                return Err(AppError::Validation(
                    "url 长度不能超过 2048 个字符".to_string(),
                ));
            }
            let lower = trimmed.to_ascii_lowercase();
            let is_http = lower.starts_with("http://") && trimmed.len() > "http://".len();
            let is_https = lower.starts_with("https://") && trimmed.len() > "https://".len();
            if !is_http && !is_https {
                return Err(AppError::Validation(
                    "url 仅支持 http / https 链接".to_string(),
                ));
            }
            Ok(Some(trimmed.to_string()))
        }
    }
}

pub fn ensure_depth_within_limit(depth: i32) -> AppResult<()> {
    if depth > MAX_NODE_DEPTH {
        return Err(AppError::Validation(format!(
            "知识库目录深度不能超过 {MAX_NODE_DEPTH} 层"
        )));
    }
    Ok(())
}

/// `ILIKE` 通配符转义，避免用户输入被当作模式放大。
pub fn escape_like(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}
