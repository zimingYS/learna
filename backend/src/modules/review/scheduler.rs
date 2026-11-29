//! 间隔计算纯函数（SM-2 简化版，`algorithm_version = "sm2-lite-v1"`）。
//!
//! 不碰 SQL、不碰时间——只接受输入状态 + 反馈，输出新状态。
//! 替换算法时新建版本号，不改本文件。

use crate::shared::enums::ReviewPerformance;

pub const ALGORITHM_VERSION: &str = "sm2-lite-v1";

/// 调度器当前状态（与 `review_items` 的调度列对应）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SchedulerState {
    pub repetition_count: i32,
    pub ease_factor: f64,
    pub interval_seconds: i64,
}

/// 调度器输出：新状态 + 下次复习距今秒数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SchedulerOutput {
    pub new_state: SchedulerState,
    pub next_interval_seconds: i64,
}

const ONE_DAY_SECONDS: i64 = 86_400;
const MIN_EASE: f64 = 1.3;
const MAX_EASE: f64 = 3.0;

/// SM-2 简化版：输入当前状态 + 反馈 → 输出新状态与下次间隔。
///
/// 映射规则（ADR-012 D2）：
/// - `again`：重复计数归零，间隔复位 1 天，ease −0.2（不低于 1.3）
/// - `hard`：间隔 ×1.2，ease −0.15
/// - `good`：首日 1 天、次日 6 天、之后 ×ease；ease 不变
/// - `easy`：首日 4 天、之后 ×(ease+0.3)；ease +0.15（不超过 3.0）
pub fn next(state: &SchedulerState, feedback: ReviewPerformance) -> SchedulerOutput {
    match feedback {
        ReviewPerformance::Again => {
            let new_ease = (state.ease_factor - 0.2).max(MIN_EASE);
            let new_state = SchedulerState {
                repetition_count: 0,
                ease_factor: new_ease,
                interval_seconds: ONE_DAY_SECONDS,
            };
            SchedulerOutput {
                new_state,
                next_interval_seconds: ONE_DAY_SECONDS,
            }
        }
        ReviewPerformance::Hard => {
            let new_interval =
                ((state.interval_seconds as f64 * 1.2).round() as i64).max(ONE_DAY_SECONDS);
            let new_ease = (state.ease_factor - 0.15).max(MIN_EASE);
            let new_state = SchedulerState {
                repetition_count: state.repetition_count + 1,
                ease_factor: new_ease,
                interval_seconds: new_interval,
            };
            SchedulerOutput {
                new_state,
                next_interval_seconds: new_interval,
            }
        }
        ReviewPerformance::Good => {
            let new_interval = match state.repetition_count {
                0 => ONE_DAY_SECONDS,
                1 => ONE_DAY_SECONDS * 6,
                _ => (state.interval_seconds as f64 * state.ease_factor).round() as i64,
            };
            let new_state = SchedulerState {
                repetition_count: state.repetition_count + 1,
                ease_factor: state.ease_factor,
                interval_seconds: new_interval,
            };
            SchedulerOutput {
                new_state,
                next_interval_seconds: new_interval,
            }
        }
        ReviewPerformance::Easy => {
            let new_interval = match state.repetition_count {
                0 => ONE_DAY_SECONDS * 4,
                _ => (state.interval_seconds as f64 * (state.ease_factor + 0.3)).round() as i64,
            };
            let new_ease = (state.ease_factor + 0.15).min(MAX_EASE);
            let new_state = SchedulerState {
                repetition_count: state.repetition_count + 1,
                ease_factor: new_ease,
                interval_seconds: new_interval,
            };
            SchedulerOutput {
                new_state,
                next_interval_seconds: new_interval,
            }
        }
    }
}

/// 初始调度状态：ease 2.5、间隔 0、重复 0。
pub fn initial_state() -> SchedulerState {
    SchedulerState {
        repetition_count: 0,
        ease_factor: 2.5,
        interval_seconds: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(rep: i32, ease: f64, interval: i64) -> SchedulerState {
        SchedulerState {
            repetition_count: rep,
            ease_factor: ease,
            interval_seconds: interval,
        }
    }

    #[test]
    fn again_resets_to_one_day() {
        let out = next(&s(5, 2.5, 30 * 86_400), ReviewPerformance::Again);
        assert_eq!(out.new_state.repetition_count, 0);
        assert_eq!(out.next_interval_seconds, 86_400);
        assert!((out.new_state.ease_factor - 2.3).abs() < 0.01);
    }

    #[test]
    fn again_ease_never_below_min() {
        let out = next(&s(1, 1.35, 86_400), ReviewPerformance::Again);
        assert!((out.new_state.ease_factor - 1.3).abs() < 0.01);
    }

    #[test]
    fn hard_multiplies_by_1_2() {
        let out = next(&s(2, 2.5, 6 * 86_400), ReviewPerformance::Hard);
        // 6天 × 1.2 = 7.2天
        assert_eq!(
            out.next_interval_seconds,
            (6.0_f64 * 86_400.0 * 1.2).round() as i64
        );
        assert!((out.new_state.ease_factor - 2.35).abs() < 0.01);
        assert_eq!(out.new_state.repetition_count, 3);
    }

    #[test]
    fn good_first_review_is_one_day() {
        let out = next(&initial_state(), ReviewPerformance::Good);
        assert_eq!(out.next_interval_seconds, 86_400);
        assert_eq!(out.new_state.repetition_count, 1);
    }

    #[test]
    fn good_second_review_is_six_days() {
        let out = next(&s(1, 2.5, 86_400), ReviewPerformance::Good);
        assert_eq!(out.next_interval_seconds, 86_400 * 6);
    }

    #[test]
    fn good_subsequent_multiplies_by_ease() {
        let out = next(&s(2, 2.5, 6 * 86_400), ReviewPerformance::Good);
        assert_eq!(
            out.next_interval_seconds,
            (6.0_f64 * 86_400.0 * 2.5).round() as i64
        );
    }

    #[test]
    fn easy_first_review_is_four_days() {
        let out = next(&initial_state(), ReviewPerformance::Easy);
        assert_eq!(out.next_interval_seconds, 86_400 * 4);
        assert!((out.new_state.ease_factor - 2.65).abs() < 0.01);
    }

    #[test]
    fn easy_ease_capped_at_max() {
        let out = next(&s(5, 2.95, 30 * 86_400), ReviewPerformance::Easy);
        assert!((out.new_state.ease_factor - 3.0).abs() < 0.01);
    }

    #[test]
    fn good_sequence_grows_interval() {
        let mut state = initial_state();
        let mut last_interval = 0i64;
        for _ in 0..5 {
            let out = next(&state, ReviewPerformance::Good);
            assert!(out.next_interval_seconds > last_interval);
            last_interval = out.next_interval_seconds;
            state = out.new_state;
        }
    }

    #[test]
    fn again_then_good_recovers() {
        let mut state = initial_state();
        // 连续 good 建立间隔
        for _ in 0..3 {
            state = next(&state, ReviewPerformance::Good).new_state;
        }
        let before_again = state.interval_seconds;
        assert!(before_again > 86_400);
        // again 复位
        state = next(&state, ReviewPerformance::Again).new_state;
        assert_eq!(state.interval_seconds, 86_400);
        assert_eq!(state.repetition_count, 0);
        // 再 good 从 1 天起步
        let out = next(&state, ReviewPerformance::Good);
        assert_eq!(out.next_interval_seconds, 86_400);
    }
}
