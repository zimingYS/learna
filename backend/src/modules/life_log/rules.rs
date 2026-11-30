//! 生活记录规则：类型、日期、单位与类型专属字段校验（纯函数）。

use chrono::{DateTime, Days, FixedOffset, NaiveDate, Utc};

use super::dto::LifeRecordInput;
use crate::shared::enums::{ConsentCategory, LifeRecordType, MealType};
use crate::shared::{AppError, AppResult};

pub const DEFAULT_RANGE_DAYS: i64 = 7;
pub const MAX_RANGE_DAYS: i64 = 366;
pub const MAX_NOTE_CHARS: usize = 500;
pub const MAX_IMPORT_ROWS: usize = 1000;

#[derive(Debug, Clone)]
pub enum NormalizedRecord {
    Sleep {
        record_date: NaiveDate,
        sleep_start_at: DateTime<Utc>,
        wake_at: DateTime<Utc>,
        duration_minutes: i32,
        note: Option<String>,
    },
    Exercise {
        record_date: NaiveDate,
        exercise_type: String,
        duration_minutes: i32,
        distance_meters: Option<i32>,
        note: Option<String>,
    },
    Meal {
        record_date: NaiveDate,
        meal_type: MealType,
        content: String,
        note: Option<String>,
    },
    Body {
        measured_at: DateTime<Utc>,
        weight_kg: f64,
        note: Option<String>,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct ResolvedRange {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

pub fn parse_record_type(value: &str) -> AppResult<LifeRecordType> {
    LifeRecordType::parse(value.trim())
        .map_err(|_| AppError::Validation(format!("未知生活记录类型: {}", value.trim())))
}

pub fn parse_consent_category(value: &str) -> AppResult<ConsentCategory> {
    ConsentCategory::parse(value.trim())
        .map_err(|_| AppError::Validation(format!("未知授权类别: {}", value.trim())))
}

pub fn parse_meal_type(value: &str) -> AppResult<MealType> {
    MealType::parse(value.trim())
        .map_err(|_| AppError::Validation(format!("未知餐次: {}", value.trim())))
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

pub fn validate_input(
    record_type: LifeRecordType,
    input: &LifeRecordInput,
) -> AppResult<NormalizedRecord> {
    let note = normalize_note(input.note.as_deref())?;
    match record_type {
        LifeRecordType::Sleep => {
            let sleep_start_at = parse_datetime(input.sleep_start_at.as_deref(), "sleep_start_at")?;
            let wake_at = parse_datetime(input.wake_at.as_deref(), "wake_at")?;
            if wake_at <= sleep_start_at {
                return Err(AppError::Validation(
                    "wake_at 必须晚于 sleep_start_at".to_string(),
                ));
            }
            let duration_minutes = require_positive(input.duration_minutes, "duration_minutes")?;
            Ok(NormalizedRecord::Sleep {
                record_date: china_date(wake_at),
                sleep_start_at,
                wake_at,
                duration_minutes,
                note,
            })
        }
        LifeRecordType::Exercise => {
            let record_date =
                parse_date_arg(require_str(input.record_date.as_deref(), "record_date")?)?;
            let exercise_type = require_text(input.exercise_type.as_deref(), "exercise_type", 40)?;
            let duration_minutes = require_positive(input.duration_minutes, "duration_minutes")?;
            let distance_meters = match input.distance_meters {
                Some(value) if value < 0 => {
                    return Err(AppError::Validation(
                        "distance_meters 不能为负数".to_string(),
                    ));
                }
                value => value,
            };
            Ok(NormalizedRecord::Exercise {
                record_date,
                exercise_type,
                duration_minutes,
                distance_meters,
                note,
            })
        }
        LifeRecordType::Meal => {
            let record_date =
                parse_date_arg(require_str(input.record_date.as_deref(), "record_date")?)?;
            let meal_type = parse_meal_type(require_str(input.meal_type.as_deref(), "meal_type")?)?;
            let content = require_text(input.content.as_deref(), "content", 2000)?;
            Ok(NormalizedRecord::Meal {
                record_date,
                meal_type,
                content,
                note,
            })
        }
        LifeRecordType::Body => {
            let measured_at = parse_datetime(input.measured_at.as_deref(), "measured_at")?;
            let weight_kg = input
                .weight_kg
                .ok_or_else(|| AppError::Validation("体重必填".to_string()))?;
            if !(weight_kg > 0.0 && weight_kg < 500.0) {
                return Err(AppError::Validation("体重必须在 0–500 kg 之间".to_string()));
            }
            Ok(NormalizedRecord::Body {
                measured_at,
                weight_kg,
                note,
            })
        }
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

pub fn parse_date_arg(value: &str) -> AppResult<NaiveDate> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::Validation("日期格式必须为 YYYY-MM-DD".to_string()))
}

pub fn parse_datetime(value: Option<&str>, field: &str) -> AppResult<DateTime<Utc>> {
    let raw = value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AppError::Validation(format!("{field} 必填")))?;
    DateTime::parse_from_rfc3339(raw)
        .map(|value| value.with_timezone(&Utc))
        .map_err(|_| AppError::Validation(format!("{field} 必须为 RFC 3339")))
}

fn require_str<'a>(value: Option<&'a str>, field: &str) -> AppResult<&'a str> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AppError::Validation(format!("{field} 必填")))
}

fn require_text(value: Option<&str>, field: &str, max_chars: usize) -> AppResult<String> {
    let text = value.map(str::trim).filter(|value| !value.is_empty());
    let Some(text) = text else {
        return Err(AppError::Validation(format!("{field} 必填")));
    };
    if text.chars().count() > max_chars {
        return Err(AppError::Validation(format!(
            "{field} 不能超过 {max_chars} 字"
        )));
    }
    Ok(text.to_string())
}

fn require_positive(value: Option<i32>, field: &str) -> AppResult<i32> {
    match value {
        Some(value) if value > 0 && value <= 1440 => Ok(value),
        _ => Err(AppError::Validation(format!("{field} 必须在 1–1440 之间"))),
    }
}

fn parse_date_or(value: Option<&str>, default: NaiveDate) -> AppResult<NaiveDate> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(raw) => parse_date_arg(raw),
        None => Ok(default),
    }
}

pub fn china_today() -> NaiveDate {
    let offset = FixedOffset::east_opt(8 * 3600).expect("UTC+8 是合法偏移");
    Utc::now().with_timezone(&offset).date_naive()
}

pub fn china_date(value: DateTime<Utc>) -> NaiveDate {
    let offset = FixedOffset::east_opt(8 * 3600).expect("UTC+8 是合法偏移");
    value.with_timezone(&offset).date_naive()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> LifeRecordInput {
        LifeRecordInput {
            record_date: None,
            sleep_start_at: None,
            wake_at: None,
            duration_minutes: None,
            exercise_type: None,
            distance_meters: None,
            meal_type: None,
            content: None,
            measured_at: None,
            weight_kg: None,
            note: None,
        }
    }

    #[test]
    fn sleep_belongs_to_wake_day() {
        let input = LifeRecordInput {
            sleep_start_at: Some("2026-11-30T23:00:00+08:00".to_string()),
            wake_at: Some("2026-12-01T07:00:00+08:00".to_string()),
            duration_minutes: Some(480),
            ..base()
        };
        match validate_input(LifeRecordType::Sleep, &input).unwrap() {
            NormalizedRecord::Sleep { record_date, .. } => {
                assert_eq!(record_date.to_string(), "2026-12-01");
            }
            _ => panic!("应为睡眠记录"),
        }
    }

    #[test]
    fn sleep_requires_wake_after_start() {
        let input = LifeRecordInput {
            sleep_start_at: Some("2026-12-01T07:00:00+08:00".to_string()),
            wake_at: Some("2026-11-30T23:00:00+08:00".to_string()),
            duration_minutes: Some(480),
            ..base()
        };
        assert!(validate_input(LifeRecordType::Sleep, &input).is_err());
    }

    #[test]
    fn body_weight_is_bounded() {
        let mut input = base();
        input.measured_at = Some("2026-12-01T07:00:00+08:00".to_string());
        input.weight_kg = Some(0.0);
        assert!(validate_input(LifeRecordType::Body, &input).is_err());
    }

    #[test]
    fn meal_type_is_required_and_validated() {
        let mut input = base();
        input.record_date = Some("2026-12-01".to_string());
        input.meal_type = Some("brunch".to_string());
        input.content = Some("x".to_string());
        assert!(validate_input(LifeRecordType::Meal, &input).is_err());
    }
}
