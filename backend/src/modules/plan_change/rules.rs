//! 提案规则：类型 / 状态解析、过期判断、分页与窗口（纯函数）。

use chrono::{DateTime, Days, Utc};

use crate::shared::enums::{ProposalStatus, ProposalType};
use crate::shared::{AppError, AppResult};

pub const EXPIRY_DAYS: i64 = 7;
pub const DEFAULT_PERIOD_DAYS: i32 = 7;
pub const MAX_PERIOD_DAYS: i32 = 30;
pub const DEFAULT_PAGE_SIZE: i64 = 20;
pub const MAX_PAGE_SIZE: i64 = 100;
pub const MAX_CONTEXT_ACTIVITIES: i64 = 30;
pub const MAX_CONTEXT_TASKS: i64 = 20;
pub const MAX_CONTEXT_SESSIONS: i64 = 20;

pub fn parse_proposal_type(value: &str) -> AppResult<ProposalType> {
    ProposalType::parse(value.trim())
        .map_err(|_| AppError::Validation(format!("未知提案类型: {}", value.trim())))
}

pub fn parse_status(value: &str) -> AppResult<ProposalStatus> {
    ProposalStatus::parse(value.trim())
        .map_err(|_| AppError::Validation(format!("未知提案状态: {}", value.trim())))
}

pub fn resolve_period_days(value: Option<i32>) -> AppResult<i32> {
    let days = value.unwrap_or(DEFAULT_PERIOD_DAYS);
    if (1..=MAX_PERIOD_DAYS).contains(&days) {
        Ok(days)
    } else {
        Err(AppError::Validation(format!(
            "period_days 必须在 1–{MAX_PERIOD_DAYS} 之间"
        )))
    }
}

pub fn resolve_window(page: Option<i64>, page_size: Option<i64>) -> (i64, i64) {
    let page = page.unwrap_or(1).max(1);
    let page_size = page_size
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    (page_size, (page - 1) * page_size)
}

/// 只有 pending 且超过 7 天才算过期；`expired` 不写入数据库。
pub fn is_expired(status: ProposalStatus, created_at: DateTime<Utc>, now: DateTime<Utc>) -> bool {
    status == ProposalStatus::Pending && created_at + Days::new(EXPIRY_DAYS as u64) < now
}

pub fn ensure_pending(status: ProposalStatus) -> AppResult<()> {
    if status == ProposalStatus::Pending {
        Ok(())
    } else {
        Err(AppError::Conflict("提案已处理，不能再次操作".to_string()))
    }
}

pub fn ensure_not_expired(expired: bool) -> AppResult<()> {
    if expired {
        Err(AppError::Conflict("提案已过期，请重新生成建议".to_string()))
    } else {
        Ok(())
    }
}

/// 生成前至少要有一条计划活动或未完成任务，否则模型没有可调整对象。
pub fn ensure_has_planning_data(planned_count: i64, task_count: i64) -> AppResult<()> {
    if planned_count == 0 && task_count == 0 {
        return Err(AppError::Validation(
            "未来计划与未完成任务均为空，暂无可调整内容".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn expired_only_after_seven_days() {
        let now = Utc::now();
        assert!(!is_expired(
            ProposalStatus::Pending,
            now - Duration::days(7),
            now
        ));
        assert!(is_expired(
            ProposalStatus::Pending,
            now - Duration::days(8),
            now
        ));
        assert!(!is_expired(
            ProposalStatus::Applied,
            now - Duration::days(30),
            now
        ));
    }

    #[test]
    fn period_days_is_bounded() {
        assert_eq!(resolve_period_days(None).unwrap(), 7);
        assert!(resolve_period_days(Some(0)).is_err());
        assert!(resolve_period_days(Some(31)).is_err());
        assert_eq!(resolve_period_days(Some(30)).unwrap(), 30);
    }

    #[test]
    fn planning_data_is_required() {
        assert!(ensure_has_planning_data(0, 0).is_err());
        assert!(ensure_has_planning_data(1, 0).is_ok());
        assert!(ensure_has_planning_data(0, 1).is_ok());
    }

    #[test]
    fn window_is_clamped() {
        assert_eq!(resolve_window(None, None), (20, 0));
        assert_eq!(resolve_window(Some(2), Some(500)), (100, 100));
    }
}
