//! 生活记录导入：JSON 数组与简单 CSV，单类型、全量事务。
//!
//! 简单 CSV 支持逗号、双引号转义与 CRLF；不支持字段内换行。

use sqlx::PgPool;

use super::dto::{ImportResultDto, LifeRecordInput};
use super::record_service;
use super::rules;
use crate::shared::enums::LifeRecordType;
use crate::shared::{AppError, AppResult};

pub async fn import_bytes(
    pool: &PgPool,
    owner_id: uuid::Uuid,
    record_type: LifeRecordType,
    content_type: &str,
    bytes: &[u8],
) -> AppResult<ImportResultDto> {
    let mut normalized = Vec::new();

    if content_type.starts_with("application/json") {
        let inputs = parse_json(bytes)?;
        ensure_import_len(inputs.len())?;
        for (index, input) in inputs.iter().enumerate() {
            normalized.push(
                rules::validate_input(record_type, input)
                    .map_err(|err| with_row(err, format!("第 {} 条记录", index + 1)))?,
            );
        }
    } else if content_type.starts_with("text/csv") {
        let rows = parse_csv_with_lines(record_type, bytes)?;
        ensure_import_len(rows.len())?;
        for (line, input) in &rows {
            normalized.push(
                rules::validate_input(record_type, input)
                    .map_err(|err| with_row(err, format!("CSV 第 {line} 行")))?,
            );
        }
    } else {
        return Err(AppError::Validation(
            "导入仅支持 application/json 或 text/csv".to_string(),
        ));
    }

    let mut tx = pool.begin().await?;
    for record in &normalized {
        record_service::insert_normalized(&mut tx, owner_id, record).await?;
    }
    tx.commit().await?;

    Ok(ImportResultDto {
        record_type,
        imported: normalized.len() as i64,
    })
}

fn ensure_import_len(count: usize) -> AppResult<()> {
    if count == 0 || count > rules::MAX_IMPORT_ROWS {
        return Err(AppError::Validation(format!(
            "导入条数必须在 1–{} 之间",
            rules::MAX_IMPORT_ROWS
        )));
    }
    Ok(())
}

fn with_row(err: AppError, label: String) -> AppError {
    match err {
        AppError::Validation(message) => AppError::Validation(format!("{label}: {message}")),
        other => other,
    }
}

pub fn parse_json(bytes: &[u8]) -> AppResult<Vec<LifeRecordInput>> {
    serde_json::from_slice(bytes).map_err(|e| {
        AppError::Validation(format!(
            "JSON 解析失败（第 {} 行第 {} 列）: {e}",
            e.line(),
            e.column()
        ))
    })
}

pub fn parse_csv(record_type: LifeRecordType, bytes: &[u8]) -> AppResult<Vec<LifeRecordInput>> {
    Ok(parse_csv_with_lines(record_type, bytes)?
        .into_iter()
        .map(|(_, input)| input)
        .collect())
}

/// CSV 解析保留物理行号（表头为第 1 行，第一条数据为第 2 行）。
fn parse_csv_with_lines(
    record_type: LifeRecordType,
    bytes: &[u8],
) -> AppResult<Vec<(usize, LifeRecordInput)>> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| AppError::Validation("CSV 必须为 UTF-8".to_string()))?;
    let rows = parse_csv_rows(text)
        .map_err(|message| AppError::Validation(format!("CSV 解析失败: {message}")))?;
    let Some(header) = rows.first() else {
        return Err(AppError::Validation("CSV 缺少表头".to_string()));
    };
    let expected = expected_headers(record_type);
    if header.len() != expected.len()
        || header
            .iter()
            .zip(expected.iter())
            .any(|(left, right)| left.trim() != *right)
    {
        return Err(AppError::Validation(format!(
            "CSV 表头必须为: {}",
            expected.join(",")
        )));
    }

    rows.iter()
        .enumerate()
        .skip(1)
        .filter(|(_, row)| row.iter().any(|value| !value.trim().is_empty()))
        .map(|(index, row)| {
            let line = index + 1;
            row_to_input(record_type, row)
                .map(|input| (line, input))
                .map_err(|err| with_row(err, format!("CSV 第 {line} 行")))
        })
        .collect()
}

fn row_to_input(record_type: LifeRecordType, row: &[String]) -> AppResult<LifeRecordInput> {
    let value = |index: usize| row.get(index).map(String::as_str).unwrap_or("");
    let mut input = LifeRecordInput {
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
        note: optional(value(column_index(record_type, "note"))),
    };

    match record_type {
        LifeRecordType::Sleep => {
            input.record_date = optional(value(0));
            input.sleep_start_at = optional(value(1));
            input.wake_at = optional(value(2));
            input.duration_minutes = opt_i32(value(3), "duration_minutes")?;
        }
        LifeRecordType::Exercise => {
            input.record_date = optional(value(0));
            input.exercise_type = optional(value(1));
            input.duration_minutes = opt_i32(value(2), "duration_minutes")?;
            input.distance_meters = opt_i32(value(3), "distance_meters")?;
        }
        LifeRecordType::Meal => {
            input.record_date = optional(value(0));
            input.meal_type = optional(value(1));
            input.content = optional(value(2));
        }
        LifeRecordType::Body => {
            input.measured_at = optional(value(0));
            input.weight_kg = opt_f64(value(1), "weight_kg")?;
        }
    }
    Ok(input)
}

fn column_index(record_type: LifeRecordType, name: &str) -> usize {
    expected_headers(record_type)
        .iter()
        .position(|header| *header == name)
        .unwrap_or(0)
}

fn expected_headers(record_type: LifeRecordType) -> &'static [&'static str] {
    match record_type {
        LifeRecordType::Sleep => &[
            "record_date",
            "sleep_start_at",
            "wake_at",
            "duration_minutes",
            "note",
        ],
        LifeRecordType::Exercise => &[
            "record_date",
            "exercise_type",
            "duration_minutes",
            "distance_meters",
            "note",
        ],
        LifeRecordType::Meal => &["record_date", "meal_type", "content", "note"],
        LifeRecordType::Body => &["measured_at", "weight_kg", "note"],
    }
}

fn optional(value: &str) -> Option<String> {
    let text = value.trim();
    if text.is_empty() {
        None
    } else {
        Some(text.to_string())
    }
}

fn opt_i32(value: &str, field: &str) -> AppResult<Option<i32>> {
    let Some(text) = optional(value) else {
        return Ok(None);
    };
    text.parse::<i32>()
        .map(Some)
        .map_err(|_| AppError::Validation(format!("{field} 必须是整数")))
}

fn opt_f64(value: &str, field: &str) -> AppResult<Option<f64>> {
    let Some(text) = optional(value) else {
        return Ok(None);
    };
    text.parse::<f64>()
        .map(Some)
        .map_err(|_| AppError::Validation(format!("{field} 必须是数字")))
}

/// 简单 CSV：逗号分隔、双引号转义、CRLF；不支持字段内换行。
fn parse_csv_rows(text: &str) -> Result<Vec<Vec<String>>, String> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();

    while let Some(character) = chars.next() {
        if in_quotes {
            if character == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(character);
            }
        } else if character == '"' {
            in_quotes = true;
        } else if character == ',' {
            row.push(std::mem::take(&mut field));
        } else if character == '\n' {
            row.push(std::mem::take(&mut field));
            if !(row.len() == 1 && row[0].is_empty()) {
                rows.push(std::mem::take(&mut row));
            } else {
                row.clear();
            }
            row.clear();
        } else if character != '\r' {
            field.push(character);
        }
    }

    if in_quotes {
        return Err("引号未闭合".to_string());
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_quoted_csv() {
        let rows = parse_csv_rows("a,b\n1,\"x,y\"\n").unwrap();
        assert_eq!(
            rows,
            vec![
                vec!["a".to_string(), "b".to_string()],
                vec!["1".to_string(), "x,y".to_string()],
            ]
        );
    }

    #[test]
    fn rejects_unclosed_quote() {
        assert!(parse_csv_rows("a\n\"x").is_err());
    }

    #[test]
    fn parses_body_csv() {
        let input = parse_csv(
            LifeRecordType::Body,
            b"measured_at,weight_kg,note\n2026-12-01T07:00:00+08:00,70.5,\n",
        )
        .unwrap();
        assert_eq!(input.len(), 1);
        assert_eq!(input[0].weight_kg, Some(70.5));
    }

    #[test]
    fn csv_row_errors_include_line_number() {
        let err = parse_csv(
            LifeRecordType::Sleep,
            b"record_date,sleep_start_at,wake_at,duration_minutes,note\n2026-12-01,2026-12-01T23:00:00+08:00,2026-12-02T07:00:00+08:00,abc,\n",
        )
        .unwrap_err();
        assert!(
            err.to_string().contains("CSV 第 2 行"),
            "错误应带行号: {err}"
        );
    }
}
