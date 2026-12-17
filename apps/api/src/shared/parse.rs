use chrono::NaiveDate;
use uuid::Uuid;

use crate::shared::error::ServiceError;

/// Parse a UUID supplied by a client, producing a field-level validation error.
pub fn parse_uuid(raw: &str, field: &str) -> Result<Uuid, ServiceError> {
    Uuid::parse_str(raw.trim()).map_err(|_| ServiceError::validation(field, "ID 格式不合法"))
}

/// Parse a strict `YYYY-MM-DD` learning date.
pub fn parse_learning_date(raw: &str, field: &str) -> Result<NaiveDate, ServiceError> {
    let raw = raw.trim();
    let parsed = NaiveDate::parse_from_str(raw, "%Y-%m-%d")
        .map_err(|_| ServiceError::validation(field, "日期格式应为 YYYY-MM-DD"))?;

    if parsed.format("%Y-%m-%d").to_string() != raw {
        return Err(ServiceError::validation(field, "日期格式应为 YYYY-MM-DD"));
    }

    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;

    #[test]
    fn parses_valid_dates_and_rejects_malformed_ones() {
        assert_eq!(
            parse_learning_date("2026-12-17", "date").unwrap(),
            NaiveDate::from_ymd_opt(2026, 12, 17).unwrap()
        );
        assert!(parse_learning_date("2026-2-3", "date").is_err());
        assert!(parse_learning_date("2026-02-30", "date").is_err());
        assert!(parse_learning_date("not-a-date", "date").is_err());
    }

    #[test]
    fn parses_uuids_and_rejects_invalid_values() {
        let id = Uuid::now_v7();
        assert_eq!(parse_uuid(&id.to_string(), "projectId").unwrap(), id);
        assert!(parse_uuid("not-a-uuid", "projectId").is_err());
    }
}
