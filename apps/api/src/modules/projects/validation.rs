use chrono::NaiveDate;

use crate::shared::error::ServiceError;

pub const PROJECT_TYPES: [&str; 4] = ["exam", "skill", "short_term", "other"];
pub const PROJECT_STATUSES: [&str; 4] = ["active", "paused", "completed", "archived"];
pub const CRITERION_TYPES: [&str; 6] = [
    "checklist",
    "quantity",
    "exam",
    "artifact",
    "mastery",
    "ai_judgment",
];
pub fn validate_enum(
    raw: &str,
    field: &str,
    allowed: &[&'static str],
    message: &str,
) -> Result<&'static str, ServiceError> {
    let value = raw.trim();
    allowed
        .iter()
        .copied()
        .find(|candidate| *candidate == value)
        .ok_or_else(|| ServiceError::validation(field, message))
}

pub fn required_text(
    raw: Option<&str>,
    field: &str,
    label: &str,
    max_chars: usize,
) -> Result<String, ServiceError> {
    let value = raw.map(str::trim).unwrap_or("");
    if value.is_empty() {
        return Err(ServiceError::validation(field, format!("{label}不能为空")));
    }
    if value.chars().count() > max_chars {
        return Err(ServiceError::validation(
            field,
            format!("{label}不能超过 {max_chars} 个字符"),
        ));
    }
    Ok(value.to_owned())
}

pub fn optional_text(
    raw: Option<&str>,
    field: &str,
    label: &str,
    max_chars: usize,
) -> Result<String, ServiceError> {
    let value = raw.unwrap_or("").trim();
    if value.chars().count() > max_chars {
        return Err(ServiceError::validation(
            field,
            format!("{label}不能超过 {max_chars} 个字符"),
        ));
    }
    Ok(value.to_owned())
}

pub fn validate_priority(value: Option<i16>, field: &str) -> Result<Option<i16>, ServiceError> {
    match value {
        Some(priority) if !(1..=5).contains(&priority) => Err(ServiceError::validation(
            field,
            "优先级必须为 1–5 的整数（1 最高，5 最低）",
        )),
        other => Ok(other),
    }
}

pub fn validate_weight(value: f64, field: &str) -> Result<f64, ServiceError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(ServiceError::validation(field, "权重必须大于 0"));
    }
    Ok(value)
}

pub fn parse_optional_date(
    raw: Option<&str>,
    field: &str,
) -> Result<Option<NaiveDate>, ServiceError> {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => crate::shared::parse::parse_learning_date(value, field).map(Some),
        None => Ok(None),
    }
}

/// Parses a nullable date update. The outer `None` means "not provided"; the
/// inner `None` means "explicitly clear".
pub fn parse_optional_date_update(
    raw: Option<Option<String>>,
    field: &str,
) -> Result<Option<Option<NaiveDate>>, ServiceError> {
    match raw {
        None => Ok(None),
        Some(None) => Ok(Some(None)),
        Some(Some(value)) if value.trim().is_empty() => Ok(Some(None)),
        Some(Some(value)) => {
            crate::shared::parse::parse_learning_date(&value, field).map(|date| Some(Some(date)))
        }
    }
}

pub fn parse_optional_text_update(
    raw: Option<Option<String>>,
    field: &str,
    label: &str,
    max_chars: usize,
) -> Result<Option<Option<String>>, ServiceError> {
    match raw {
        None => Ok(None),
        Some(None) => Ok(Some(None)),
        Some(Some(value)) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                return Ok(Some(None));
            }
            if trimmed.chars().count() > max_chars {
                return Err(ServiceError::validation(
                    field,
                    format!("{label}不能超过 {max_chars} 个字符"),
                ));
            }
            Ok(Some(Some(trimmed.to_owned())))
        }
    }
}

pub fn validate_date_range(
    start_date: Option<NaiveDate>,
    due_date: Option<NaiveDate>,
) -> Result<(), ServiceError> {
    if let (Some(start), Some(due)) = (start_date, due_date)
        && due < start
    {
        return Err(ServiceError::validation(
            "dueDate",
            "截止日期不能早于开始日期",
        ));
    }
    Ok(())
}

pub fn parse_optional_priority_update(
    raw: Option<Option<i16>>,
    field: &str,
) -> Result<Option<Option<i16>>, ServiceError> {
    match raw {
        None => Ok(None),
        Some(None) => Ok(Some(None)),
        Some(Some(value)) => validate_priority(Some(value), field).map(Some),
    }
}

pub fn validate_minutes(
    value: Option<i32>,
    field: &str,
    label: &str,
    allow_zero: bool,
) -> Result<i32, ServiceError> {
    let Some(value) = value else {
        return Err(ServiceError::validation(field, format!("{label}不能为空")));
    };
    if value < 0 || (!allow_zero && value == 0) {
        return Err(ServiceError::validation(
            field,
            if allow_zero {
                format!("{label}不能小于 0")
            } else {
                format!("{label}必须大于 0")
            },
        ));
    }
    Ok(value)
}
