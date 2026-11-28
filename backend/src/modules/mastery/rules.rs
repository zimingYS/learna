//! M06 评价规则：等级校验、认定投影与项目内容状态联动的纯函数。
//!
//! 全部是纯函数，边界可直接单测。**不含任何阈值**：L0–L4 的判定阈值与证据充分程度
//! 分级仍未定（PRD §18 第 7/8 项），阶段一只做用户自评，不产生系统评价。

use uuid::Uuid;

use crate::shared::{AppError, AppResult, ProjectContentStatus};

/// 评价来源（写入 `assessment_method`）。
///
/// 阶段一只有这两个值；阶段二由算法写 `system_level` 时会是 `rule:<版本>`，
/// 因此该列保持自由文本而非枚举——版本号不该逼着改代码。
pub const METHOD_SELF_REPORT: &str = "self_report";
pub const METHOD_USER_CONFIRM: &str = "user_confirm";

pub const MIN_LEVEL: i16 = 0;
pub const MAX_LEVEL: i16 = 4;

/// 单条评价理由上限；超限报 422 而不是静默截断——用户写的理由被悄悄砍掉比报错更糟
pub const MAX_REASON_CHARS: usize = 2000;

/// 单条评价可关联的证据条数上限；证据是佐证不是附件堆，超量说明该拆分评价
pub const MAX_EVIDENCE_PER_ASSESSMENT: usize = 20;

/// 掌握等级 0–4（PRD §7.1）
pub fn ensure_level(value: i16) -> AppResult<i16> {
    if !(MIN_LEVEL..=MAX_LEVEL).contains(&value) {
        return Err(AppError::Validation(format!(
            "掌握等级必须在 {MIN_LEVEL}–{MAX_LEVEL} 之间，收到 {value}"
        )));
    }
    Ok(value)
}

/// 只读字段被客户端提交时的统一拒绝。
///
/// 不用 `deny_unknown_fields`：axum 的 `JsonRejection` 会返回纯文本，破坏统一信封，
/// 前端拿不到 `request_id` 也拿不到可读原因。
pub fn reject_direct_write(field: &str, present: bool) -> AppResult<()> {
    if present {
        return Err(AppError::Validation(format!(
            "{field} 由服务端判定，不可由客户端提交"
        )));
    }
    Ok(())
}

/// 评价理由归一：trim → 空串转 `None` → 超长报错
///
/// 空串必须变 `None`：DB 的 CHECK 要求理由要么为空要么非空白，写进空串会让
/// 「有没有写理由」这个信号失真。
pub fn normalize_reason(value: Option<&str>) -> AppResult<Option<String>> {
    let Some(text) = value.map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(None);
    };

    let length = text.chars().count();
    if length > MAX_REASON_CHARS {
        return Err(AppError::Validation(format!(
            "评价理由最多 {MAX_REASON_CHARS} 字，收到 {length} 字"
        )));
    }

    Ok(Some(text.to_string()))
}

/// 证据 id 去重并限量；保持入参顺序，重复提交同一条证据不算错误
pub fn normalize_evidence_ids(ids: Vec<Uuid>) -> AppResult<Vec<Uuid>> {
    let mut unique: Vec<Uuid> = Vec::with_capacity(ids.len());
    for id in ids {
        if !unique.contains(&id) {
            unique.push(id);
        }
    }

    if unique.len() > MAX_EVIDENCE_PER_ASSESSMENT {
        return Err(AppError::Validation(format!(
            "单条评价最多关联 {MAX_EVIDENCE_PER_ASSESSMENT} 条证据，收到 {} 条",
            unique.len()
        )));
    }

    Ok(unique)
}

/// 评价之后对 `project_contents.current_status` 的动作
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusPlan {
    /// 不动（含「已经是 achieved」，避免反复刷新 `achieved_at`）
    Keep,
    /// 置 achieved，`achieved_at` 只在首次达成时写入
    Achieve,
    /// 从 achieved 退回 learning；`achieved_at` 保留为「曾经达成」的事实
    RevertToLearning,
}

/// 由认定等级推导项目内容状态（M06 §6）。
///
/// 三条规则按优先级排列：
/// 1. **`waived` 优先于自动判定**：放弃是用户的显式意志，自动算法不得把它翻回来；
/// 2. **目标为空则不推断**：没有目标就没有「达标」这回事，只能由用户显式宣告
///    （`declare_achieved`），这是「未设置目标掌握等级时不得自动推断达标」的落点；
/// 3. **有目标时才双向联动**：认定 ≥ 目标 → achieved；认定回落到目标以下 → 退回 learning。
///    回退方向依据 ERD §5.4 的 CHECK 注释（离开 achieved 时保留 `achieved_at`，
///    因为「曾经达成」是事实）——只升不降会让状态与认定等级长期互相矛盾。
pub fn plan_status(
    target: Option<i16>,
    recognized: i16,
    current: ProjectContentStatus,
    declared: bool,
) -> AppResult<StatusPlan> {
    if declared && target.is_some() {
        return Err(AppError::Validation(
            "该项目已设置目标掌握等级，达标由认定等级自动判定，不能显式置位".to_string(),
        ));
    }

    if current == ProjectContentStatus::Waived {
        return Ok(StatusPlan::Keep);
    }

    let Some(target) = target else {
        let plan = if declared && current != ProjectContentStatus::Achieved {
            StatusPlan::Achieve
        } else {
            StatusPlan::Keep
        };
        return Ok(plan);
    };

    if recognized >= target {
        return Ok(if current == ProjectContentStatus::Achieved {
            StatusPlan::Keep
        } else {
            StatusPlan::Achieve
        });
    }

    if current == ProjectContentStatus::Achieved {
        return Ok(StatusPlan::RevertToLearning);
    }

    Ok(StatusPlan::Keep)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(target: Option<i16>, recognized: i16, current: ProjectContentStatus) -> StatusPlan {
        plan_status(target, recognized, current, false).unwrap()
    }

    #[test]
    fn level_bounds_are_inclusive() {
        assert_eq!(ensure_level(0).unwrap(), 0);
        assert_eq!(ensure_level(4).unwrap(), 4);
        assert!(ensure_level(-1).is_err());
        assert!(ensure_level(5).is_err());
    }

    #[test]
    fn blank_reason_becomes_none() {
        assert_eq!(normalize_reason(None).unwrap(), None);
        assert_eq!(normalize_reason(Some("   ")).unwrap(), None);
        assert_eq!(
            normalize_reason(Some(" 换了三本教材 ")).unwrap().as_deref(),
            Some("换了三本教材")
        );
    }

    #[test]
    fn overlong_reason_is_rejected_not_truncated() {
        let text = "理".repeat(MAX_REASON_CHARS + 1);
        let error = normalize_reason(Some(&text)).unwrap_err().to_string();
        assert!(error.contains("2000"));

        let exact = "理".repeat(MAX_REASON_CHARS);
        assert!(normalize_reason(Some(&exact)).is_ok());
    }

    #[test]
    fn evidence_ids_are_deduped_and_capped() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        assert_eq!(
            normalize_evidence_ids(vec![a, b, a]).unwrap(),
            vec![a, b],
            "重复提交同一条证据应去重且保持首次出现的顺序"
        );

        let too_many: Vec<Uuid> = (0..=MAX_EVIDENCE_PER_ASSESSMENT)
            .map(|_| Uuid::new_v4())
            .collect();
        assert!(normalize_evidence_ids(too_many).is_err());
    }

    #[test]
    fn achieved_when_recognized_reaches_target() {
        assert_eq!(
            plan(Some(3), 3, ProjectContentStatus::Learning),
            StatusPlan::Achieve
        );
        assert_eq!(
            plan(Some(3), 4, ProjectContentStatus::NotStarted),
            StatusPlan::Achieve
        );
        // 已经是 achieved 时幂等，不重复写 achieved_at
        assert_eq!(
            plan(Some(3), 3, ProjectContentStatus::Achieved),
            StatusPlan::Keep
        );
    }

    #[test]
    fn stays_learning_below_target() {
        assert_eq!(
            plan(Some(4), 3, ProjectContentStatus::Learning),
            StatusPlan::Keep
        );
        assert_eq!(
            plan(Some(1), 0, ProjectContentStatus::NotStarted),
            StatusPlan::Keep
        );
    }

    #[test]
    fn drops_out_of_achieved_when_level_falls_below_target() {
        assert_eq!(
            plan(Some(4), 2, ProjectContentStatus::Achieved),
            StatusPlan::RevertToLearning
        );
    }

    #[test]
    fn no_target_never_infers_achievement() {
        // 关键一条：没目标时哪怕自评 L4 也不自动达标（必须显式宣告）
        assert_eq!(
            plan(None, 4, ProjectContentStatus::Learning),
            StatusPlan::Keep
        );
        assert_eq!(
            plan_status(None, 4, ProjectContentStatus::Learning, true).unwrap(),
            StatusPlan::Achieve
        );
        // 已经是 achieved 时再宣告是幂等的
        assert_eq!(
            plan_status(None, 4, ProjectContentStatus::Achieved, true).unwrap(),
            StatusPlan::Keep
        );
    }

    #[test]
    fn explicit_achievement_is_rejected_when_target_exists() {
        assert!(plan_status(Some(3), 1, ProjectContentStatus::Learning, true).is_err());
    }

    #[test]
    fn waived_is_never_overwritten_by_automation() {
        assert_eq!(
            plan(Some(1), 4, ProjectContentStatus::Waived),
            StatusPlan::Keep
        );
        assert_eq!(
            plan(None, 4, ProjectContentStatus::Waived),
            StatusPlan::Keep
        );
        assert_eq!(
            plan_status(None, 2, ProjectContentStatus::Waived, true).unwrap(),
            StatusPlan::Keep
        );
    }
}
