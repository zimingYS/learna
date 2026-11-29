//! 复习资格判定纯函数（PRD §8.1）。
//!
//! 不碰 SQL、不碰时间——只接受输入事实，输出是否可建队列项。
//! 「资格」与「管理状态」是两件事：本文件只管前者。

use crate::shared::enums::{ContentType, ReviewType};

/// 资格判定的输入事实。
#[derive(Debug, Clone, Copy)]
pub struct EligibilityInput {
    pub content_type: ContentType,
    pub review_type: ReviewType,
    /// 该内容是否有至少一条已完成的 LearningSession（M05）。
    pub has_completed_session: bool,
    /// 该内容的当前认定等级（M06），L0 有特殊策略。
    pub recognized_level: Option<i16>,
}

/// 资格判定结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eligibility {
    /// 可以创建/保持自动复习队列项。
    Eligible,
    /// 尚未完成首次学习会话，不能建队列（PRD §8.1）。
    NeedsFirstSession,
    /// L0 内容不进普通自动复习队列（PRD §8.1「不与普通复习队列混为一谈」）。
    /// 用户仍可手动创建 `review_type = manual` 的队列项。
    L0Special,
    /// 该复习类型暂不支持（如 `wrong_question` 等 M08）。
    UnsupportedType,
}

/// 判断内容是否有资格进入自动复习队列。
///
/// 规则（PRD §8.1）：
/// 1. `wrong_question` 类型等 M08 接入，当前返回 `UnsupportedType`
/// 2. 首次学习会话完成前不建队列项（`NeedsFirstSession`）
/// 3. L0（`recognized_level = Some(0)`）走独立策略，不进普通队列
/// 4. 其余情况 `Eligible`
pub fn check(input: &EligibilityInput) -> Eligibility {
    // wrong_question 等 M08 错题模型
    if input.review_type == ReviewType::WrongQuestion {
        return Eligibility::UnsupportedType;
    }

    // 首次会话门槛：没有完成的学习活动就没有复习对象
    if !input.has_completed_session {
        return Eligibility::NeedsFirstSession;
    }

    // L0 独立策略：不进普通自动复习
    if input.recognized_level == Some(0) && input.review_type == ReviewType::SpacedRepetition {
        return Eligibility::L0Special;
    }

    Eligibility::Eligible
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(
        ct: ContentType,
        rt: ReviewType,
        has_session: bool,
        level: Option<i16>,
    ) -> EligibilityInput {
        EligibilityInput {
            content_type: ct,
            review_type: rt,
            has_completed_session: has_session,
            recognized_level: level,
        }
    }

    #[test]
    fn no_session_means_needs_first_session() {
        assert_eq!(
            check(&input(
                ContentType::KnowledgePoint,
                ReviewType::SpacedRepetition,
                false,
                Some(2)
            )),
            Eligibility::NeedsFirstSession
        );
    }

    #[test]
    fn completed_session_with_level_makes_eligible() {
        assert_eq!(
            check(&input(
                ContentType::KnowledgePoint,
                ReviewType::SpacedRepetition,
                true,
                Some(2)
            )),
            Eligibility::Eligible
        );
    }

    #[test]
    fn l0_gets_special_handling() {
        assert_eq!(
            check(&input(
                ContentType::KnowledgePoint,
                ReviewType::SpacedRepetition,
                true,
                Some(0)
            )),
            Eligibility::L0Special
        );
    }

    #[test]
    fn l0_manual_review_still_allowed() {
        assert_eq!(
            check(&input(
                ContentType::KnowledgePoint,
                ReviewType::Manual,
                true,
                Some(0)
            )),
            Eligibility::Eligible
        );
    }

    #[test]
    fn wrong_question_is_unsupported() {
        assert_eq!(
            check(&input(
                ContentType::KnowledgePoint,
                ReviewType::WrongQuestion,
                true,
                Some(2)
            )),
            Eligibility::UnsupportedType
        );
    }

    #[test]
    fn no_level_yet_is_eligible() {
        // 还没做过掌握度评价 → 不是 L0，正常进队列
        assert_eq!(
            check(&input(
                ContentType::SkillPoint,
                ReviewType::SpacedRepetition,
                true,
                None
            )),
            Eligibility::Eligible
        );
    }
}
