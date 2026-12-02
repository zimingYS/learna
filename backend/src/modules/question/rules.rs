//! 题库写入规则：枚举解析、Phase 1 题型边界、答案结构与选项一致性校验。
//!
//! 全部是纯函数；DB 只兜底基本长度与枚举，题型与答案的一致性必须在这里保证
//! （ERD §5.7「题型与选项的一致性由服务层按 schema 校验」）。

use std::collections::HashSet;

use serde_json::Value;
use uuid::Uuid;

use super::dto::QuestionOptionInput;
use super::grading::{self, AnswerKey};
use crate::shared::enums::{QuestionReviewStatus, QuestionSource, QuestionType};
use crate::shared::{AppError, AppResult};

pub const MIN_OPTIONS: usize = 2;
pub const MAX_OPTIONS: usize = 10;
pub const MAX_KNOWLEDGE_POINTS: usize = 50;
pub const MAX_STEM_CHARS: usize = 20000;
pub const MAX_ANALYSIS_CHARS: usize = 20000;
pub const MAX_OPTION_CONTENT_CHARS: usize = 2000;
pub const MAX_KEYWORD_CHARS: usize = 100;
pub const MAX_REVIEW_REASON_CHARS: usize = 500;

/// 规范化后的选项（服务层内部使用；`sequence_no` 由数组顺序决定）。
#[derive(Debug, Clone, PartialEq)]
pub struct NormalizedOption {
    pub option_key: String,
    pub content: String,
    pub is_correct: bool,
}

/// 审核动作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewAction {
    Submit,
    Approve,
    Reject,
}

pub fn parse_question_type(value: &str) -> AppResult<QuestionType> {
    QuestionType::parse(value.trim())
        .map_err(|_| AppError::Validation(format!("未知题型: {}", value.trim())))
}

pub fn parse_review_status(value: &str) -> AppResult<QuestionReviewStatus> {
    QuestionReviewStatus::parse(value.trim())
        .map_err(|_| AppError::Validation(format!("未知审核状态: {}", value.trim())))
}

pub fn parse_source(value: &str) -> AppResult<QuestionSource> {
    QuestionSource::parse(value.trim())
        .map_err(|_| AppError::Validation(format!("未知题目来源: {}", value.trim())))
}

/// 九类题型均已开放（ADR-013 D-47；Phase 2 追加五类主观题）。
pub fn ensure_supported_type(_question_type: QuestionType) -> AppResult<()> {
    Ok(())
}

pub fn normalize_stem(value: &str) -> AppResult<String> {
    let stem = value.trim();
    let chars = stem.chars().count();
    if chars == 0 {
        return Err(AppError::Validation("题干不能为空".to_string()));
    }
    if chars > MAX_STEM_CHARS {
        return Err(AppError::Validation(format!(
            "题干不能超过 {MAX_STEM_CHARS} 字"
        )));
    }
    Ok(stem.to_string())
}

pub fn normalize_analysis(value: Option<&str>) -> AppResult<Option<String>> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let text = raw.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if text.chars().count() > MAX_ANALYSIS_CHARS {
        return Err(AppError::Validation(format!(
            "解析不能超过 {MAX_ANALYSIS_CHARS} 字"
        )));
    }
    Ok(Some(text.to_string()))
}

pub fn normalize_difficulty(value: i16) -> AppResult<i16> {
    if (1..=5).contains(&value) {
        Ok(value)
    } else {
        Err(AppError::Validation("难度必须在 1–5 之间".to_string()))
    }
}

pub fn normalize_options(
    question_type: QuestionType,
    options: Option<&[QuestionOptionInput]>,
) -> AppResult<Vec<NormalizedOption>> {
    if !is_choice_question(question_type) {
        if options.is_some_and(|items| !items.is_empty()) {
            return Err(AppError::Validation(format!(
                "{} 不支持选项",
                question_type.as_str()
            )));
        }
        return Ok(Vec::new());
    }

    let items = options
        .ok_or_else(|| AppError::Validation(format!("{} 必须提供选项", question_type.as_str())))?;

    if items.len() < MIN_OPTIONS || items.len() > MAX_OPTIONS {
        return Err(AppError::Validation(format!(
            "选择题选项数量必须在 {MIN_OPTIONS}–{MAX_OPTIONS} 之间"
        )));
    }

    let mut keys = HashSet::new();
    let mut normalized = Vec::with_capacity(items.len());
    for item in items {
        let option_key = item.option_key.trim().to_string();
        if option_key.is_empty() || option_key.chars().count() > 10 {
            return Err(AppError::Validation(
                "option_key 长度必须在 1–10 之间".to_string(),
            ));
        }
        if !keys.insert(option_key.clone()) {
            return Err(AppError::Validation(format!("选项键重复: {option_key}")));
        }

        let content = item.content.trim().to_string();
        if content.is_empty() || content.chars().count() > MAX_OPTION_CONTENT_CHARS {
            return Err(AppError::Validation(format!(
                "选项 {} 内容长度必须在 1–{MAX_OPTION_CONTENT_CHARS} 之间",
                option_key
            )));
        }

        normalized.push(NormalizedOption {
            option_key,
            content,
            is_correct: item.is_correct,
        });
    }

    let correct_count = normalized.iter().filter(|item| item.is_correct).count();
    match question_type {
        QuestionType::SingleChoice if correct_count != 1 => Err(AppError::Validation(
            "单选题必须恰好有 1 个正确选项".to_string(),
        )),
        QuestionType::MultipleChoice if correct_count < 2 => Err(AppError::Validation(
            "多选题至少需要 2 个正确选项".to_string(),
        )),
        _ => Ok(normalized),
    }
}

/// 校验 `answer_payload` 与选项 `is_correct` 完全一致。
pub fn validate_answer_payload(
    question_type: QuestionType,
    payload: &Value,
    options: &[NormalizedOption],
) -> AppResult<()> {
    let key = parse_answer_key_for_write(question_type, payload)?;

    match (question_type, &key) {
        (QuestionType::SingleChoice, AnswerKey::Choice { option_key }) => {
            let correct: Vec<&str> = options
                .iter()
                .filter(|item| item.is_correct)
                .map(|item| item.option_key.as_str())
                .collect();
            if correct.len() != 1 || correct[0] != option_key {
                return Err(AppError::Validation(
                    "单选答案与选项的正确标记不一致".to_string(),
                ));
            }
        }
        (QuestionType::MultipleChoice, AnswerKey::Multiple { option_keys }) => {
            let mut correct: Vec<String> = options
                .iter()
                .filter(|item| item.is_correct)
                .map(|item| item.option_key.clone())
                .collect();
            correct.sort();
            let mut answer = option_keys.clone();
            answer.sort();
            if correct != answer {
                return Err(AppError::Validation(
                    "多选答案与选项的正确标记不一致".to_string(),
                ));
            }
        }
        (QuestionType::TrueFalse, AnswerKey::TrueFalse { .. })
        | (QuestionType::FillBlank, AnswerKey::FillBlank { .. }) => {
            if !options.is_empty() {
                return Err(AppError::Validation("判断题/填空题不支持选项".to_string()));
            }
        }
        (
            QuestionType::ShortAnswer
            | QuestionType::Calculation
            | QuestionType::Programming
            | QuestionType::Essay
            | QuestionType::Translation,
            AnswerKey::Subjective { .. },
        ) => {
            if !options.is_empty() {
                return Err(AppError::Validation("主观题不支持选项".to_string()));
            }
        }
        _ => {
            return Err(AppError::Validation("题型与答案结构不匹配".to_string()));
        }
    }

    Ok(())
}

/// 写入路径的答案解析：错误一律 422。
pub fn parse_answer_key_for_write(
    question_type: QuestionType,
    payload: &Value,
) -> AppResult<AnswerKey> {
    grading::parse_answer_key(question_type, payload).map_err(AppError::Validation)
}

/// 读库路径的答案解析：走到错误说明 DB 数据已损坏，属服务端缺陷。
pub fn parse_answer_key_from_db(
    question_type: QuestionType,
    payload: &Value,
) -> AppResult<AnswerKey> {
    grading::parse_answer_key(question_type, payload).map_err(|err| {
        AppError::Internal(format!(
            "题目答案结构损坏（{}）: {err}",
            question_type.as_str()
        ))
    })
}

pub fn normalize_knowledge_point_ids(ids: &[Uuid]) -> AppResult<Vec<Uuid>> {
    if ids.len() > MAX_KNOWLEDGE_POINTS {
        return Err(AppError::Validation(format!(
            "知识点不能超过 {MAX_KNOWLEDGE_POINTS} 个"
        )));
    }
    let mut seen = HashSet::with_capacity(ids.len());
    for id in ids {
        if !seen.insert(*id) {
            return Err(AppError::Validation("知识点不能重复".to_string()));
        }
    }
    Ok(ids.to_vec())
}

pub fn normalize_keyword(value: Option<&str>) -> AppResult<Option<String>> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let keyword = raw.trim();
    if keyword.is_empty() {
        return Ok(None);
    }
    if keyword.chars().count() > MAX_KEYWORD_CHARS {
        return Err(AppError::Validation(format!(
            "关键词不能超过 {MAX_KEYWORD_CHARS} 字"
        )));
    }
    Ok(Some(keyword.to_string()))
}

pub fn parse_review_action(value: &str) -> AppResult<ReviewAction> {
    match value.trim() {
        "submit" => Ok(ReviewAction::Submit),
        "approve" => Ok(ReviewAction::Approve),
        "reject" => Ok(ReviewAction::Reject),
        other => Err(AppError::Validation(format!(
            "未知审核动作: {other}（只支持 submit / approve / reject）"
        ))),
    }
}

pub fn normalize_review_reason(reason: Option<&str>) -> AppResult<Option<String>> {
    let Some(raw) = reason else {
        return Ok(None);
    };
    let text = raw.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if text.chars().count() > MAX_REVIEW_REASON_CHARS {
        return Err(AppError::Validation(format!(
            "审核理由不能超过 {MAX_REVIEW_REASON_CHARS} 字"
        )));
    }
    Ok(Some(text.to_string()))
}

fn is_choice_question(question_type: QuestionType) -> bool {
    matches!(
        question_type,
        QuestionType::SingleChoice | QuestionType::MultipleChoice
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn option(key: &str, correct: bool) -> QuestionOptionInput {
        QuestionOptionInput {
            option_key: key.to_string(),
            content: format!("选项 {key}"),
            is_correct: correct,
        }
    }

    #[test]
    fn single_choice_requires_exactly_one_correct_option() {
        let options = [option("A", true), option("B", true)];
        assert!(normalize_options(QuestionType::SingleChoice, Some(&options)).is_err());
    }

    #[test]
    fn single_choice_answer_must_match_correct_option() {
        let options = normalize_options(
            QuestionType::SingleChoice,
            Some(&[option("A", false), option("B", true)]),
        )
        .unwrap();
        assert!(
            validate_answer_payload(
                QuestionType::SingleChoice,
                &json!({"option_key": "B"}),
                &options
            )
            .is_ok()
        );
        assert!(
            validate_answer_payload(
                QuestionType::SingleChoice,
                &json!({"option_key": "A"}),
                &options
            )
            .is_err()
        );
    }

    #[test]
    fn multiple_choice_requires_at_least_two_correct_options() {
        let options = [option("A", true), option("B", false), option("C", true)];
        assert!(normalize_options(QuestionType::MultipleChoice, Some(&options)).is_ok());
        assert!(
            validate_answer_payload(
                QuestionType::MultipleChoice,
                &json!({"option_keys": ["A", "C"]}),
                &normalize_options(QuestionType::MultipleChoice, Some(&options)).unwrap()
            )
            .is_ok()
        );
    }

    #[test]
    fn multiple_choice_rejects_partial_answer() {
        let options = normalize_options(
            QuestionType::MultipleChoice,
            Some(&[option("A", true), option("B", false), option("C", true)]),
        )
        .unwrap();
        assert!(
            validate_answer_payload(
                QuestionType::MultipleChoice,
                &json!({"option_keys": ["A"]}),
                &options
            )
            .is_err()
        );
    }

    #[test]
    fn true_false_rejects_options() {
        assert!(normalize_options(QuestionType::TrueFalse, Some(&[option("A", true)])).is_err());
        assert!(
            validate_answer_payload(QuestionType::TrueFalse, &json!({"value": true}), &[]).is_ok()
        );
    }

    #[test]
    fn all_question_types_are_supported_in_phase2() {
        assert!(ensure_supported_type(QuestionType::Essay).is_ok());
        assert!(ensure_supported_type(QuestionType::Programming).is_ok());
        assert!(ensure_supported_type(QuestionType::SingleChoice).is_ok());
    }

    #[test]
    fn duplicate_knowledge_points_are_rejected() {
        let id = Uuid::nil();
        assert!(normalize_knowledge_point_ids(&[id, id]).is_err());
    }
}
