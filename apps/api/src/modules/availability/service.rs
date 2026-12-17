use std::collections::HashSet;

use sqlx::PgPool;
use uuid::Uuid;

use crate::shared::error::{FieldError, ServiceError};

use super::model::{
    AvailabilityDay, AvailabilityDayInput, AvailabilityResponse, UpdateAvailabilityRequest,
};
use super::repo;

fn build_response(rows: Vec<repo::AvailabilityRow>) -> AvailabilityResponse {
    let configured = !rows.is_empty();
    let days = (0..7)
        .map(|weekday| AvailabilityDay {
            weekday,
            minutes: rows
                .iter()
                .find(|row| row.weekday == weekday)
                .map(|row| row.minutes)
                .unwrap_or(0),
        })
        .collect();
    AvailabilityResponse { configured, days }
}

pub async fn get_availability(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<AvailabilityResponse, ServiceError> {
    let rows = repo::list_for_user(pool, user_id).await?;
    Ok(build_response(rows))
}

pub async fn update_availability(
    pool: &PgPool,
    user_id: Uuid,
    request: UpdateAvailabilityRequest,
) -> Result<AvailabilityResponse, ServiceError> {
    let inputs: Vec<AvailabilityDayInput> = match request.days {
        Some(days) => days,
        None => {
            return Err(ServiceError::validation("days", "days 不能为空"));
        }
    };

    let mut errors = Vec::new();
    if inputs.len() != 7 {
        errors.push(FieldError::new("days", "days 必须包含周一到周日的 7 项"));
    }

    let mut seen = HashSet::new();
    let mut parsed = Vec::with_capacity(inputs.len());
    for (index, input) in inputs.into_iter().enumerate() {
        let weekday = match input.weekday {
            Some(value) if (0..=6).contains(&value) => value,
            Some(_) => {
                errors.push(FieldError::new(
                    format!("days[{index}].weekday"),
                    "weekday 必须在 0 到 6 之间",
                ));
                continue;
            }
            None => {
                errors.push(FieldError::new(
                    format!("days[{index}].weekday"),
                    "weekday 不能为空",
                ));
                continue;
            }
        };
        let minutes = match input.minutes {
            Some(value) if (0..=1440).contains(&value) => value,
            Some(_) => {
                errors.push(FieldError::new(
                    format!("days[{index}].minutes"),
                    "minutes 必须在 0 到 1440 之间",
                ));
                continue;
            }
            None => {
                errors.push(FieldError::new(
                    format!("days[{index}].minutes"),
                    "minutes 不能为空",
                ));
                continue;
            }
        };
        if !seen.insert(weekday) {
            errors.push(FieldError::new(
                format!("days[{index}].weekday"),
                "weekday 不能重复",
            ));
            continue;
        }
        parsed.push((weekday, minutes));
    }

    if errors.is_empty() {
        for weekday in 0..=6 {
            if !seen.contains(&weekday) {
                errors.push(FieldError::new(
                    "days",
                    "days 必须包含周一到周日的全部 7 天",
                ));
                break;
            }
        }
    }

    if !errors.is_empty() {
        return Err(ServiceError::Validation(errors));
    }

    parsed.sort_by_key(|(weekday, _)| *weekday);
    repo::replace_for_user(pool, user_id, &parsed).await?;
    get_availability(pool, user_id).await
}

pub async fn delete_availability(pool: &PgPool, user_id: Uuid) -> Result<(), ServiceError> {
    repo::replace_for_user(pool, user_id, &[]).await?;
    Ok(())
}

/// Available minutes for a weekday. `None` means weekly availability is not
/// configured yet, so the planner does not judge capacity.
pub async fn capacity_minutes(
    pool: &PgPool,
    user_id: Uuid,
    weekday: i16,
) -> Result<Option<i16>, ServiceError> {
    let rows = repo::list_for_user(pool, user_id).await?;
    if rows.is_empty() {
        return Ok(None);
    }
    Ok(Some(
        rows.iter()
            .find(|row| row.weekday == weekday)
            .map(|row| row.minutes)
            .unwrap_or(0),
    ))
}
