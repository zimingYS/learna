use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;
use serde::Deserialize;
use uuid::Uuid;

use crate::config::AiProviderConfig;
use crate::modules::projects::ProjectRef;
use crate::shared::error::ServiceError;

use super::model::{ParseCandidate, ParseEntry};
use super::provider::{self, ProviderMessage};

const PARSE_INSTRUCTIONS: &str = r#"你是 Learna 的学习记录解析器。请从用户的学习描述中提取结构化候选，按以下要求输出：
- 只输出一个 JSON 对象，不要输出 Markdown 代码块、解释或额外文字。
- JSON 结构必须是：{"totalMinutes": number|null, "entries":[{"projectId": string, "projectName": string, "content": string, "minutes": number|null}], "warnings":[string]}
- entries 中每一条只能使用下方“当前可用项目”列表里的 projectId；禁止编造项目、任务、日期或时长。
- totalMinutes 和每条 minutes 只能是正整数或 null；没有明确时长时写 null，并在 warnings 中提示用户补全。
- content 只描述用户实际说到的学习内容，不要添加没说过的事实。
- 列表里的 projectId 是 UUID，不能改写或截断。"#;

static MINUTES_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d{1,4})\s*(?:分钟|分|min|mins)").expect("valid minutes regex"));
static HOURS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d{1,3}(?:\.\d+)?)\s*(?:个)?小时").expect("valid hours regex"));

fn clipped(value: &str, limit: usize) -> String {
    if value.chars().count() <= limit {
        return value.to_owned();
    }
    let head: String = value.chars().take(limit).collect();
    format!("{head}…")
}

fn parse_messages(
    text: &str,
    projects: &[ProjectRef],
) -> Result<Vec<ProviderMessage>, ServiceError> {
    let project_list: Vec<_> = projects
        .iter()
        .map(|project| {
            serde_json::json!({
                "projectId": project.id,
                "projectName": project.name,
            })
        })
        .collect();
    let project_list = serde_json::to_string(&project_list)
        .map_err(|error| ServiceError::internal(error.to_string()))?;

    let system_content =
        format!("{PARSE_INSTRUCTIONS}\n\n当前可用项目（projectId 只能取以下值）：\n{project_list}");

    Ok(vec![
        ProviderMessage {
            role: "system".to_owned(),
            content: system_content,
        },
        ProviderMessage {
            role: "user".to_owned(),
            content: text.to_owned(),
        },
    ])
}

fn extract_json(raw: &str) -> &str {
    let trimmed = raw.trim();
    let without_fence = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .unwrap_or(trimmed);
    let without_fence = without_fence
        .strip_suffix("```")
        .unwrap_or(without_fence)
        .trim();

    match (without_fence.find('{'), without_fence.rfind('}')) {
        (Some(start), Some(end)) if start <= end => &without_fence[start..=end],
        _ => without_fence,
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCandidate {
    total_minutes: Option<i32>,
    entries: Option<Vec<RawEntry>>,
    warnings: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawEntry {
    project_id: Option<String>,
    project_name: Option<String>,
    content: Option<String>,
    minutes: Option<i32>,
}

fn validate_candidate(raw_json: &str, projects: &[ProjectRef]) -> Result<ParseCandidate, String> {
    let raw: RawCandidate =
        serde_json::from_str(extract_json(raw_json)).map_err(|error| error.to_string())?;

    if raw.total_minutes.is_some_and(|minutes| minutes < 0) {
        return Err("totalMinutes must be non-negative".to_owned());
    }

    let raw_entries = raw
        .entries
        .ok_or_else(|| "entries must be an array".to_owned())?;
    let warnings = raw.warnings.unwrap_or_default();
    let by_id: HashMap<Uuid, &ProjectRef> = projects
        .iter()
        .map(|project| (project.id, project))
        .collect();
    let mut entries = Vec::new();
    let mut warnings = warnings;

    for raw_entry in raw_entries {
        let project = raw_entry
            .project_id
            .as_deref()
            .and_then(|raw_id| Uuid::parse_str(raw_id.trim()).ok())
            .and_then(|id| by_id.get(&id).copied());

        let Some(project) = project else {
            let name = raw_entry
                .project_name
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(|name| clipped(name, 40))
                .unwrap_or_else(|| "未命名项目".to_owned());
            warnings.push(format!("已丢弃未知项目条目：{name}"));
            continue;
        };

        let content = raw_entry
            .content
            .as_deref()
            .map(str::trim)
            .filter(|content| !content.is_empty())
            .map(str::to_owned);
        let Some(content) = content else {
            warnings.push(format!(
                "已丢弃内容为空的条目：{}",
                clipped(&project.name, 40)
            ));
            continue;
        };

        let minutes = match raw_entry.minutes {
            Some(minutes) if minutes > 0 => Some(minutes),
            Some(_) => {
                warnings.push(format!("条目「{}」时长无效，已留空", clipped(&content, 40)));
                None
            }
            None => None,
        };

        entries.push(ParseEntry {
            project_id: project.id,
            project_name: project.name.clone(),
            content,
            minutes,
        });
    }

    Ok(ParseCandidate {
        total_minutes: raw.total_minutes,
        entries,
        warnings,
    })
}

fn minutes_in_segment(segment: &str) -> Option<i32> {
    if let Some(captures) = MINUTES_RE.captures(segment) {
        return captures
            .get(1)
            .and_then(|value| value.as_str().parse::<i32>().ok());
    }
    if let Some(captures) = HOURS_RE.captures(segment) {
        return captures
            .get(1)
            .and_then(|value| value.as_str().parse::<f64>().ok())
            .map(|hours| (hours * 60.0).round() as i32);
    }
    None
}

fn mock_parse_json(text: &str, projects: &[ProjectRef]) -> String {
    let mut entries = Vec::new();
    let mut warnings = Vec::new();
    let mut total: Option<i32> = Some(0);

    for segment in text.split(['，', ',', '。', '；', ';', '\n']) {
        let segment = segment.trim();
        if segment.is_empty() {
            continue;
        }

        let Some(project) = projects
            .iter()
            .filter(|project| segment.contains(&project.name))
            .max_by_key(|project| project.name.chars().count())
        else {
            continue;
        };

        let minutes = minutes_in_segment(segment);
        if let Some(minutes) = minutes {
            total = total.map(|value| value + minutes);
        } else {
            total = None;
        }

        let minutes_match = MINUTES_RE.find(segment);
        let hours_match = HOURS_RE.find(segment);
        let mut content = segment.replace(&project.name, "");
        if let Some(found) = minutes_match {
            content = content.replace(found.as_str(), "");
        }
        if let Some(found) = hours_match {
            content = content.replace(found.as_str(), "");
        }
        let content = content
            .trim_matches(|character: char| {
                character.is_whitespace()
                    || matches!(character, '：' | ':' | '，' | ',' | '。' | '；' | ';')
            })
            .trim();
        let content = if content.is_empty() {
            format!("学习{}", project.name)
        } else {
            content.to_owned()
        };

        if minutes.is_none() {
            warnings.push(format!(
                "条目「{}」未识别到时长，请补全",
                clipped(&content, 40)
            ));
        }

        entries.push(ParseEntry {
            project_id: project.id,
            project_name: project.name.clone(),
            content,
            minutes,
        });
    }

    if entries.is_empty() {
        warnings.push("未识别到已存在的项目；请手动补全项目".to_owned());
        total = None;
    }

    serde_json::json!({
        "totalMinutes": total,
        "entries": entries,
        "warnings": warnings,
    })
    .to_string()
}

pub async fn parse_with_provider(
    config: &AiProviderConfig,
    text: &str,
    projects: &[ProjectRef],
) -> Result<(ParseCandidate, String), ServiceError> {
    if matches!(config, AiProviderConfig::Unconfigured) {
        return Err(ServiceError::AiNotConfigured);
    }

    let messages = parse_messages(text, projects)?;
    let mut last_error = String::new();

    for _ in 0..2 {
        let (raw, model) = match config {
            AiProviderConfig::Mock => (
                mock_parse_json(text, projects),
                "mock/learna-mock".to_owned(),
            ),
            AiProviderConfig::OpenAi { .. } => {
                let reply = provider::complete_json(config, &messages).await?;
                (reply.content, reply.model)
            }
            AiProviderConfig::Unconfigured => {
                return Err(ServiceError::AiNotConfigured);
            }
        };

        match validate_candidate(&raw, projects) {
            Ok(candidate) => return Ok((candidate, model)),
            Err(error) => last_error = error,
        }
    }

    Err(ServiceError::AiParseFailed(last_error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::projects::ProjectRef;

    fn projects() -> Vec<ProjectRef> {
        vec![
            ProjectRef {
                id: Uuid::now_v7(),
                name: "数学".to_owned(),
            },
            ProjectRef {
                id: Uuid::now_v7(),
                name: "英语".to_owned(),
            },
        ]
    }

    #[test]
    fn validates_known_and_drops_unknown_projects() {
        let projects = projects();
        let math = &projects[0];
        let raw = serde_json::json!({
            "totalMinutes": 70,
            "entries": [
                {"projectId": math.id, "projectName": "数学", "content": "复习极限", "minutes": 40},
                {"projectId": Uuid::now_v7(), "projectName": "物理", "content": "力学", "minutes": 30}
            ],
            "warnings": []
        })
        .to_string();

        let candidate = validate_candidate(&raw, &projects).unwrap();
        assert_eq!(candidate.entries.len(), 1);
        assert_eq!(candidate.entries[0].project_name, "数学");
        assert_eq!(candidate.warnings.len(), 1);
    }

    #[test]
    fn rejects_negative_total_minutes() {
        let raw = serde_json::json!({
            "totalMinutes": -1,
            "entries": [],
            "warnings": []
        })
        .to_string();
        assert!(validate_candidate(&raw, &[]).is_err());
    }

    #[test]
    fn mock_parse_matches_known_projects_and_minutes() {
        let projects = projects();
        let raw = mock_parse_json("数学 40 分钟，英语背单词 30 分钟", &projects);
        let candidate = validate_candidate(&raw, &projects).unwrap();
        assert_eq!(candidate.entries.len(), 2);
        assert_eq!(candidate.total_minutes, Some(70));
        assert_eq!(candidate.entries[0].project_name, "数学");
    }

    #[test]
    fn fenced_json_is_accepted() {
        let raw = format!(
            "```json\n{}\n```",
            serde_json::json!({
                "totalMinutes": null,
                "entries": [],
                "warnings": []
            })
        );
        assert!(validate_candidate(&raw, &[]).is_ok());
    }
}
