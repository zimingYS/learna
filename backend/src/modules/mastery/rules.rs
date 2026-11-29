//! M06 评价规则：等级校验、认定投影、证据充分程度与系统评价的纯函数。
//!
//! 全部是纯函数，边界可直接单测。阈值常量均引用 ADR-011 对应条目——ADR 仍是
//! **草案（推荐值待用户确认）**，改动只应发生在 ADR 里，代码跟随之。

use uuid::Uuid;

use crate::shared::{
    AppError, AppResult, ContentType, DisagreementStatus, EvidenceAdequacy, ProjectContentStatus,
};

/// 评价来源（写入 `assessment_method`）。
///
/// 自评与确认是一阶段就有的值；阶段二由算法写 `system_level` 时是 `rule:<版本>` /
/// `ai:<模型名>`（ADR-011 D8），因此该列保持自由文本而非枚举——版本号与模型名
/// 不该逼着改代码。
pub const METHOD_SELF_REPORT: &str = "self_report";
pub const METHOD_USER_CONFIRM: &str = "user_confirm";
/// 规则引擎系统评价的 method 标签（ADR-011 D8）；版本号跟随 ADR-011 判定规则
pub const METHOD_SYSTEM_RULE: &str = "rule:mastery-v1";

pub const MIN_LEVEL: i16 = 0;
pub const MAX_LEVEL: i16 = 4;

/// 单条评价理由上限；超限报 422 而不是静默截断——用户写的理由被悄悄砍掉比报错更糟
pub const MAX_REASON_CHARS: usize = 2000;

/// 单条评价可关联的证据条数上限；证据是佐证不是附件堆，超量说明该拆分评价
pub const MAX_EVIDENCE_PER_ASSESSMENT: usize = 20;

/// `assessment_method` 列长上限（DB CHECK 同值）；`ai:<模型名>` 截断到此
pub const MAX_METHOD_CHARS: usize = 80;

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

/// 证据信号（ADR-011 D2）：五路计数，由 `evidence_scan` 从真实学习记录汇总而来。
///
/// 时长与「距上次学习间隔」刻意不在其中——时长不能证明掌握（任务书二.2），
/// 间隔不能扣分（任务书约束 6「未复习 ≠ 遗忘」）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EvidenceSignals {
    /// 客观结果证据数（`test_result`；M08 接入后并入练习判分，见 `evidence_scan`）
    pub objective_count: i64,
    /// `contribution_type = 'practiced'` 的去重活动数
    pub practice_sessions: i64,
    /// 去重活动数（primary/covered/practiced 均计）
    pub session_count: i64,
    /// 去重活跃天数
    pub active_days: i64,
    /// 关联证据总数（三类合计）
    pub evidence_count: i64,
}

/// 证据充分程度四级（ADR-011 D2，自上而下首条命中）。
pub fn assess_adequacy(signals: EvidenceSignals) -> EvidenceAdequacy {
    if signals.objective_count >= 2 && signals.active_days >= 5 {
        return EvidenceAdequacy::Sufficient;
    }
    if signals.objective_count >= 1 || (signals.practice_sessions >= 2 && signals.active_days >= 3)
    {
        return EvidenceAdequacy::FairlySufficient;
    }
    if signals.session_count >= 2 || signals.evidence_count >= 3 {
        return EvidenceAdequacy::Limited;
    }
    EvidenceAdequacy::Insufficient
}

/// L3/L2/L1 分数门槛（ADR-011 D3，按内容类型）。
///
/// 三类模板差异来自 PRD §10.3：skill 重「独立完成/稳定性」故 L3 门槛最高，
/// language 是应用型取中值，knowledge 重覆盖与客观验证。
pub fn thresholds(content_type: ContentType) -> (i64, i64, i64) {
    match content_type {
        ContentType::KnowledgePoint => (12, 7, 3),
        ContentType::SkillPoint => (14, 8, 3),
        ContentType::LanguageItem => (13, 8, 3),
    }
}

/// 系统评价的判定结果。`level = None` 即「证据不足，不产出等级」（任务书约束 9）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemVerdict {
    pub level: Option<i16>,
    pub score: i64,
    pub adequacy: EvidenceAdequacy,
}

/// 由证据信号判定系统评价等级（ADR-011 D3）。
///
/// 顺序：先算基础分 → 套证据上限（硬约束，先于分数生效）→ L1 下限托底。
/// **L4 不产出**：迁移证据在 M08/M09，未接入前产出 L4 就是虚构（任务书约束 8）。
pub fn score_level(signals: EvidenceSignals, content_type: ContentType) -> SystemVerdict {
    let adequacy = assess_adequacy(signals);

    // 证据上限（ADR-011 D3）：insufficient 直接不产出，其余封顶
    let cap = match adequacy {
        EvidenceAdequacy::Insufficient => {
            return SystemVerdict {
                level: None,
                score: 0,
                adequacy,
            };
        }
        EvidenceAdequacy::Limited => 2,
        EvidenceAdequacy::FairlySufficient | EvidenceAdequacy::Sufficient => 3,
    };

    let score = 2 * signals.objective_count.min(3)
        + 2 * signals.practice_sessions.min(3)
        + signals.session_count.min(5)
        + signals.active_days.min(5);

    let (l3, l2, l1) = thresholds(content_type);
    let mut level = if score >= l3 {
        3
    } else if score >= l2 {
        2
    } else if score >= l1 {
        1
    } else {
        0
    };

    // L3「独立、稳定完成典型任务」需要客观验证；fairly 档可能靠实做堆出来（obj=0）
    if level == 3 && signals.objective_count == 0 {
        level = 2;
    }

    // L1 下限托底：有客观结果或有实做就不该断言「尚未形成有效掌握证据」（ADR-011 D3）
    if level == 0 && (signals.objective_count >= 1 || signals.practice_sessions >= 1) {
        level = 1;
    }

    level = level.min(cap);
    SystemVerdict {
        level: Some(level),
        score,
        adequacy,
    }
}

/// 分歧三档（ADR-011 D6）：|自评 − 系统| 0→none、1→mild、≥2→significant。
///
/// 两侧都有值才计算；快照时点计算、冻结存档——之后自评再变不回写旧分歧。
pub fn disagreement(
    self_level: Option<i16>,
    system_level: Option<i16>,
) -> Option<DisagreementStatus> {
    let (Some(self_level), Some(system_level)) = (self_level, system_level) else {
        return None;
    };
    match (self_level - system_level).abs() {
        0 => Some(DisagreementStatus::None),
        1 => Some(DisagreementStatus::Mild),
        _ => Some(DisagreementStatus::Significant),
    }
}

/// AI 建议等级的业务规则二次校验（ADR-011 D8）。
///
/// Python 已做 Schema 强校验，但「等级是否超过证据上限」「L3 有没有客观验证」
/// 是业务规则，只有 Rust 知道。任一不过 → 按上游错误（502）整体拒绝，
/// **不静默截断**——把 L4 砍成 L3 再落行，等于替模型圆谎。
///
/// 返回通过校验的等级；`suggested_level = None` 由调用方按「证据不足」处理。
pub fn validate_ai_level(
    suggested: i16,
    confidence: Option<f64>,
    signals: EvidenceSignals,
) -> AppResult<i16> {
    ensure_level(suggested)?;

    if let Some(confidence) = confidence {
        if !(0.0..=1.0).contains(&confidence) {
            return Err(AppError::Upstream(format!(
                "AI 可信度 {confidence} 超出 0–1 范围"
            )));
        }
    }

    let adequacy = assess_adequacy(signals);
    let cap = match adequacy {
        // insufficient 在调用 AI 前已短路，走到这里说明上游逻辑漏了
        EvidenceAdequacy::Insufficient => {
            return Err(AppError::Upstream(
                "证据不足仍收到 AI 建议等级，拒绝落行".to_string(),
            ));
        }
        EvidenceAdequacy::Limited => 2,
        EvidenceAdequacy::FairlySufficient | EvidenceAdequacy::Sufficient => 3,
    };

    if suggested > cap {
        return Err(AppError::Upstream(format!(
            "AI 建议等级 L{suggested} 超过证据充分程度 {} 允许的上限 L{cap}",
            adequacy
        )));
    }

    // L3「独立稳定完成」需要客观验证——AI 不得只凭学习记录给 L3（任务书二.2）
    if suggested == 3 && signals.objective_count == 0 {
        return Err(AppError::Upstream(
            "AI 建议 L3 但没有任何客观结果证据，违反判定约束".to_string(),
        ));
    }

    Ok(suggested)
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

    fn signals(
        objective: i64,
        practice: i64,
        sessions: i64,
        days: i64,
        evidence: i64,
    ) -> EvidenceSignals {
        EvidenceSignals {
            objective_count: objective,
            practice_sessions: practice,
            session_count: sessions,
            active_days: days,
            evidence_count: evidence,
        }
    }

    #[test]
    fn adequacy_four_levels_are_top_down() {
        // 全零 → 不足
        assert_eq!(
            assess_adequacy(signals(0, 0, 0, 0, 0)),
            EvidenceAdequacy::Insufficient
        );
        // 有记录无客观支撑 → 有限
        assert_eq!(
            assess_adequacy(signals(0, 1, 2, 1, 3)),
            EvidenceAdequacy::Limited
        );
        // 单条客观结果即可到较充分（比「跨天实做」更早命中）
        assert_eq!(
            assess_adequacy(signals(1, 0, 1, 1, 1)),
            EvidenceAdequacy::FairlySufficient
        );
        // 跨天实做路径
        assert_eq!(
            assess_adequacy(signals(0, 2, 2, 3, 2)),
            EvidenceAdequacy::FairlySufficient
        );
        // 客观 + 时间分布 → 充分
        assert_eq!(
            assess_adequacy(signals(2, 0, 2, 5, 4)),
            EvidenceAdequacy::Sufficient
        );
        // 客观够但天数差一点 → 不算充分
        assert_eq!(
            assess_adequacy(signals(2, 0, 2, 4, 4)),
            EvidenceAdequacy::FairlySufficient
        );
    }

    #[test]
    fn insufficient_signals_produce_no_level() {
        // 任务书约束 9：证据不足必须明确返回，不得强行给等级
        let verdict = score_level(signals(0, 0, 1, 1, 1), ContentType::KnowledgePoint);
        assert_eq!(verdict.level, None);
        assert_eq!(verdict.adequacy, EvidenceAdequacy::Insufficient);
    }

    #[test]
    fn limited_evidence_is_capped_at_l2() {
        // 分数够 L3 门槛但证据只有「有限」→ 封 L2
        // signals(0, 1, 5, 5, 3)：obj=0 无客观、practice=1 不到 fairly 门槛 → Limited
        // score = 0 + 2 + 5 + 5 = 12，knowledge L3≥12 → 原本 L3，被 cap 到 L2
        let verdict = score_level(signals(0, 1, 5, 5, 3), ContentType::KnowledgePoint);
        assert_eq!(verdict.adequacy, EvidenceAdequacy::Limited);
        assert_eq!(verdict.level, Some(2));
    }

    #[test]
    fn l3_requires_objective_evidence() {
        // 实做堆出来的高分（obj=0）不发 L3——「独立稳定完成」需要客观验证
        let verdict = score_level(signals(0, 3, 5, 5, 2), ContentType::SkillPoint);
        assert_eq!(verdict.adequacy, EvidenceAdequacy::FairlySufficient);
        assert_eq!(verdict.level, Some(2));

        // 补一条客观结果后按 skill 门槛（L3≥14）判 L3
        let verdict = score_level(signals(1, 3, 5, 5, 3), ContentType::SkillPoint);
        assert_eq!(verdict.level, Some(3));
    }

    #[test]
    fn thresholds_differ_by_content_type() {
        // score=12（2×2+2×2+2+2）：knowledge 到 L3（≥12）、language 差 1 分只到 L2（L3≥13）、skill 差 2 分（L3≥14）
        let s = signals(2, 2, 2, 2, 4);
        assert_eq!(score_level(s, ContentType::KnowledgePoint).level, Some(3));
        assert_eq!(score_level(s, ContentType::LanguageItem).level, Some(2));
        assert_eq!(score_level(s, ContentType::SkillPoint).level, Some(2));
    }

    #[test]
    fn single_objective_result_never_lands_l0() {
        // L1 下限托底：孤例 1 条客观结果按分数落 L0 不合理（ADR-011 D3）
        let verdict = score_level(signals(1, 0, 0, 0, 1), ContentType::KnowledgePoint);
        assert_eq!(verdict.level, Some(1));
    }

    #[test]
    fn l4_is_never_produced() {
        // 满格信号也只是 L3——迁移证据在 M08/M09，未接入前产出 L4 就是虚构
        let verdict = score_level(signals(3, 3, 5, 5, 20), ContentType::KnowledgePoint);
        assert_eq!(verdict.level, Some(3));
    }

    #[test]
    fn disagreement_needs_both_sides() {
        assert_eq!(
            disagreement(Some(2), Some(2)),
            Some(DisagreementStatus::None)
        );
        assert_eq!(
            disagreement(Some(3), Some(2)),
            Some(DisagreementStatus::Mild)
        );
        assert_eq!(
            disagreement(Some(1), Some(3)),
            Some(DisagreementStatus::Significant)
        );
        // 任一侧缺失 = 未比较，不是「一致」
        assert_eq!(disagreement(Some(2), None), None);
        assert_eq!(disagreement(None, Some(2)), None);
        assert_eq!(disagreement(None, None), None);
    }

    #[test]
    fn ai_level_rejected_when_it_exceeds_evidence_cap() {
        // limited 证据封 L2，AI 给 L3 → 整体拒绝（不静默截断）
        let err = validate_ai_level(3, Some(0.8), signals(0, 3, 5, 5, 3)).unwrap_err();
        assert!(err.to_string().contains("L3"));

        // sufficiently 证据也封 L3；给 L4 就是虚构迁移能力
        assert!(validate_ai_level(4, Some(0.9), signals(3, 3, 5, 5, 20)).is_err());
    }

    #[test]
    fn ai_l3_needs_objective_evidence() {
        // 实做堆出的高分也不许 AI 发 L3
        assert!(validate_ai_level(3, None, signals(0, 3, 5, 5, 2)).is_err());
        assert_eq!(
            validate_ai_level(3, None, signals(1, 3, 5, 5, 3)).unwrap(),
            3
        );
    }

    #[test]
    fn ai_confidence_and_level_bounds_are_checked() {
        assert!(validate_ai_level(2, Some(1.5), signals(1, 1, 2, 2, 3)).is_err());
        assert!(validate_ai_level(5, Some(0.5), signals(3, 3, 5, 5, 20)).is_err());
        assert!(validate_ai_level(-1, None, signals(3, 3, 5, 5, 20)).is_err());
    }
}
