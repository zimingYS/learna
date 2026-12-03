//! M12 Phase 3：AI 生成题的请求校验与模型输出二次校验（纯函数）。
//!
//! Python 已用严格 schema 校验一遍；这里是第二道闸，防止端点错配或模型越界
//! 把不符合题库规则的题目写进 `questions`。模型输出错误统一映射 502 `Upstream`。

use uuid::Uuid;

use crate::modules::ai_task::question_dto::{GenerateQuestionsRequest, PythonQuestionDraft};
use crate::modules::question::ai::AiQuestionDraft;
use crate::modules::question::dto::QuestionOptionInput;
use crate::modules::question::rules;
use crate::shared::enums::QuestionType;
use crate::shared::{AppError, AppResult};

pub const MAX_COUNT: i32 = 10;
pub const MAX_TOPIC_CHARS: usize = 500;
pub const MAX_REFERENCE_CHARS: usize = 8000;

/// 首版只开放五类：四类客观题与简答题。其余题型所需结构更强，后续按题型逐个开放。
const SUPPORTED_TYPES: [QuestionType; 5] = [
    QuestionType::SingleChoice,
    QuestionType::MultipleChoice,
    QuestionType::TrueFalse,
    QuestionType::FillBlank,
    QuestionType::ShortAnswer,
];

/// 校验后、供编排使用的请求。
#[derive(Debug)]
pub struct NormalizedQuestionRequest {
    pub question_type: QuestionType,
    pub count: i32,
    pub difficulty: Option<i16>,
    pub content_id: Option<Uuid>,
    pub project_id: Option<Uuid>,
    pub topic: Option<String>,
    pub reference_text: Option<String>,
}

pub fn normalize_request(req: &GenerateQuestionsRequest) -> AppResult<NormalizedQuestionRequest> {
    let question_type = rules::parse_question_type(&req.question_type)?;
    rules::ensure_supported_type(question_type)?;
    if !SUPPORTED_TYPES.contains(&question_type) {
        return Err(AppError::Validation(
            "AI 生成暂支持 single_choice / multiple_choice / true_false / fill_blank / short_answer"
                .to_string(),
        ));
    }

    let count = req.count.unwrap_or(3);
    if !(1..=MAX_COUNT).contains(&count) {
        return Err(AppError::Validation(format!(
            "count 必须在 1–{MAX_COUNT} 之间"
        )));
    }

    let difficulty = req
        .difficulty
        .map(rules::normalize_difficulty)
        .transpose()?;
    let topic = normalize_optional(req.topic.as_deref(), MAX_TOPIC_CHARS, "topic")?;
    let reference_text = normalize_optional(
        req.reference_text.as_deref(),
        MAX_REFERENCE_CHARS,
        "reference_text",
    )?;

    if req.content_id.is_none()
        && req.project_id.is_none()
        && topic.is_none()
        && reference_text.is_none()
    {
        return Err(AppError::Validation(
            "至少提供 topic、reference_text、content_id 或 project_id 之一作为生成上下文"
                .to_string(),
        ));
    }

    Ok(NormalizedQuestionRequest {
        question_type,
        count,
        difficulty,
        content_id: req.content_id,
        project_id: req.project_id,
        topic,
        reference_text,
    })
}

/// 把模型输出转成可落库草案；任何结构或规则不符都返回 502，不写库。
pub fn validate_output(
    expected: QuestionType,
    drafts: &[PythonQuestionDraft],
) -> AppResult<Vec<AiQuestionDraft>> {
    if drafts.is_empty() || drafts.len() > MAX_COUNT as usize {
        return Err(AppError::Upstream(format!(
            "ai-service 返回的题目数量必须在 1–{MAX_COUNT} 之间"
        )));
    }

    let mut normalized = Vec::with_capacity(drafts.len());
    for draft in drafts {
        let question_type = QuestionType::parse(draft.question_type.trim())
            .map_err(|_| AppError::Upstream(format!("未知题型: {}", draft.question_type.trim())))?;
        if question_type != expected {
            return Err(AppError::Upstream(
                "ai-service 返回的题型与请求不一致".to_string(),
            ));
        }

        let stem = rules::normalize_stem(&draft.stem).map_err(as_upstream)?;
        let analysis = rules::normalize_analysis(draft.analysis.as_deref()).map_err(as_upstream)?;
        let difficulty = draft
            .difficulty
            .map(rules::normalize_difficulty)
            .transpose()
            .map_err(as_upstream)?;

        let option_inputs: Option<Vec<QuestionOptionInput>> = draft.options.as_ref().map(|items| {
            items
                .iter()
                .map(|item| QuestionOptionInput {
                    option_key: item.option_key.clone(),
                    content: item.content.clone(),
                    is_correct: item.is_correct,
                })
                .collect()
        });
        let options = rules::normalize_options(question_type, option_inputs.as_deref())
            .map_err(as_upstream)?;
        rules::validate_answer_payload(question_type, &draft.answer_payload, &options)
            .map_err(as_upstream)?;

        normalized.push(AiQuestionDraft {
            question_type,
            stem,
            answer_payload: draft.answer_payload.clone(),
            analysis,
            difficulty,
            options,
        });
    }

    Ok(normalized)
}

fn normalize_optional(
    value: Option<&str>,
    max_chars: usize,
    field: &str,
) -> AppResult<Option<String>> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let text = raw.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if text.chars().count() > max_chars {
        return Err(AppError::Validation(format!(
            "{field} 不能超过 {max_chars} 字"
        )));
    }
    Ok(Some(text.to_string()))
}

fn as_upstream(err: AppError) -> AppError {
    match err {
        AppError::Validation(message) => {
            AppError::Upstream(format!("ai-service 返回的题目不符合约定: {message}"))
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn request(question_type: &str) -> GenerateQuestionsRequest {
        GenerateQuestionsRequest {
            question_type: question_type.to_string(),
            count: Some(2),
            difficulty: None,
            content_id: None,
            project_id: None,
            topic: Some("所有权".to_string()),
            reference_text: None,
        }
    }

    fn draft(question_type: &str) -> PythonQuestionDraft {
        PythonQuestionDraft {
            question_type: question_type.to_string(),
            stem: "Rust 的所有权规则是什么？".to_string(),
            answer_payload: json!({"option_key": "A"}),
            options: Some(vec![
                crate::modules::ai_task::question_dto::PythonQuestionOption {
                    option_key: "A".to_string(),
                    content: "每个值有唯一所有者".to_string(),
                    is_correct: true,
                },
                crate::modules::ai_task::question_dto::PythonQuestionOption {
                    option_key: "B".to_string(),
                    content: "值可以被任意复制".to_string(),
                    is_correct: false,
                },
            ]),
            analysis: Some("所有权保证内存安全".to_string()),
            difficulty: Some(2),
        }
    }

    #[test]
    fn rejects_expired_or_blank_context() {
        let mut req = request("single_choice");
        req.topic = Some("   ".to_string());
        assert!(normalize_request(&req).is_err());

        let mut req = request("single_choice");
        req.count = Some(0);
        assert!(normalize_request(&req).is_err());
    }

    #[test]
    fn rejects_types_not_supported_in_phase3() {
        assert!(normalize_request(&request("programming")).is_err());
        assert!(normalize_request(&request("essay")).is_err());
        assert!(normalize_request(&request("single_choice")).is_ok());
    }

    #[test]
    fn validates_matching_type_and_answer() {
        assert!(validate_output(QuestionType::SingleChoice, &[draft("single_choice")]).is_ok());
        assert!(validate_output(QuestionType::MultipleChoice, &[draft("single_choice")]).is_err());
        assert!(validate_output(QuestionType::SingleChoice, &[]).is_err());

        let mut wrong = draft("single_choice");
        wrong.answer_payload = json!({"option_key": "B"});
        assert!(validate_output(QuestionType::SingleChoice, &[wrong]).is_err());
    }
}
