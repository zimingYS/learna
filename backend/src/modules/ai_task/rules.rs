//! AI 分析的入参校验与取数限量。
//!
//! 限量不是性能优化，是安全与质量的硬约束：
//! 整库 dump 给模型既超上下文窗口，也违背数据最小化（PRD §12.4）。
//! 全部是纯函数，边界可直接单测。

use crate::shared::{AiAnalysisType, AppError, AppResult};

pub const DEFAULT_PERIOD_DAYS: i32 = 30;
pub const MIN_PERIOD_DAYS: i32 = 1;
pub const MAX_PERIOD_DAYS: i32 = 365;

/// 单次送入模型的条数上限；超出时按时间倒序截断，并在响应里标记 `truncated`
pub const MAX_SESSIONS: i64 = 30;
pub const MAX_CONTENTS: i64 = 40;
pub const MAX_EVIDENCE: i64 = 20;
pub const MAX_TASKS: i64 = 20;

/// 项目级结构上下文的上限；目标/阶段/掌握/复习/成果都按项目过滤后限量
pub const MAX_PROJECT_GOALS: i64 = 20;
pub const MAX_PROJECT_STAGES: i64 = 30;
pub const MAX_PROJECT_MASTERY: i64 = 30;
pub const MAX_PROJECT_REVIEWS: i64 = 30;
pub const MAX_PROJECT_ARTIFACTS: i64 = 20;

/// 单段文本送入模型前的字符上限（按字符不按字节，中文按 1 计）
pub const MAX_TEXT_CHARS: usize = 300;
pub const MAX_FOCUS_CHARS: usize = 200;

/// 与 [`AiAnalysisType`] 一一对应。
///
/// 单独列出来的用途有两个：生成 422 的候选项文案，以及新增类型时编译器
/// 不会提醒、但这行数组会成为代码审查的检查点。
pub const ANALYSIS_TYPES: [AiAnalysisType; 5] = [
    AiAnalysisType::SessionSummary,
    AiAnalysisType::ContentAnalysis,
    AiAnalysisType::ProblemAnalysis,
    AiAnalysisType::AchievementSummary,
    AiAnalysisType::NextSteps,
];

/// 解析分析类型；未知值转 422 并列出可选项（不做静默兜底）
pub fn parse_analysis_type(value: &str) -> AppResult<AiAnalysisType> {
    let trimmed = value.trim();

    ANALYSIS_TYPES
        .iter()
        .find(|item| item.as_str() == trimmed)
        .copied()
        .ok_or_else(|| {
            let options = ANALYSIS_TYPES
                .iter()
                .map(|item| item.as_str())
                .collect::<Vec<_>>()
                .join(" / ");
            AppError::Validation(format!("不支持的分析类型 {value}，可选：{options}"))
        })
}

/// 时间窗口；缺省 30 天，越界 422 而不是静默 clamp
pub fn resolve_period_days(value: Option<i32>) -> AppResult<i32> {
    let days = value.unwrap_or(DEFAULT_PERIOD_DAYS);

    if !(MIN_PERIOD_DAYS..=MAX_PERIOD_DAYS).contains(&days) {
        return Err(AppError::Validation(format!(
            "period_days 需在 {MIN_PERIOD_DAYS}~{MAX_PERIOD_DAYS} 之间，收到 {days}"
        )));
    }

    Ok(days)
}

/// 关注点：trim → 空转 None → 截断
pub fn normalize_focus(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| truncate(text, MAX_FOCUS_CHARS))
}

/// 学习文本归一：trim → 空转 None → 截断。
///
/// 空串必须变 `None` 而不是 `Some("")`：Python 侧对 `summary` 等字段按可选字符串
/// 接收，空串会让模型误以为「用户写了但内容为空」。
pub fn normalize_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| truncate(text, MAX_TEXT_CHARS))
}

/// 按字符截断并加省略号；必须按字符，按字节切会把中文切成乱码
pub fn truncate(value: &str, limit: usize) -> String {
    let trimmed = value.trim();
    let mut chars = trimmed.chars();
    let head: String = chars.by_ref().take(limit).collect();

    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

/// 空数据直接拒绝：白烧一次模型调用，还会让模型编出「你没有学习」的结论
pub fn ensure_has_data(
    session_count: i64,
    content_count: usize,
    evidence_count: usize,
    task_count: usize,
) -> AppResult<()> {
    if session_count <= 0 && content_count == 0 && evidence_count == 0 && task_count == 0 {
        return Err(AppError::Validation(
            "该时间范围内没有可分析的数据，请先记录学习活动、添加学习内容或证据".to_string(),
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_known_types() {
        for item in ANALYSIS_TYPES {
            assert_eq!(parse_analysis_type(item.as_str()).unwrap(), item);
        }
        assert_eq!(
            parse_analysis_type("  next_steps  ").unwrap(),
            AiAnalysisType::NextSteps
        );
    }

    #[test]
    fn rejects_unknown_type_with_options() {
        let err = parse_analysis_type("generate_roadmap").unwrap_err();
        let message = err.to_string();

        assert!(message.contains("generate_roadmap"));
        assert!(message.contains("session_summary"));
        assert!(message.contains("next_steps"));
    }

    #[test]
    fn period_days_defaults_and_bounds() {
        assert_eq!(resolve_period_days(None).unwrap(), DEFAULT_PERIOD_DAYS);
        assert_eq!(resolve_period_days(Some(1)).unwrap(), 1);
        assert_eq!(resolve_period_days(Some(365)).unwrap(), 365);
        assert!(resolve_period_days(Some(0)).is_err());
        assert!(resolve_period_days(Some(366)).is_err());
        assert!(resolve_period_days(Some(-7)).is_err());
    }

    #[test]
    fn truncate_counts_characters_not_bytes() {
        let text = "极限计算练习".repeat(10);
        let cut = truncate(&text, 5);

        assert_eq!(cut, "极限计算练…");
        assert_eq!(truncate("短文本", 5), "短文本");
        assert_eq!(truncate("  带空格  ", 10), "带空格");
    }

    #[test]
    fn blank_text_becomes_none() {
        assert_eq!(normalize_text(None), None);
        assert_eq!(normalize_text(Some("   ")), None);
        assert_eq!(normalize_text(Some("\n\t")), None);
        assert_eq!(
            normalize_text(Some(" 做了 20 题 ")).as_deref(),
            Some("做了 20 题")
        );
    }

    #[test]
    fn focus_blank_becomes_none() {
        assert_eq!(normalize_focus(None), None);
        assert_eq!(normalize_focus(Some("  ")), None);
        assert_eq!(
            normalize_focus(Some(" 只看 408 ")).as_deref(),
            Some("只看 408")
        );
    }

    #[test]
    fn empty_data_is_rejected() {
        assert!(ensure_has_data(0, 0, 0, 0).is_err());
        // 任一维度有数据就允许分析：只有内容没有活动也是合法场景（新用户刚建库）
        assert!(ensure_has_data(0, 3, 0, 0).is_ok());
        assert!(ensure_has_data(1, 0, 0, 0).is_ok());
        assert!(ensure_has_data(0, 0, 0, 2).is_ok());
    }
}
