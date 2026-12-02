"""AI 生成题目草案的请求/输出模型 (M08 Phase 3 / M12).

Rust 侧已完成归属校验与上下文组装; Python 只负责「提示词 + 模型 + 严格结构校验」.
生成结果不落正式题库: 由 Rust 以 source=ai_generated / review_status=pending_review
写入, 必须经用户 approve 才能进入掌握统计 (PRD §9.4).
"""

from __future__ import annotations

from pydantic import BaseModel, ConfigDict, Field, field_validator, model_validator

MAX_COUNT = 10
MAX_STEM = 20000
MAX_ANALYSIS = 20000
MAX_OPTION_CONTENT = 2000
MAX_TOPIC = 500
MAX_REFERENCE = 8000

SUPPORTED_TYPES = {
    "single_choice",
    "multiple_choice",
    "true_false",
    "fill_blank",
    "short_answer",
}
CHOICE_TYPES = {"single_choice", "multiple_choice"}


def _trim_text(value: object, limit: int) -> object:
    if not isinstance(value, str):
        return value
    return value.strip()[:limit]


class QuestionGenerateRequest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    question_type: str = Field(min_length=1)
    count: int = Field(default=3, ge=1, le=MAX_COUNT)
    difficulty: int | None = Field(default=None, ge=1, le=5)
    project_name: str | None = None
    content_title: str | None = None
    topic: str | None = Field(default=None)
    reference_text: str | None = Field(default=None)

    @field_validator("question_type")
    @classmethod
    def _check_type(cls, value: str) -> str:
        if value not in SUPPORTED_TYPES:
            raise ValueError(f"不支持的题型: {value}")
        return value

    @field_validator("project_name", "content_title", mode="before")
    @classmethod
    def _trim_short(cls, value: object) -> object:
        return _trim_text(value, 200)

    @field_validator("topic", mode="before")
    @classmethod
    def _trim_topic(cls, value: object) -> object:
        return _trim_text(value, MAX_TOPIC)

    @field_validator("reference_text", mode="before")
    @classmethod
    def _trim_reference(cls, value: object) -> object:
        return _trim_text(value, MAX_REFERENCE)


class QuestionOption(BaseModel):
    model_config = ConfigDict(extra="forbid")

    option_key: str = Field(min_length=1, max_length=10)
    content: str = Field(min_length=1)
    is_correct: bool

    @field_validator("option_key", "content", mode="before")
    @classmethod
    def _trim(cls, value: object) -> object:
        return _trim_text(value, MAX_OPTION_CONTENT)


class QuestionDraft(BaseModel):
    model_config = ConfigDict(extra="forbid")

    question_type: str = Field(min_length=1)
    stem: str = Field(min_length=1)
    answer_payload: dict[str, object]
    options: list[QuestionOption] | None = None
    analysis: str | None = None
    difficulty: int | None = Field(default=None, ge=1, le=5)

    @field_validator("stem", mode="before")
    @classmethod
    def _trim_stem(cls, value: object) -> object:
        return _trim_text(value, MAX_STEM)

    @field_validator("analysis", mode="before")
    @classmethod
    def _trim_analysis(cls, value: object) -> object:
        if value is None:
            return None
        return _trim_text(value, MAX_ANALYSIS)

    @model_validator(mode="after")
    def _check_answer_shape(self) -> QuestionDraft:
        question_type = self.question_type
        if question_type not in SUPPORTED_TYPES:
            raise ValueError(f"不支持的题型: {question_type}")

        options = self.options or []
        if question_type in CHOICE_TYPES:
            if len(options) < 2 or len(options) > 10:
                raise ValueError("选择题必须有 2-10 个选项")
            keys = [item.option_key for item in options]
            if len(keys) != len(set(keys)):
                raise ValueError("选项键不能重复")
        elif options:
            raise ValueError("非选择题不能有选项")

        if question_type == "single_choice":
            correct = [item.option_key for item in options if item.is_correct]
            answer = self.answer_payload.get("option_key")
            if correct != [answer]:
                raise ValueError("单选题答案与正确选项不一致")
        elif question_type == "multiple_choice":
            correct = sorted(item.option_key for item in options if item.is_correct)
            answer = self.answer_payload.get("option_keys")
            if not isinstance(answer, list) or sorted(answer) != correct:
                raise ValueError("多选题答案与正确选项不一致")
        elif question_type == "true_false":
            if not isinstance(self.answer_payload.get("value"), bool):
                raise ValueError("判断题答案必须是布尔值")
        elif question_type == "fill_blank":
            blanks = self.answer_payload.get("blanks")
            if not isinstance(blanks, list) or not 1 <= len(blanks) <= 20:
                raise ValueError("填空题答案必须包含 1-20 个空")
            if any(not isinstance(item, str) or not item.strip() for item in blanks):
                raise ValueError("填空题答案不能包含空字符串")
        elif question_type == "short_answer":
            reference = self.answer_payload.get("reference_answer")
            if not isinstance(reference, str) or not reference.strip():
                raise ValueError("简答题必须提供 reference_answer")

        return self


class QuestionBatch(BaseModel):
    model_config = ConfigDict(extra="forbid")

    questions: list[QuestionDraft] = Field(min_length=1, max_length=MAX_COUNT)
