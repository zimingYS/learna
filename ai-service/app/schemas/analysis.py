"""学习分析的输入/输出模型。

输入来自 Rust Gateway(数据已由 Rust 侧完成归属过滤与条数截断),
输出是 LLM 必须严格遵守的结构, 由 `AnalysisResult` 强校验。

严格性分级:
- 缺字段 / 类型错 / 枚举非法 / 空字符串 → 校验失败(结构不可信, 整体拒绝)
- 列表超过上限 / 文本超长 / 枚举大小写不符 → 规范化(只是冗余, 不改变语义)
"""

from __future__ import annotations

from enum import StrEnum
from typing import Literal

from pydantic import BaseModel, ConfigDict, Field, ValidationInfo, field_validator

MAX_FINDINGS = 8
MAX_PROBLEMS = 8
MAX_SUGGESTIONS = 8
MAX_EVIDENCE = 5

MAX_HEADLINE = 160
MAX_TITLE = 100
MAX_DETAIL = 800
MAX_ACTION = 300
MAX_RATIONALE = 500
MAX_DATA_NOTE = 300
MAX_EVIDENCE_ITEM = 160

Severity = Literal["high", "medium", "low"]

_LIST_LIMITS = {
    "findings": MAX_FINDINGS,
    "problems": MAX_PROBLEMS,
    "suggestions": MAX_SUGGESTIONS,
}


class AnalysisType(StrEnum):
    """五类首批分析能力; 与 Rust 侧 `AiAnalysisType` 和 openapi 枚举一一对应"""

    SESSION_SUMMARY = "session_summary"
    CONTENT_ANALYSIS = "content_analysis"
    PROBLEM_ANALYSIS = "problem_analysis"
    ACHIEVEMENT_SUMMARY = "achievement_summary"
    NEXT_STEPS = "next_steps"


# ==================== 请求: Rust → Python ====================


class SessionDigest(BaseModel):
    """一条学习活动的摘要; 字段与 Rust `SessionDigest` 严格同名同义"""

    model_config = ConfigDict(extra="forbid")

    title: str | None = None
    activity_type: str
    started_at: str
    duration_minutes: int
    project_name: str | None = None
    summary: str | None = None
    what_done: str | None = None
    problems: str | None = None
    next_steps: str | None = None


class ContentDigest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    title: str
    content_type: str
    status: str | None = None
    project_name: str | None = None


class EvidenceDigest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    evidence_type: str
    title: str | None = None
    description: str | None = None


class TaskDigest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    title: str
    status: str
    project_name: str | None = None


class GoalDigest(BaseModel):
    """项目目标; 与 Rust `GoalDigest` 严格同名"""

    model_config = ConfigDict(extra="forbid")

    title: str
    description: str | None = None
    goal_type: str
    status: str
    target_at: str | None = None


class RoadmapDigest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    version: int
    status: str
    source: str
    change_summary: str | None = None


class StageDigest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    name: str
    description: str | None = None
    sequence_no: int
    status: str


class MasteryDigest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    content_title: str
    current_status: str
    target_mastery_level: int | None = None
    recognized_level: int | None = None
    self_level: int | None = None
    system_level: int | None = None
    assessed_at: str | None = None
    assessment_method: str | None = None


class ReviewDigest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    content_title: str
    review_type: str
    status: str
    next_review_at: str | None = None
    interval_seconds: int
    repetition_count: int


class ArtifactDigest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    title: str
    artifact_type: str
    description: str | None = None


class ProjectContext(BaseModel):
    """项目级结构上下文; Rust 已按 owner/project 过滤并限量.

    活动, 内容, 任务在 `LearningContext` 顶层, 此处只补充目标/路线/阶段/
    掌握/复习/成果, 避免同一份数据在提示词里重复.
    """

    model_config = ConfigDict(extra="forbid")

    name: str
    description: str | None = None
    project_type: str
    status: str
    deadline_type: str
    deadline_at: str | None = None
    goals: list[GoalDigest] = Field(default_factory=list)
    roadmap: RoadmapDigest | None = None
    stages: list[StageDigest] = Field(default_factory=list)
    mastery: list[MasteryDigest] = Field(default_factory=list)
    reviews: list[ReviewDigest] = Field(default_factory=list)
    artifacts: list[ArtifactDigest] = Field(default_factory=list)


class LearningContext(BaseModel):
    """Rust 侧按 owner 过滤 + 限量后送来的学习数据快照"""

    model_config = ConfigDict(extra="forbid")

    period_days: int = Field(ge=1, le=365)
    total_minutes: int = Field(ge=0)
    session_count: int = Field(ge=0)
    sessions: list[SessionDigest]
    contents: list[ContentDigest]
    evidence: list[EvidenceDigest]
    tasks: list[TaskDigest]
    project: ProjectContext | None = None


class AnalysisRequest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    analysis_type: AnalysisType
    period_days: int = Field(ge=1, le=365)
    focus: str | None = Field(default=None, max_length=200)
    context: LearningContext


# ==================== 响应: LLM 输出 → 校验后 ====================


class AnalysisFinding(BaseModel):
    model_config = ConfigDict(extra="forbid")

    title: str = Field(min_length=1)
    detail: str = Field(min_length=1)
    evidence: list[str] = Field(default_factory=list)

    @field_validator("title", "detail", mode="before")
    @classmethod
    def _trim_text(cls, value: object, info: ValidationInfo) -> object:
        limit = MAX_TITLE if info.field_name == "title" else MAX_DETAIL
        return _trim(value, limit)

    @field_validator("evidence", mode="before")
    @classmethod
    def _trim_evidence(cls, value: object) -> object:
        return _trim_list(value)


class AnalysisProblem(BaseModel):
    model_config = ConfigDict(extra="forbid")

    title: str = Field(min_length=1)
    detail: str = Field(min_length=1)
    severity: Severity
    evidence: list[str] = Field(default_factory=list)

    @field_validator("title", "detail", mode="before")
    @classmethod
    def _trim_text(cls, value: object, info: ValidationInfo) -> object:
        limit = MAX_TITLE if info.field_name == "title" else MAX_DETAIL
        return _trim(value, limit)

    @field_validator("evidence", mode="before")
    @classmethod
    def _trim_evidence(cls, value: object) -> object:
        return _trim_list(value)

    @field_validator("severity", mode="before")
    @classmethod
    def _lower(cls, value: object) -> object:
        return value.lower() if isinstance(value, str) else value


class AnalysisSuggestion(BaseModel):
    model_config = ConfigDict(extra="forbid")

    action: str = Field(min_length=1)
    rationale: str = Field(min_length=1)
    priority: Severity
    related: str | None = None

    @field_validator("action", mode="before")
    @classmethod
    def _trim_action(cls, value: object) -> object:
        return _trim(value, MAX_ACTION)

    @field_validator("rationale", mode="before")
    @classmethod
    def _trim_rationale(cls, value: object) -> object:
        return _trim(value, MAX_RATIONALE)

    @field_validator("related", mode="before")
    @classmethod
    def _trim_related(cls, value: object) -> object:
        return None if value is None else _trim(value, MAX_TITLE)

    @field_validator("priority", mode="before")
    @classmethod
    def _lower(cls, value: object) -> object:
        return value.lower() if isinstance(value, str) else value


class AnalysisResult(BaseModel):
    """LLM 输出的唯一合法形态; 多一个字段即校验失败(extra=forbid)"""

    model_config = ConfigDict(extra="forbid")

    headline: str = Field(min_length=1)
    findings: list[AnalysisFinding] = Field(default_factory=list)
    problems: list[AnalysisProblem] = Field(default_factory=list)
    suggestions: list[AnalysisSuggestion] = Field(default_factory=list)
    data_note: str | None = None

    @field_validator("headline", mode="before")
    @classmethod
    def _trim_headline(cls, value: object) -> object:
        return _trim(value, MAX_HEADLINE)

    @field_validator("data_note", mode="before")
    @classmethod
    def _trim_note(cls, value: object) -> object:
        return None if value is None else _trim(value, MAX_DATA_NOTE)

    @field_validator("findings", "problems", "suggestions", mode="before")
    @classmethod
    def _cap_items(cls, value: object, info: ValidationInfo) -> object:
        if not isinstance(value, list):
            return value
        limit = _LIST_LIMITS.get(info.field_name or "", MAX_FINDINGS)
        return value[:limit]


def _trim(value: object, limit: int) -> object:
    """超长即截断; 长度不属于语义错误, 不值得让整次分析失败"""
    if isinstance(value, str) and len(value) > limit:
        return value[:limit]
    return value


def _trim_list(value: object) -> object:
    if not isinstance(value, list):
        return value
    return [
        item[:MAX_EVIDENCE_ITEM] if isinstance(item, str) else item
        for item in value[:MAX_EVIDENCE]
    ]
