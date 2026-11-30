//! 提案 payload 白名单：结构不符或出现禁用字段一律 422。
//!
//! 这是「AI 不得直接改生效数据」的最后一道结构闸：即使模型返回了额外字段，
//! 也不会被静默忽略，而是整条提案被拒绝（ADR-020 D-104）。

use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::shared::{AppError, AppResult};

pub const MAX_REASON_CHARS: usize = 500;
pub const MAX_TITLE_CHARS: usize = 200;
pub const MAX_DESCRIPTION_CHARS: usize = 5000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleAction {
    Reschedule,
    ChangeDuration,
    Cancel,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScheduleChangePayload {
    pub action: ScheduleAction,
    pub scheduled_activity_id: Uuid,
    pub scheduled_date: Option<String>,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
    pub planned_minutes: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoadmapAction {
    CreateTask,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoadmapChangePayload {
    pub action: RoadmapAction,
    pub project_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub stage_id: Option<Uuid>,
    pub priority: Option<i16>,
    pub estimated_minutes: Option<i32>,
}

#[derive(Debug, Clone)]
pub enum ProposalPayload {
    Schedule(ScheduleChangePayload),
    Roadmap(RoadmapChangePayload),
}

pub fn parse_schedule(value: &serde_json::Value) -> AppResult<ScheduleChangePayload> {
    let payload: ScheduleChangePayload = serde_json::from_value(value.clone())
        .map_err(|_| AppError::Validation("schedule_change payload 结构非法".to_string()))?;

    match payload.action {
        ScheduleAction::Reschedule => {
            if parse_optional_date(payload.scheduled_date.as_deref())?.is_none() {
                return Err(AppError::Validation(
                    "reschedule 必须提供 scheduled_date".to_string(),
                ));
            }
            let starts = parse_optional_datetime(payload.starts_at.as_deref())?;
            let ends = parse_optional_datetime(payload.ends_at.as_deref())?;
            if starts.is_some() != ends.is_some() {
                return Err(AppError::Validation(
                    "starts_at 与 ends_at 必须同时提供或同时为空".to_string(),
                ));
            }
        }
        ScheduleAction::ChangeDuration => {
            if payload.planned_minutes.is_none() {
                return Err(AppError::Validation(
                    "change_duration 必须提供 planned_minutes".to_string(),
                ));
            }
        }
        ScheduleAction::Cancel => {}
    }

    if let Some(minutes) = payload.planned_minutes {
        crate::modules::schedule::rules::parse_minutes(minutes)?;
    }

    Ok(payload)
}

pub fn parse_roadmap(value: &serde_json::Value) -> AppResult<RoadmapChangePayload> {
    let payload: RoadmapChangePayload = serde_json::from_value(value.clone())
        .map_err(|_| AppError::Validation("roadmap_change payload 结构非法".to_string()))?;

    if payload.action != RoadmapAction::CreateTask {
        return Err(AppError::Validation(
            "roadmap_change Phase 1 仅支持 create_task".to_string(),
        ));
    }

    let title = payload.title.trim();
    if title.is_empty() {
        return Err(AppError::Validation("任务标题不能为空".to_string()));
    }
    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(AppError::Validation(format!(
            "任务标题不能超过 {MAX_TITLE_CHARS} 字"
        )));
    }
    if let Some(description) = payload.description.as_deref()
        && description.chars().count() > MAX_DESCRIPTION_CHARS
    {
        return Err(AppError::Validation(format!(
            "任务说明不能超过 {MAX_DESCRIPTION_CHARS} 字"
        )));
    }

    if let Some(priority) = payload.priority {
        crate::modules::task::rules::ensure_priority(priority)?;
    }
    if let Some(minutes) = payload.estimated_minutes {
        crate::modules::task::rules::ensure_estimated_minutes(minutes)?;
    }

    Ok(RoadmapChangePayload {
        title: title.to_string(),
        ..payload
    })
}

pub fn parse_for_type(
    proposal_type: crate::shared::enums::ProposalType,
    value: &serde_json::Value,
) -> AppResult<ProposalPayload> {
    use crate::shared::enums::ProposalType;

    match proposal_type {
        ProposalType::ScheduleChange => Ok(ProposalPayload::Schedule(parse_schedule(value)?)),
        ProposalType::RoadmapChange => Ok(ProposalPayload::Roadmap(parse_roadmap(value)?)),
        _ => Err(AppError::Validation(
            "Phase 1 仅支持 schedule_change / roadmap_change 提案".to_string(),
        )),
    }
}

pub fn normalize_reason(value: &str) -> AppResult<String> {
    let text = value.trim();
    if text.is_empty() {
        return Err(AppError::Validation("提案理由不能为空".to_string()));
    }
    if text.chars().count() > MAX_REASON_CHARS {
        return Err(AppError::Validation(format!(
            "提案理由不能超过 {MAX_REASON_CHARS} 字"
        )));
    }
    Ok(text.to_string())
}

pub fn parse_optional_date(value: Option<&str>) -> AppResult<Option<NaiveDate>> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(crate::modules::schedule::rules::parse_date_arg)
        .transpose()
}

pub fn parse_optional_datetime(value: Option<&str>) -> AppResult<Option<DateTime<Utc>>> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(crate::modules::schedule::rules::parse_datetime)
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn schedule_reschedule_requires_date() {
        let value = json!({
            "action": "reschedule",
            "scheduled_activity_id": Uuid::nil(),
            "planned_minutes": 60
        });
        assert!(parse_schedule(&value).is_err());
    }

    #[test]
    fn schedule_rejects_extra_fields() {
        let value = json!({
            "action": "cancel",
            "scheduled_activity_id": Uuid::nil(),
            "importance_level": 5
        });
        assert!(parse_schedule(&value).is_err());
    }

    #[test]
    fn roadmap_requires_create_task_and_title() {
        let value = json!({
            "action": "create_task",
            "project_id": Uuid::nil(),
            "title": "  "
        });
        assert!(parse_roadmap(&value).is_err());

        let value = json!({
            "action": "create_task",
            "project_id": Uuid::nil(),
            "title": "完成练习",
            "priority": 3
        });
        assert!(parse_roadmap(&value).is_ok());
    }
}
