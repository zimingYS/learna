//! 客观题判分与答案结构解析（纯函数，无 SQL）。
//!
//! Phase 1 只处理单选 / 多选 / 判断 / 填空（ADR-013 D-47 / D-49）。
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
        other => Err(format!("题型 {} 不在 Phase 1 范围", other)),
    }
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
        _ => return Err("题型与答案结构不匹配".to_string()),
    };

    Ok(GradedAnswer::binary(is_correct))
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
    fn parse_rejects_non_phase1_type() {
        assert!(parse_answer_key(QuestionType::Essay, &json!({"reference_answer": "x"})).is_err());
    }
}
