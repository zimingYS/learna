//! M02 Phase 2：项目调度配置的纯规则（标记窗口、目标上界、周期边界、冲突矩阵、风险判定）。
//!
//! 全部无 SQL 依赖，边界口径直接单测；service 只做持久化与事务编排。

use chrono::{DateTime, Datelike, Days, FixedOffset, NaiveDate, Utc};
use uuid::Uuid;

use crate::modules::project::scheduling_dto::SchedulingConflict;
use crate::shared::{
    AppError, AppResult, CommitmentMetricType, CommitmentPeriodType, PriorityMarkerType,
    PriorityOverrideStatus, ProjectEventType,
};

pub const MAX_NOTE_CHARS: usize = 500;

pub fn parse_marker_type(value: &str) -> AppResult<PriorityMarkerType> {
    match value.trim() {
        "this_week_focus" => Ok(PriorityMarkerType::ThisWeekFocus),
        "sprint" => Ok(PriorityMarkerType::Sprint),
        "minimum_commitment" => Ok(PriorityMarkerType::MinimumCommitment),
        "reduced_commitment" => Ok(PriorityMarkerType::ReducedCommitment),
        "paused_commitment" => Ok(PriorityMarkerType::PausedCommitment),
        other => Err(AppError::Validation(format!("未知临时标记类型: {other}"))),
    }
}

pub fn parse_override_status(value: &str) -> AppResult<PriorityOverrideStatus> {
    match value.trim() {
        "active" => Ok(PriorityOverrideStatus::Active),
        "expired" => Ok(PriorityOverrideStatus::Expired),
        "cancelled" => Ok(PriorityOverrideStatus::Cancelled),
        other => Err(AppError::Validation(format!("未知临时标记状态: {other}"))),
    }
}

pub fn parse_period_type(value: &str) -> AppResult<CommitmentPeriodType> {
    match value.trim() {
        "daily" => Ok(CommitmentPeriodType::Daily),
        "weekly" => Ok(CommitmentPeriodType::Weekly),
        "monthly" => Ok(CommitmentPeriodType::Monthly),
        other => Err(AppError::Validation(format!("未知投入保障周期: {other}"))),
    }
}

pub fn parse_metric_type(value: &str) -> AppResult<CommitmentMetricType> {
    match value.trim() {
        "learning_days" => Ok(CommitmentMetricType::LearningDays),
        "learning_minutes" => Ok(CommitmentMetricType::LearningMinutes),
        other => Err(AppError::Validation(format!("未知投入保障指标: {other}"))),
    }
}

pub fn parse_event_type(value: &str) -> AppResult<ProjectEventType> {
    match value.trim() {
        "created" => Ok(ProjectEventType::Created),
        "status_changed" => Ok(ProjectEventType::StatusChanged),
        "importance_changed" => Ok(ProjectEventType::ImportanceChanged),
        "deadline_changed" => Ok(ProjectEventType::DeadlineChanged),
        "module_toggled" => Ok(ProjectEventType::ModuleToggled),
        "priority_override_changed" => Ok(ProjectEventType::PriorityOverrideChanged),
        "commitment_rule_changed" => Ok(ProjectEventType::CommitmentRuleChanged),
        "archived" => Ok(ProjectEventType::Archived),
        "reopened" => Ok(ProjectEventType::Reopened),
        "deleted" => Ok(ProjectEventType::Deleted),
        other => Err(AppError::Validation(format!("未知项目事件类型: {other}"))),
    }
}

pub fn parse_datetime(value: &str) -> AppResult<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value.trim())
        .map(|value| value.with_timezone(&Utc))
        .map_err(|_| AppError::Validation("时间格式必须为 RFC 3339".to_string()))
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

pub fn ensure_marker_window(
    effective_from: DateTime<Utc>,
    effective_until: Option<DateTime<Utc>>,
) -> AppResult<()> {
    if let Some(until) = effective_until
        && until <= effective_from
    {
        return Err(AppError::Validation(
            "effective_until 必须晚于 effective_from".to_string(),
        ));
    }
    Ok(())
}

pub fn ensure_commitment_window(
    effective_from: NaiveDate,
    effective_until: Option<NaiveDate>,
) -> AppResult<()> {
    if let Some(until) = effective_until
        && until < effective_from
    {
        return Err(AppError::Validation(
            "effective_until 不能早于 effective_from".to_string(),
        ));
    }
    Ok(())
}

pub fn ensure_commitment_target(
    period_type: CommitmentPeriodType,
    metric_type: CommitmentMetricType,
    target_value: i32,
) -> AppResult<()> {
    if target_value <= 0 {
        return Err(AppError::Validation("target_value 必须大于 0".to_string()));
    }

    if metric_type == CommitmentMetricType::LearningDays {
        let upper = match period_type {
            CommitmentPeriodType::Daily => 1,
            CommitmentPeriodType::Weekly => 7,
            CommitmentPeriodType::Monthly => 31,
        };
        if target_value > upper {
            return Err(AppError::Validation(format!(
                "learning_days 目标值不能超过周期自然上界 {upper}"
            )));
        }
    }

    Ok(())
}

/// 中国时区（UTC+8）的今天；与 ADR-015 / M04 调度口径一致。
pub fn china_today() -> NaiveDate {
    let offset = FixedOffset::east_opt(8 * 3600).expect("UTC+8 是合法偏移");
    Utc::now().with_timezone(&offset).date_naive()
}

/// 周期边界：日=当天；周=周一至周日；月=自然月。
pub fn period_bounds(
    period_type: CommitmentPeriodType,
    today: NaiveDate,
) -> (NaiveDate, NaiveDate) {
    match period_type {
        CommitmentPeriodType::Daily => (today, today),
        CommitmentPeriodType::Weekly => {
            let days_from_monday = today.weekday().num_days_from_monday() as u64;
            let start = today - Days::new(days_from_monday);
            (start, start + Days::new(6))
        }
        CommitmentPeriodType::Monthly => {
            let start =
                NaiveDate::from_ymd_opt(today.year(), today.month(), 1).expect("月初日期一定合法");
            let next_month = if today.month() == 12 {
                NaiveDate::from_ymd_opt(today.year() + 1, 1, 1)
            } else {
                NaiveDate::from_ymd_opt(today.year(), today.month() + 1, 1)
            }
            .expect("下月月初日期一定合法");
            (start, next_month - Days::new(1))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProgressRisk {
    pub elapsed_days: i64,
    pub total_days: i64,
    pub risk: &'static str,
}

/// 风险判定：完成进度明显落后于时间进度即 `at_risk`；已达标即 `met`。
pub fn evaluate_progress(
    period_start: NaiveDate,
    period_end: NaiveDate,
    target_value: i32,
    achieved_value: i64,
    today: NaiveDate,
) -> ProgressRisk {
    let total_days = (period_end - period_start).num_days() + 1;
    let elapsed_days = if today < period_start {
        0
    } else if today > period_end {
        total_days
    } else {
        (today - period_start).num_days() + 1
    };

    if achieved_value >= i64::from(target_value) {
        return ProgressRisk {
            elapsed_days,
            total_days,
            risk: "met",
        };
    }

    let achieved_ratio = achieved_value as f64 / f64::from(target_value);
    let elapsed_ratio = elapsed_days as f64 / total_days as f64;
    let risk = if today > period_end || achieved_ratio + 0.1 < elapsed_ratio {
        "at_risk"
    } else {
        "on_track"
    };

    ProgressRisk {
        elapsed_days,
        total_days,
        risk,
    }
}

/// 冲突检查所需的生效标记快照
#[derive(Debug, Clone, Copy)]
pub struct ActiveMarker {
    pub id: Uuid,
    pub marker_type: PriorityMarkerType,
}

/// 冲突检查所需的启用规则快照
#[derive(Debug, Clone, Copy)]
pub struct ActiveRule {
    pub id: Uuid,
}

fn conflict(kind: &str, message: &str, related_type: &str, related_id: Uuid) -> SchedulingConflict {
    SchedulingConflict {
        kind: kind.to_string(),
        message: message.to_string(),
        related_type: related_type.to_string(),
        related_id,
    }
}

fn marker_pair_conflict(
    new_type: PriorityMarkerType,
    existing_type: PriorityMarkerType,
    existing_id: Uuid,
) -> Option<SchedulingConflict> {
    use PriorityMarkerType as M;

    let (kind, message) = match (new_type, existing_type) {
        (M::PausedCommitment, M::ThisWeekFocus) => {
            ("paused_vs_focus", "暂停投入与本周重点冲突，请确认或调整")
        }
        (M::PausedCommitment, M::Sprint) => {
            ("paused_vs_sprint", "暂停投入与冲刺项目冲突，请确认或调整")
        }
        (M::PausedCommitment, M::MinimumCommitment) => {
            ("paused_vs_minimum", "暂停投入与最低投入冲突，请确认或调整")
        }
        (M::MinimumCommitment, M::PausedCommitment) => {
            ("minimum_vs_paused", "最低投入与暂停投入冲突，请确认或调整")
        }
        (M::Sprint, M::ReducedCommitment) => {
            ("sprint_vs_reduced", "冲刺项目与降低投入冲突，请确认或调整")
        }
        (M::Sprint, M::PausedCommitment) => {
            ("sprint_vs_paused", "冲刺项目与暂停投入冲突，请确认或调整")
        }
        (M::ReducedCommitment, M::Sprint) => {
            ("reduced_vs_sprint", "降低投入与冲刺项目冲突，请确认或调整")
        }
        (M::ThisWeekFocus, M::PausedCommitment) => {
            ("focus_vs_paused", "本周重点与暂停投入冲突，请确认或调整")
        }
        _ => return None,
    };

    Some(conflict(kind, message, "priority_override", existing_id))
}

/// 新建 / 修改某个标记时，与现有生效标记和启用规则比较。
pub fn conflicts_for_marker(
    new_type: PriorityMarkerType,
    updating_id: Option<Uuid>,
    markers: &[ActiveMarker],
    rules: &[ActiveRule],
) -> Vec<SchedulingConflict> {
    let mut conflicts = Vec::new();

    for marker in markers {
        if Some(marker.id) == updating_id {
            continue;
        }
        if let Some(conflict) = marker_pair_conflict(new_type, marker.marker_type, marker.id) {
            conflicts.push(conflict);
        }
    }

    if new_type == PriorityMarkerType::PausedCommitment {
        for rule in rules {
            conflicts.push(conflict(
                "paused_vs_commitment_rule",
                "暂停投入与启用中的投入保障规则冲突，请确认或调整",
                "commitment_rule",
                rule.id,
            ));
        }
    }

    dedupe(conflicts)
}

/// 新建 / 修改投入保障规则时，与暂停投入标记的冲突。
pub fn conflicts_for_rule(markers: &[ActiveMarker]) -> Vec<SchedulingConflict> {
    markers
        .iter()
        .filter(|marker| marker.marker_type == PriorityMarkerType::PausedCommitment)
        .map(|marker| {
            conflict(
                "paused_vs_commitment_rule",
                "投入保障规则与暂停投入冲突，请确认或调整",
                "priority_override",
                marker.id,
            )
        })
        .collect()
}

/// 当前全部冲突（列表页展示用）。
pub fn current_conflicts(
    markers: &[ActiveMarker],
    rules: &[ActiveRule],
) -> Vec<SchedulingConflict> {
    let mut conflicts = Vec::new();
    for marker in markers {
        conflicts.extend(conflicts_for_marker(
            marker.marker_type,
            Some(marker.id),
            markers,
            rules,
        ));
    }
    dedupe(conflicts)
}

fn dedupe(conflicts: Vec<SchedulingConflict>) -> Vec<SchedulingConflict> {
    let mut result: Vec<SchedulingConflict> = Vec::new();
    for conflict in conflicts {
        if !result.iter().any(|existing| {
            existing.kind == conflict.kind && existing.related_id == conflict.related_id
        }) {
            result.push(conflict);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn parses_known_marker_types_and_rejects_unknown() {
        assert_eq!(
            parse_marker_type("this_week_focus").unwrap(),
            PriorityMarkerType::ThisWeekFocus
        );
        assert!(parse_marker_type("unknown").is_err());
    }

    #[test]
    fn marker_window_requires_until_after_from() {
        let from = parse_datetime("2026-12-01T00:00:00+08:00").unwrap();
        assert!(ensure_marker_window(from, Some(from)).is_err());
        assert!(ensure_marker_window(from, None).is_ok());
    }

    #[test]
    fn commitment_target_respects_natural_bounds() {
        assert!(
            ensure_commitment_target(
                CommitmentPeriodType::Weekly,
                CommitmentMetricType::LearningDays,
                7
            )
            .is_ok()
        );
        assert!(
            ensure_commitment_target(
                CommitmentPeriodType::Weekly,
                CommitmentMetricType::LearningDays,
                8
            )
            .is_err()
        );
        assert!(
            ensure_commitment_target(
                CommitmentPeriodType::Daily,
                CommitmentMetricType::LearningMinutes,
                1441
            )
            .is_ok()
        );
        assert!(
            ensure_commitment_target(
                CommitmentPeriodType::Daily,
                CommitmentMetricType::LearningDays,
                0
            )
            .is_err()
        );
    }

    #[test]
    fn period_bounds_use_monday_and_natural_month() {
        // 2026-12-01 是周二
        let today = date(2026, 12, 1);
        assert_eq!(
            period_bounds(CommitmentPeriodType::Weekly, today),
            (date(2026, 11, 30), date(2026, 12, 6))
        );
        assert_eq!(
            period_bounds(CommitmentPeriodType::Monthly, today),
            (date(2026, 12, 1), date(2026, 12, 31))
        );
        assert_eq!(
            period_bounds(CommitmentPeriodType::Daily, today),
            (today, today)
        );
    }

    #[test]
    fn progress_risk_compares_time_and_achievement() {
        let start = date(2026, 12, 1);
        let end = date(2026, 12, 7);

        let met = evaluate_progress(start, end, 100, 120, date(2026, 12, 3));
        assert_eq!(met.risk, "met");
        assert_eq!((met.elapsed_days, met.total_days), (3, 7));

        let on_track = evaluate_progress(start, end, 100, 45, date(2026, 12, 3));
        assert_eq!(on_track.risk, "on_track");

        let at_risk = evaluate_progress(start, end, 100, 5, date(2026, 12, 6));
        assert_eq!(at_risk.risk, "at_risk");

        let expired = evaluate_progress(start, end, 100, 50, date(2026, 12, 8));
        assert_eq!(expired.risk, "at_risk");
        assert_eq!(expired.elapsed_days, 7);
    }

    #[test]
    fn conflict_matrix_covers_pause_and_sprint() {
        let paused_id = Uuid::new_v4();
        let sprint_id = Uuid::new_v4();
        let rule_id = Uuid::new_v4();

        let markers = vec![
            ActiveMarker {
                id: paused_id,
                marker_type: PriorityMarkerType::PausedCommitment,
            },
            ActiveMarker {
                id: sprint_id,
                marker_type: PriorityMarkerType::Sprint,
            },
        ];
        let rules = vec![ActiveRule { id: rule_id }];

        let conflicts =
            conflicts_for_marker(PriorityMarkerType::PausedCommitment, None, &markers, &rules);
        assert!(conflicts.iter().any(|c| c.kind == "paused_vs_sprint"));
        assert!(
            conflicts
                .iter()
                .any(|c| c.kind == "paused_vs_commitment_rule" && c.related_id == rule_id)
        );

        let sprint_conflicts = conflicts_for_marker(
            PriorityMarkerType::Sprint,
            None,
            &[ActiveMarker {
                id: paused_id,
                marker_type: PriorityMarkerType::PausedCommitment,
            }],
            &[],
        );
        assert!(
            sprint_conflicts
                .iter()
                .any(|c| c.kind == "sprint_vs_paused")
        );
    }
}
