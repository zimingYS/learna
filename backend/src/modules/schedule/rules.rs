//! 调度规则：日期区间、类型/状态解析、引用组合与状态迁移（纯函数）。

use chrono::{Days, FixedOffset, NaiveDate, Utc};
use uuid::Uuid;

use crate::shared::enums::{ScheduleActivityStatus, ScheduleActivityType};
use crate::shared::{AppError, AppResult};

pub const DEFAULT_RANGE_DAYS: i64 = 7;
pub const MAX_RANGE_DAYS: i64 = 366;
pub const MAX_MINUTES: i32 = 1440;
pub const MAX_NOTE_CHARS: usize = 500;

#[derive(Debug, Clone, Copy)]
pub struct ResolvedRange {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusTransition {
    Same,
    Apply,
}

pub fn resolve_range(from: Option<&str>, to: Option<&str>) -> AppResult<ResolvedRange> {
    let today = china_today();
    let to = parse_date_or(to, today)?;
    let from_default = to - Days::new((DEFAULT_RANGE_DAYS - 1) as u64);
    let from = parse_date_or(from, from_default)?;

    if from > to {
        return Err(AppError::Validation("起始日期不能晚于结束日期".to_string()));
    }
    if (to - from).num_days() + 1 > MAX_RANGE_DAYS {
        return Err(AppError::Validation(format!(
            "统计区间不能超过 {MAX_RANGE_DAYS} 天"
        )));
    }
    Ok(ResolvedRange { from, to })
}

pub fn parse_date_arg(value: &str) -> AppResult<NaiveDate> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::Validation("日期格式必须为 YYYY-MM-DD".to_string()))
}

pub fn parse_status(value: &str) -> AppResult<ScheduleActivityStatus> {
    ScheduleActivityStatus::parse(value.trim())
        .map_err(|_| AppError::Validation(format!("未知计划活动状态: {}", value.trim())))
}

pub fn parse_activity_type(value: &str) -> AppResult<ScheduleActivityType> {
    ScheduleActivityType::parse(value.trim())
        .map_err(|_| AppError::Validation(format!("未知计划活动类型: {}", value.trim())))
}

pub fn parse_minutes(value: i32) -> AppResult<i32> {
    if (0..=MAX_MINUTES).contains(&value) {
        Ok(value)
    } else {
        Err(AppError::Validation(format!(
            "分钟数必须在 0–{MAX_MINUTES} 之间"
        )))
    }
}

pub fn normalize_note(value: Option<&str>) -> AppResult<Option<String>> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let text = raw.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if text.chars().count() > MAX_NOTE_CHARS {
        return Err(AppError::Validation(format!(
            "备注不能超过 {MAX_NOTE_CHARS} 字"
        )));
    }
    Ok(Some(text.to_string()))
}

pub fn parse_datetime(value: &str) -> AppResult<chrono::DateTime<Utc>> {
    chrono::DateTime::parse_from_rfc3339(value.trim())
        .map(|value| value.with_timezone(&Utc))
        .map_err(|_| AppError::Validation("时间格式必须为 RFC 3339".to_string()))
}

pub fn validate_interval(
    starts_at: Option<chrono::DateTime<Utc>>,
    ends_at: Option<chrono::DateTime<Utc>>,
) -> AppResult<()> {
    if let (Some(starts), Some(ends)) = (starts_at, ends_at)
        && ends < starts
    {
        return Err(AppError::Validation("结束时间不能早于开始时间".to_string()));
    }
    Ok(())
}

/// 类型与引用组合：task 必须挂任务；review 必须挂复习项；free_learning 两者都不能挂。
pub fn validate_reference_shape(
    activity_type: ScheduleActivityType,
    task_id: Option<Uuid>,
    review_item_id: Option<Uuid>,
) -> AppResult<()> {
    match activity_type {
        ScheduleActivityType::Task => {
            if task_id.is_none() {
                return Err(AppError::Validation(
                    "task 类型必须提供 task_id".to_string(),
                ));
            }
            if review_item_id.is_some() {
                return Err(AppError::Validation(
                    "task 类型不能同时提供 review_item_id".to_string(),
                ));
            }
        }
        ScheduleActivityType::Review => {
            if review_item_id.is_none() {
                return Err(AppError::Validation(
                    "review 类型必须提供 review_item_id".to_string(),
                ));
            }
            if task_id.is_some() {
                return Err(AppError::Validation(
                    "review 类型不能同时提供 task_id".to_string(),
                ));
            }
        }
        ScheduleActivityType::FreeLearning => {
            if task_id.is_some() || review_item_id.is_some() {
                return Err(AppError::Validation(
                    "free_learning 类型不能提供 task_id 或 review_item_id".to_string(),
                ));
            }
        }
    }
    Ok(())
}

pub fn validate_status_transition(
    current: ScheduleActivityStatus,
    next: ScheduleActivityStatus,
) -> AppResult<StatusTransition> {
    if current == next {
        return Ok(StatusTransition::Same);
    }
    if current == ScheduleActivityStatus::Scheduled
        && matches!(
            next,
            ScheduleActivityStatus::Completed
                | ScheduleActivityStatus::Skipped
                | ScheduleActivityStatus::Cancelled
        )
    {
        return Ok(StatusTransition::Apply);
    }
    Err(AppError::Conflict(
        "计划活动只能从 scheduled 进入 completed / skipped / cancelled".to_string(),
    ))
}

pub fn ensure_deletable(status: ScheduleActivityStatus) -> AppResult<()> {
    if matches!(
        status,
        ScheduleActivityStatus::Proposed | ScheduleActivityStatus::Scheduled
    ) {
        Ok(())
    } else {
        Err(AppError::Conflict(
            "已完成/已跳过/已取消的计划活动保留历史，不能删除".to_string(),
        ))
    }
}

pub fn ensure_editable(status: ScheduleActivityStatus) -> AppResult<()> {
    if matches!(
        status,
        ScheduleActivityStatus::Proposed | ScheduleActivityStatus::Scheduled
    ) {
        Ok(())
    } else {
        Err(AppError::Conflict(
            "已完成/已跳过/已取消的计划活动不能修改".to_string(),
        ))
    }
}

fn parse_date_or(value: Option<&str>, default: NaiveDate) -> AppResult<NaiveDate> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(raw) => parse_date_arg(raw),
        None => Ok(default),
    }
}

pub(crate) fn china_today() -> NaiveDate {
    let offset = FixedOffset::east_opt(8 * 3600).expect("UTC+8 是合法偏移");
    Utc::now().with_timezone(&offset).date_naive()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_range_is_seven_days() {
        let range = resolve_range(Some("2026-11-01"), Some("2026-11-07")).unwrap();
        assert_eq!(range.from.to_string(), "2026-11-01");
        assert_eq!(range.to.to_string(), "2026-11-07");
    }

    #[test]
    fn rejects_inverted_and_overlong_range() {
        assert!(resolve_range(Some("2026-11-07"), Some("2026-11-01")).is_err());
        assert!(resolve_range(Some("2023-01-01"), Some("2024-01-02")).is_err());
    }

    #[test]
    fn reference_shape_matches_type() {
        let id = Uuid::nil();
        assert!(validate_reference_shape(ScheduleActivityType::Task, Some(id), None).is_ok());
        assert!(validate_reference_shape(ScheduleActivityType::Task, None, None).is_err());
        assert!(validate_reference_shape(ScheduleActivityType::Review, None, Some(id)).is_ok());
        assert!(
            validate_reference_shape(ScheduleActivityType::FreeLearning, None, Some(id)).is_err()
        );
    }

    #[test]
    fn status_transition_is_limited() {
        assert_eq!(
            validate_status_transition(
                ScheduleActivityStatus::Scheduled,
                ScheduleActivityStatus::Completed
            )
            .unwrap(),
            StatusTransition::Apply
        );
        assert_eq!(
            validate_status_transition(
                ScheduleActivityStatus::Completed,
                ScheduleActivityStatus::Completed
            )
            .unwrap(),
            StatusTransition::Same
        );
        assert!(
            validate_status_transition(
                ScheduleActivityStatus::Completed,
                ScheduleActivityStatus::Scheduled
            )
            .is_err()
        );
    }

    #[test]
    fn minutes_and_note_are_bounded() {
        assert!(parse_minutes(0).is_ok());
        assert!(parse_minutes(1440).is_ok());
        assert!(parse_minutes(1441).is_err());
        assert!(normalize_note(Some(&"x".repeat(501))).is_err());
        assert!(normalize_note(Some("  ")).unwrap().is_none());
    }

    #[test]
    fn interval_requires_order() {
        let start = parse_datetime("2026-11-30T19:00:00+08:00").unwrap();
        let end = parse_datetime("2026-11-30T18:00:00+08:00").unwrap();
        assert!(validate_interval(Some(start), Some(end)).is_err());
        assert!(validate_interval(Some(end), Some(start)).is_ok());
    }
}
