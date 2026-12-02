//! 实践成果写入规则：枚举解析、URL 形态、链接与技能点关联校验。
//!
//! 全部是纯函数；只校验形态，不做 URL 可达性检测（ADR-014 D-65）。

use std::collections::HashSet;

use uuid::Uuid;

use super::dto::{ArtifactContentInput, ArtifactLinkInput};
use crate::shared::enums::{ArtifactLinkType, ArtifactType, Contribution};
use crate::shared::{AppError, AppResult};

pub const MAX_LINKS: usize = 20;
pub const MAX_CONTENTS: usize = 100;
pub const MAX_TITLE_CHARS: usize = 200;
pub const MAX_DESCRIPTION_CHARS: usize = 5000;
pub const MAX_URL_CHARS: usize = 2048;
pub const MAX_LINK_TITLE_CHARS: usize = 200;
pub const MAX_KEYWORD_CHARS: usize = 100;

/// 规范化后的链接。
#[derive(Debug, Clone, PartialEq)]
pub struct NormalizedLink {
    pub link_type: ArtifactLinkType,
    pub url: String,
    pub title: Option<String>,
}

/// 规范化后的技能点关联。
#[derive(Debug, Clone, PartialEq)]
pub struct NormalizedContent {
    pub content_id: Uuid,
    pub contribution: Contribution,
}

pub fn parse_artifact_type(value: &str) -> AppResult<ArtifactType> {
    ArtifactType::parse(value.trim())
        .map_err(|_| AppError::Validation(format!("未知成果类型: {}", value.trim())))
}

pub fn parse_link_type(value: &str) -> AppResult<ArtifactLinkType> {
    ArtifactLinkType::parse(value.trim())
        .map_err(|_| AppError::Validation(format!("未知链接类型: {}", value.trim())))
}

pub fn normalize_title(value: &str) -> AppResult<String> {
    let title = value.trim();
    let chars = title.chars().count();
    if chars == 0 {
        return Err(AppError::Validation("成果标题不能为空".to_string()));
    }
    if chars > MAX_TITLE_CHARS {
        return Err(AppError::Validation(format!(
            "成果标题不能超过 {MAX_TITLE_CHARS} 字"
        )));
    }
    Ok(title.to_string())
}

pub fn normalize_description(value: Option<&str>) -> AppResult<Option<String>> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let text = raw.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if text.chars().count() > MAX_DESCRIPTION_CHARS {
        return Err(AppError::Validation(format!(
            "成果说明不能超过 {MAX_DESCRIPTION_CHARS} 字"
        )));
    }
    Ok(Some(text.to_string()))
}

/// 校验链接形态并规范化。
pub fn normalize_links(links: &[ArtifactLinkInput]) -> AppResult<Vec<NormalizedLink>> {
    // Phase 2 起允许无外链的附件类成果；附件可在创建后上传（ADR-025 D-139）。
    if links.len() > MAX_LINKS {
        return Err(AppError::Validation(format!(
            "链接数量不能超过 {MAX_LINKS} 条"
        )));
    }

    links
        .iter()
        .map(|input| {
            let link_type = parse_link_type(&input.link_type)?;
            let url = normalize_url(&input.url)?;
            let title = match input.title.as_deref() {
                Some(raw) => {
                    let text = raw.trim();
                    if text.is_empty() {
                        None
                    } else if text.chars().count() > MAX_LINK_TITLE_CHARS {
                        return Err(AppError::Validation(format!(
                            "链接标题不能超过 {MAX_LINK_TITLE_CHARS} 字"
                        )));
                    } else {
                        Some(text.to_string())
                    }
                }
                None => None,
            };
            Ok(NormalizedLink {
                link_type,
                url,
                title,
            })
        })
        .collect()
}

/// 规范化技能点关联；重复 content_id 直接 422。
pub fn normalize_contents(items: &[ArtifactContentInput]) -> AppResult<Vec<NormalizedContent>> {
    if items.len() > MAX_CONTENTS {
        return Err(AppError::Validation(format!(
            "技能点关联不能超过 {MAX_CONTENTS} 个"
        )));
    }

    let mut seen = HashSet::with_capacity(items.len());
    let mut normalized = Vec::with_capacity(items.len());
    for item in items {
        if !seen.insert(item.content_id) {
            return Err(AppError::Validation("技能点关联不能重复".to_string()));
        }
        let contribution = Contribution::parse(item.contribution.trim()).map_err(|_| {
            AppError::Validation("贡献程度只能是 primary 或 supporting".to_string())
        })?;
        normalized.push(NormalizedContent {
            content_id: item.content_id,
            contribution,
        });
    }
    Ok(normalized)
}

pub fn normalize_keyword(value: Option<&str>) -> AppResult<Option<String>> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let keyword = raw.trim();
    if keyword.is_empty() {
        return Ok(None);
    }
    if keyword.chars().count() > MAX_KEYWORD_CHARS {
        return Err(AppError::Validation(format!(
            "关键词不能超过 {MAX_KEYWORD_CHARS} 字"
        )));
    }
    Ok(Some(keyword.to_string()))
}

/// 只接受 http/https；不校验可达性，不允许空白。
pub fn normalize_url(value: &str) -> AppResult<String> {
    let url = value.trim();
    if url.is_empty() || url.chars().count() > MAX_URL_CHARS {
        return Err(AppError::Validation(format!(
            "链接长度必须在 1–{MAX_URL_CHARS} 之间"
        )));
    }
    if url.chars().any(char::is_whitespace) {
        return Err(AppError::Validation("链接不能包含空白字符".to_string()));
    }

    let lower = url.to_ascii_lowercase();
    let rest = if let Some(rest) = lower.strip_prefix("https://") {
        rest
    } else if let Some(rest) = lower.strip_prefix("http://") {
        rest
    } else {
        return Err(AppError::Validation(
            "链接必须以 http:// 或 https:// 开头".to_string(),
        ));
    };

    let host = rest.split('/').next().unwrap_or("");
    if host.is_empty() || host.starts_with('/') {
        return Err(AppError::Validation("链接必须包含有效 host".to_string()));
    }

    Ok(url.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(link_type: &str, url: &str) -> ArtifactLinkInput {
        ArtifactLinkInput {
            link_type: link_type.to_string(),
            url: url.to_string(),
            title: None,
        }
    }

    #[test]
    fn accepts_http_and_https() {
        assert!(normalize_url("https://github.com/demo/repo").is_ok());
        assert!(normalize_url("http://example.com/demo").is_ok());
    }

    #[test]
    fn rejects_non_http_schemes() {
        assert!(normalize_url("git@github.com:demo/repo.git").is_err());
        assert!(normalize_url("ssh://github.com/demo/repo").is_err());
        assert!(normalize_url("javascript:alert(1)").is_err());
        assert!(normalize_url("ftp://example.com/a").is_err());
    }

    #[test]
    fn rejects_empty_host_and_whitespace() {
        assert!(normalize_url("https://").is_err());
        assert!(normalize_url("https:///path").is_err());
        assert!(normalize_url("https://example.com/a b").is_err());
    }

    #[test]
    fn link_count_must_be_between_one_and_twenty() {
        assert!(normalize_links(&[]).is_err());
        let links: Vec<ArtifactLinkInput> = (0..21)
            .map(|index| link("other", &format!("https://example.com/{index}")))
            .collect();
        assert!(normalize_links(&links).is_err());
    }

    #[test]
    fn duplicate_content_is_rejected() {
        let id = Uuid::nil();
        let items = vec![
            ArtifactContentInput {
                content_id: id,
                contribution: "primary".to_string(),
            },
            ArtifactContentInput {
                content_id: id,
                contribution: "supporting".to_string(),
            },
        ];
        assert!(normalize_contents(&items).is_err());
    }

    #[test]
    fn contribution_must_be_known_value() {
        let items = vec![ArtifactContentInput {
            content_id: Uuid::nil(),
            contribution: "owner".to_string(),
        }];
        assert!(normalize_contents(&items).is_err());
    }

    #[test]
    fn title_and_description_bounds() {
        assert!(normalize_title("  ").is_err());
        assert!(normalize_title("合法标题").is_ok());
        assert!(normalize_description(Some("   ")).unwrap().is_none());
        assert!(normalize_description(Some(&"x".repeat(5001))).is_err());
    }
}
