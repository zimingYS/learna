//! 报表区间与请求参数规则（纯函数）。
//!
//! 时区固定 `Asia/Shanghai`；默认最近 7 天、上限 365 天（ADR-015 D-67 / D-68）。

use chrono::{Days, FixedOffset, NaiveDate, Utc};
use uuid::Uuid;

use super::dto::RangeQuery;
use crate::shared::{AppError, AppResult, TimeGranularity};

pub const TIMEZONE: &str = "Asia/Shanghai";
pub const DEFAULT_RANGE_DAYS: i64 = 7;
pub const MAX_RANGE_DAYS: i64 = 365;

#[derive(Debug, Clone, Copy)]
pub struct ResolvedRange {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

pub fn resolve_range(query: &RangeQuery) -> AppResult<ResolvedRange> {
    let today = china_today();
    let to = parse_date(query.to.as_deref(), today)?;
    let from_default = to - Days::new((DEFAULT_RANGE_DAYS - 1) as u64);
    let from = parse_date(query.from.as_deref(), from_default)?;

    if from > to {
        return Err(AppError::Validation("起始日期不能晚于结束日期".to_string()));
    }
    let days = (to - from).num_days() + 1;
    if days > MAX_RANGE_DAYS {
        return Err(AppError::Validation(format!(
            "统计区间不能超过 {MAX_RANGE_DAYS} 天"
        )));
    }

    Ok(ResolvedRange { from, to })
}

pub fn parse_granularity(value: Option<&str>) -> AppResult<TimeGranularity> {
    let Some(raw) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(TimeGranularity::Day);
    };
    TimeGranularity::parse(raw)
        .map_err(|_| AppError::Validation("granularity 只支持 day / week / month".to_string()))
}

pub fn parse_project_id(value: Option<&str>) -> AppResult<Uuid> {
    let raw = value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AppError::Validation("project_id 必填".to_string()))?;
    Uuid::parse_str(raw).map_err(|_| AppError::Validation("project_id 必须是 UUID".to_string()))
}

fn parse_date(value: Option<&str>, default: NaiveDate) -> AppResult<NaiveDate> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(raw) => NaiveDate::parse_from_str(raw, "%Y-%m-%d")
            .map_err(|_| AppError::Validation("日期格式必须为 YYYY-MM-DD".to_string())),
        None => Ok(default),
    }
}

fn china_today() -> NaiveDate {
    // 中国无夏令时；固定 UTC+8 足以确定「今天」的日期边界
    let offset = FixedOffset::east_opt(8 * 3600).expect("UTC+8 是合法偏移");
    Utc::now().with_timezone(&offset).date_naive()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(from: &str, to: &str) -> RangeQuery {
        RangeQuery {
            from: Some(from.to_string()),
            to: Some(to.to_string()),
            granularity: None,
        }
    }

    #[test]
    fn explicit_range_is_accepted() {
        let resolved = resolve_range(&range("2026-11-01", "2026-11-07")).unwrap();
        assert_eq!(resolved.from.to_string(), "2026-11-01");
        assert_eq!(resolved.to.to_string(), "2026-11-07");
    }

    #[test]
    fn default_range_is_seven_days() {
        let query = RangeQuery {
            from: None,
            to: Some("2026-11-30".to_string()),
            granularity: None,
        };
        let resolved = resolve_range(&query).unwrap();
        assert_eq!(resolved.to.to_string(), "2026-11-30");
        assert_eq!(resolved.from.to_string(), "2026-11-24");
        assert_eq!((resolved.to - resolved.from).num_days() + 1, 7);
    }

    #[test]
    fn rejects_inverted_range() {
        assert!(resolve_range(&range("2026-11-30", "2026-11-01")).is_err());
    }

    #[test]
    fn rejects_invalid_date() {
        assert!(resolve_range(&range("2026-13-01", "2026-11-30")).is_err());
        assert!(resolve_range(&range("not-a-date", "2026-11-30")).is_err());
    }

    #[test]
    fn rejects_over_365_days() {
        assert!(resolve_range(&range("2023-01-01", "2024-01-02")).is_err());
        assert!(resolve_range(&range("2025-01-01", "2025-12-31")).is_ok());
    }

    #[test]
    fn granularity_defaults_to_day_and_validates() {
        assert_eq!(parse_granularity(None).unwrap(), TimeGranularity::Day);
        assert_eq!(
            parse_granularity(Some("week")).unwrap(),
            TimeGranularity::Week
        );
        assert_eq!(
            parse_granularity(Some("month")).unwrap(),
            TimeGranularity::Month
        );
        assert!(parse_granularity(Some("year")).is_err());
    }

    #[test]
    fn project_id_must_be_present_and_valid() {
        assert!(parse_project_id(None).is_err());
        assert!(parse_project_id(Some("not-uuid")).is_err());
        assert!(parse_project_id(Some("00000000-0000-0000-0000-000000000000")).is_ok());
    }
}
