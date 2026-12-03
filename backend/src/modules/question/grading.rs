//! 题目答案结构解析与客观题判分（纯函数，无 SQL）。
//!
//! Phase 1 处理四类客观题；Phase 2 追加五类主观题的参考结构校验（ADR-013 D-47 / D-49）。
//! 解析失败的错误信息由调用方映射：写入校验 → 422，读库异常 → 500。

use serde_json::Value;

use crate::shared::QuestionType;

/// 当前答案结构版本。
pub const ANSWER_SCHEMA_VERSION: &str = "v1";

/// Phase 1 每题满分固定为 1。
pub const MAX_SCORE: f64 = 1.0;

/// 解析后的答案键。
#[derive(Debug, Clone, PartialEq)]
pub enum AnswerKey {
    Choice {
        option_key: String,
    },
    Multiple {
        option_keys: Vec<String>,
    },
    TrueFalse {
        value: bool,
    },
    FillBlank {
        blanks: Vec<String>,
        case_sensitive: bool,
    },
    Subjective {
        reference_answer: String,
    },
}

/// 判分结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradedAnswer {
    pub is_correct: bool,
    pub score: f64,
    pub max_score: f64,
}

impl GradedAnswer {
    fn binary(is_correct: bool) -> Self {
        Self {
            is_correct,
            score: if is_correct { MAX_SCORE } else { 0.0 },
            max_score: MAX_SCORE,
        }
    }
}

/// 从 `answer_payload` 解析答案键；结构不符返回错误信息。
pub fn parse_answer_key(question_type: QuestionType, payload: &Value) -> Result<AnswerKey, String> {
    match question_type {
        QuestionType::SingleChoice => {
            let option_key = payload
                .get("option_key")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| "单选题答案缺少 option_key".to_string())?;
            if option_key.chars().count() > 10 {
                return Err("option_key 长度不能超过 10".to_string());
            }
            Ok(AnswerKey::Choice {
                option_key: option_key.to_string(),
            })
        }
        QuestionType::MultipleChoice => {
            let keys = string_array(payload.get("option_keys"), "option_keys")?;
            let submitted_count = keys.len();
            if keys.len() < 2 {
                return Err("多选题答案至少需要 2 个选项".to_string());
            }
            if keys.len() > 10 {
                return Err("多选题答案不能超过 10 个选项".to_string());
            }
            let mut unique = keys;
            unique.sort();
            unique.dedup();
            if unique.len() != submitted_count {
                return Err("多选题答案包含重复选项".to_string());
            }
            Ok(AnswerKey::Multiple {
                option_keys: unique,
            })
        }
        QuestionType::TrueFalse => {
            let value = payload
                .get("value")
                .and_then(Value::as_bool)
                .ok_or_else(|| "判断题答案缺少布尔型 value".to_string())?;
            Ok(AnswerKey::TrueFalse { value })
        }
        QuestionType::FillBlank => {
            let blanks = string_array(payload.get("blanks"), "blanks")?;
            if blanks.is_empty() || blanks.len() > 20 {
                return Err("填空题答案需要 1–20 个空".to_string());
            }
            if blanks.iter().any(|value| value.trim().is_empty()) {
                return Err("填空题答案不能包含空字符串".to_string());
            }
            let case_sensitive = match payload.get("case_sensitive") {
                None | Some(Value::Null) => false,
                Some(Value::Bool(value)) => *value,
                Some(_) => return Err("case_sensitive 必须是布尔值".to_string()),
            };
            Ok(AnswerKey::FillBlank {
                blanks,
                case_sensitive,
            })
        }
        QuestionType::ShortAnswer | QuestionType::Calculation => {
            let object = ensure_object(payload, &["reference_answer", "scoring_points"])?;
            let reference_answer =
                non_empty_string(object.get("reference_answer"), "reference_answer")?;
            optional_string_array(object.get("scoring_points"), "scoring_points", 50)?;
            Ok(AnswerKey::Subjective { reference_answer })
        }
        QuestionType::Essay | QuestionType::Translation => {
            let object = ensure_object(
                payload,
                &["reference_answer", "scoring_points", "dimensions"],
            )?;
            let reference_answer =
                non_empty_string(object.get("reference_answer"), "reference_answer")?;
            optional_string_array(object.get("scoring_points"), "scoring_points", 50)?;
            validate_dimensions(object.get("dimensions"))?;
            Ok(AnswerKey::Subjective { reference_answer })
        }
        QuestionType::Programming => {
            let object = ensure_object(payload, &["language", "reference_solution", "test_cases"])?;
            let reference_answer =
                non_empty_string(object.get("reference_solution"), "reference_solution")?;
            if object.get("language").is_some() {
                non_empty_string(object.get("language"), "language")?;
            }
            validate_test_cases(object.get("test_cases"))?;
            Ok(AnswerKey::Subjective { reference_answer })
        }
    }
}

/// 主观题不自动判分；Practice 层根据题型走自评。
pub fn is_subjective(question_type: QuestionType) -> bool {
    matches!(
        question_type,
        QuestionType::ShortAnswer
            | QuestionType::Calculation
            | QuestionType::Programming
            | QuestionType::Essay
            | QuestionType::Translation
    )
}

/// 校验主观题作答结构：统一为 `{"text": "..."}`（ADR-023 D-125）。
pub fn validate_subjective_answer(answer: &Value) -> Result<String, String> {
    let object = ensure_object(answer, &["text"])?;
    let text = non_empty_string(object.get("text"), "text")?;
    if text.chars().count() > 20000 {
        return Err("主观题作答不能超过 20000 字".to_string());
    }
    Ok(text)
}

/// 按题型判分；提交结构不符返回错误信息（调用方转 422）。
pub fn grade(
    question_type: QuestionType,
    key: &AnswerKey,
    submitted: &Value,
) -> Result<GradedAnswer, String> {
    let is_correct = match (question_type, key) {
        (QuestionType::SingleChoice, AnswerKey::Choice { option_key }) => {
            let submitted_key = submitted
                .get("option_key")
                .and_then(Value::as_str)
                .map(str::trim)
                .ok_or_else(|| "单选题作答缺少 option_key".to_string())?;
            submitted_key == option_key
        }
        (QuestionType::MultipleChoice, AnswerKey::Multiple { option_keys }) => {
            let mut submitted_keys = string_array(submitted.get("option_keys"), "option_keys")?;
            submitted_keys.sort();
            submitted_keys.dedup();
            submitted_keys == *option_keys
        }
        (QuestionType::TrueFalse, AnswerKey::TrueFalse { value }) => {
            let submitted_value = submitted
                .get("value")
                .and_then(Value::as_bool)
                .ok_or_else(|| "判断题作答缺少布尔型 value".to_string())?;
            submitted_value == *value
        }
        (
            QuestionType::FillBlank,
            AnswerKey::FillBlank {
                blanks,
                case_sensitive,
            },
        ) => {
            let submitted_blanks = string_array(submitted.get("blanks"), "blanks")?;
            if submitted_blanks.len() != blanks.len() {
                return Err(format!(
                    "填空题需要 {} 个答案，实际提交 {} 个",
                    blanks.len(),
                    submitted_blanks.len()
                ));
            }
            submitted_blanks
                .iter()
                .zip(blanks.iter())
                .all(|(left, right)| {
                    let left = left.trim();
                    let right = right.trim();
                    if *case_sensitive {
                        left == right
                    } else {
                        left.eq_ignore_ascii_case(right)
                    }
                })
        }
        (
            QuestionType::ShortAnswer
            | QuestionType::Calculation
            | QuestionType::Programming
            | QuestionType::Essay
            | QuestionType::Translation,
            AnswerKey::Subjective { .. },
        ) => {
            return Err("主观题不自动判分，请使用自评评分".to_string());
        }
        _ => return Err("题型与答案结构不匹配".to_string()),
    };

    Ok(GradedAnswer::binary(is_correct))
}

fn ensure_object<'a>(
    payload: &'a Value,
    allowed: &[&str],
) -> Result<&'a serde_json::Map<String, Value>, String> {
    let object = payload
        .as_object()
        .ok_or_else(|| "答案结构必须是 JSON 对象".to_string())?;
    if let Some(field) = object.keys().find(|key| !allowed.contains(&key.as_str())) {
        return Err(format!("不支持的答案字段: {field}"));
    }
    Ok(object)
}

fn non_empty_string(value: Option<&Value>, field: &str) -> Result<String, String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .ok_or_else(|| format!("{field} 必须是非空字符串"))
}

fn optional_string_array(value: Option<&Value>, field: &str, max: usize) -> Result<(), String> {
    let Some(value) = value else {
        return Ok(());
    };
    let array = value
        .as_array()
        .ok_or_else(|| format!("{field} 必须是数组"))?;
    if array.len() > max {
        return Err(format!("{field} 不能超过 {max} 项"));
    }
    for item in array {
        non_empty_string(Some(item), field)?;
    }
    Ok(())
}

fn validate_dimensions(value: Option<&Value>) -> Result<(), String> {
    let Some(value) = value else {
        return Ok(());
    };
    let array = value
        .as_array()
        .ok_or_else(|| "dimensions 必须是数组".to_string())?;
    if array.len() > 20 {
        return Err("dimensions 不能超过 20 项".to_string());
    }
    for item in array {
        let object = item
            .as_object()
            .ok_or_else(|| "dimensions 每项必须是对象".to_string())?;
        non_empty_string(object.get("name"), "dimensions.name")?;
        let weight = object
            .get("weight")
            .and_then(Value::as_f64)
            .ok_or_else(|| "dimensions.weight 必须是数字".to_string())?;
        if !(0.0..=1.0).contains(&weight) {
            return Err("dimensions.weight 必须在 0–1 之间".to_string());
        }
    }
    Ok(())
}

fn validate_test_cases(value: Option<&Value>) -> Result<(), String> {
    let Some(value) = value else {
        return Ok(());
    };
    let array = value
        .as_array()
        .ok_or_else(|| "test_cases 必须是数组".to_string())?;
    if array.len() > 100 {
        return Err("test_cases 不能超过 100 项".to_string());
    }
    for item in array {
        let object = item
            .as_object()
            .ok_or_else(|| "test_cases 每项必须是对象".to_string())?;
        non_empty_string(object.get("input"), "test_cases.input")?;
        non_empty_string(object.get("expected"), "test_cases.expected")?;
    }
    Ok(())
}

fn string_array(value: Option<&Value>, field: &str) -> Result<Vec<String>, String> {
    let array = value
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{field} 必须是数组"))?;
    array
        .iter()
        .map(|item| {
            item.as_str()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
                .ok_or_else(|| format!("{field} 只能包含非空字符串"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn single_choice_matches_exact_key() {
        let key =
            parse_answer_key(QuestionType::SingleChoice, &json!({"option_key": "B"})).unwrap();
        assert!(
            grade(
                QuestionType::SingleChoice,
                &key,
                &json!({"option_key": "B"})
            )
            .unwrap()
            .is_correct
        );
        assert!(
            !grade(
                QuestionType::SingleChoice,
                &key,
                &json!({"option_key": "A"})
            )
            .unwrap()
            .is_correct
        );
    }

    #[test]
    fn single_choice_rejects_missing_key() {
        let key =
            parse_answer_key(QuestionType::SingleChoice, &json!({"option_key": "B"})).unwrap();
        assert!(grade(QuestionType::SingleChoice, &key, &json!({})).is_err());
    }

    #[test]
    fn multiple_choice_requires_exact_set() {
        let key = parse_answer_key(
            QuestionType::MultipleChoice,
            &json!({"option_keys": ["C", "A"]}),
        )
        .unwrap();
        assert!(
            grade(
                QuestionType::MultipleChoice,
                &key,
                &json!({"option_keys": ["A", "C"]})
            )
            .unwrap()
            .is_correct
        );
        // 漏选得 0
        assert!(
            !grade(
                QuestionType::MultipleChoice,
                &key,
                &json!({"option_keys": ["A"]})
            )
            .unwrap()
            .is_correct
        );
        // 错选得 0
        assert!(
            !grade(
                QuestionType::MultipleChoice,
                &key,
                &json!({"option_keys": ["A", "C", "D"]})
            )
            .unwrap()
            .is_correct
        );
    }

    #[test]
    fn multiple_choice_answer_requires_two_options() {
        assert!(
            parse_answer_key(QuestionType::MultipleChoice, &json!({"option_keys": ["A"]})).is_err()
        );
        assert!(
            parse_answer_key(
                QuestionType::MultipleChoice,
                &json!({"option_keys": ["A", "A"]})
            )
            .is_err()
        );
    }

    #[test]
    fn true_false_matches_bool() {
        let key = parse_answer_key(QuestionType::TrueFalse, &json!({"value": true})).unwrap();
        assert!(
            grade(QuestionType::TrueFalse, &key, &json!({"value": true}))
                .unwrap()
                .is_correct
        );
        assert!(
            !grade(QuestionType::TrueFalse, &key, &json!({"value": false}))
                .unwrap()
                .is_correct
        );
        assert!(grade(QuestionType::TrueFalse, &key, &json!({"value": "true"})).is_err());
    }

    #[test]
    fn fill_blank_is_case_insensitive_by_default() {
        let key = parse_answer_key(
            QuestionType::FillBlank,
            &json!({"blanks": ["Rust", "Ownership"]}),
        )
        .unwrap();
        assert!(
            grade(
                QuestionType::FillBlank,
                &key,
                &json!({"blanks": [" rust ", "OWNERSHIP"]})
            )
            .unwrap()
            .is_correct
        );
    }

    #[test]
    fn fill_blank_can_be_case_sensitive() {
        let key = parse_answer_key(
            QuestionType::FillBlank,
            &json!({"blanks": ["Rust"], "case_sensitive": true}),
        )
        .unwrap();
        assert!(
            !grade(QuestionType::FillBlank, &key, &json!({"blanks": ["rust"]}))
                .unwrap()
                .is_correct
        );
    }

    #[test]
    fn fill_blank_rejects_wrong_count() {
        let key =
            parse_answer_key(QuestionType::FillBlank, &json!({"blanks": ["A", "B"]})).unwrap();
        assert!(grade(QuestionType::FillBlank, &key, &json!({"blanks": ["A"]})).is_err());
    }

    #[test]
    fn subjective_reference_payloads_are_parsed() {
        let short = parse_answer_key(
            QuestionType::ShortAnswer,
            &json!({"reference_answer": "参考", "scoring_points": ["要点一"]}),
        )
        .unwrap();
        assert_eq!(
            short,
            AnswerKey::Subjective {
                reference_answer: "参考".to_string()
            }
        );

        assert!(
            parse_answer_key(
                QuestionType::Programming,
                &json!({"reference_solution": "fn main() {}", "language": "rust"})
            )
            .is_ok()
        );
        assert!(
            parse_answer_key(
                QuestionType::Essay,
                &json!({"reference_answer": "论述", "dimensions": [{"name": "结构", "weight": 0.4}]})
            )
            .is_ok()
        );
    }

    #[test]
    fn subjective_payload_rejects_unknown_fields_and_bad_shapes() {
        assert!(
            parse_answer_key(
                QuestionType::ShortAnswer,
                &json!({"reference_answer": "x", "unknown": true})
            )
            .is_err()
        );
        assert!(
            parse_answer_key(
                QuestionType::Programming,
                &json!({"reference_solution": ""})
            )
            .is_err()
        );
        assert!(
            parse_answer_key(
                QuestionType::Essay,
                &json!({"reference_answer": "x", "dimensions": [{"name": "", "weight": 0.4}]})
            )
            .is_err()
        );
    }

    #[test]
    fn subjective_answer_requires_text() {
        assert_eq!(
            validate_subjective_answer(&json!({"text": " 作答 "})).unwrap(),
            "作答"
        );
        assert!(validate_subjective_answer(&json!({"text": " "})).is_err());
        assert!(validate_subjective_answer(&json!({"answer": "x"})).is_err());
        assert!(is_subjective(QuestionType::Translation));
        assert!(!is_subjective(QuestionType::FillBlank));
    }
}
