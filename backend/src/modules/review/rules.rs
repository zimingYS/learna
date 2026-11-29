//! 反馈模板映射与重排紧迫度分级纯函数（PRD §8.2）。
//!
//! 不同内容类型的反馈模板不同，但统一映射到 SM-2 的四档。

use crate::shared::enums::{ContentType, ReviewPerformance};

/// 校验某内容类型是否接受该反馈值。
///
/// PRD §8.2 四类模板：
/// - 记忆类（knowledge_point）：Again / Hard / Good / Easy 全支持
/// - 概念类（skill_point）：Again / Hard / Good / Easy 全支持
/// - 解题类：三级（Again / Good / Easy），Hard 不适用——但 v1 全部走四档简化
/// - 语言类（language_item）：Again / Hard / Good / Easy 全支持
///
/// v1 简化：所有内容类型统一接受四档反馈。
/// 解题类的三级模板留待 M08 错题接入后细分。
pub fn validate_feedback(_content_type: ContentType, _feedback: ReviewPerformance) -> bool {
    true
}

/// 重排建议的紧迫度分级。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Urgency {
    /// 逾期 > 7 天。
    High,
    /// 逾期 2–7 天。
    Medium,
    /// 逾期 1 天。
    Low,
}

/// 按逾期天数分级紧迫度（读侧计算，不写库）。
pub fn urgency_of(overdue_days: i64) -> Urgency {
    match overdue_days {
        d if d > 7 => Urgency::High,
        d if d >= 2 => Urgency::Medium,
        _ => Urgency::Low,
    }
}

/// 重排建议：按紧迫度给出建议新日期（距今天数）。
///
/// PRD §8.4「逾期后系统只生成重新安排建议，不自动改变用户日程」——
/// 这里只输出建议天数，由用户确认后才写 `next_review_at`。
pub fn reschedule_suggestion(urgency: Urgency) -> (i64, &'static str) {
    match urgency {
        Urgency::High => (1, "逾期较多，建议明天立即复习"),
        Urgency::Medium => (2, "逾期数天，建议两天内复习"),
        Urgency::Low => (3, "逾期一天，建议三天内复习"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_content_types_accept_all_feedback() {
        for ct in [
            ContentType::KnowledgePoint,
            ContentType::SkillPoint,
            ContentType::LanguageItem,
        ] {
            for fb in [
                ReviewPerformance::Again,
                ReviewPerformance::Hard,
                ReviewPerformance::Good,
                ReviewPerformance::Easy,
            ] {
                assert!(validate_feedback(ct, fb), "{ct:?} should accept {fb:?}");
            }
        }
    }

    #[test]
    fn urgency_thresholds() {
        assert_eq!(urgency_of(0), Urgency::Low);
        assert_eq!(urgency_of(1), Urgency::Low);
        assert_eq!(urgency_of(2), Urgency::Medium);
        assert_eq!(urgency_of(7), Urgency::Medium);
        assert_eq!(urgency_of(8), Urgency::High);
        assert_eq!(urgency_of(30), Urgency::High);
    }

    #[test]
    fn reschedule_suggestions_are_reasonable() {
        let (d_high, _) = reschedule_suggestion(Urgency::High);
        let (d_med, _) = reschedule_suggestion(Urgency::Medium);
        let (d_low, _) = reschedule_suggestion(Urgency::Low);
        // 紧迫度越高，建议复习越早
        assert!(d_high < d_med);
        assert!(d_med < d_low);
    }
}
