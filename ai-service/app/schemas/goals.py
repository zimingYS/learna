"""阶段目标 AI 建议模型。AI 只出草案,用户确认后才创建正式目标。"""

from __future__ import annotations

from pydantic import BaseModel, ConfigDict, Field, field_validator

from app.schemas.analysis import ProjectContext

MAX_GOAL_TITLE = 200
MAX_GOAL_DESCRIPTION = 1000
MAX_EXPECTED_RESULT = 1000
MAX_CRITERION = 300
MAX_CRITERIA = 8
MAX_GOALS = 5


def _trim(value: object, limit: int) -> object:
    if not isinstance(value, str):
        return value
    return value.strip()[:limit]


class GoalSuggestionRequest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    project_name: str = Field(min_length=1, max_length=160)
    stage_name: str = Field(min_length=1, max_length=100)
    stage_description: str | None = None
    existing_goal_titles: list[str] = Field(default_factory=list, max_length=50)
    project_context: ProjectContext | None = None


class GoalDraft(BaseModel):
    model_config = ConfigDict(extra="ignore")

    title: str = Field(min_length=1)
    description: str | None = None
    expected_result: str | None = None
    completion_criteria: list[str] = Field(
        default_factory=list, max_length=MAX_CRITERIA
    )
    rationale: str | None = None

    @field_validator("title", mode="before")
    @classmethod
    def _title(cls, value: object) -> object:
        return _trim(value, MAX_GOAL_TITLE)

    @field_validator("description", mode="before")
    @classmethod
    def _description(cls, value: object) -> object:
        return None if value is None else _trim(value, MAX_GOAL_DESCRIPTION)

    @field_validator("expected_result", mode="before")
    @classmethod
    def _expected(cls, value: object) -> object:
        return None if value is None else _trim(value, MAX_EXPECTED_RESULT)

    @field_validator("completion_criteria", mode="before")
    @classmethod
    def _criteria(cls, value: object) -> object:
        if not isinstance(value, list):
            return value
        return [_trim(item, MAX_CRITERION) for item in value if item]

    @field_validator("rationale", mode="before")
    @classmethod
    def _rationale(cls, value: object) -> object:
        return None if value is None else _trim(value, 500)


class GoalSuggestionDraft(BaseModel):
    model_config = ConfigDict(extra="ignore")

    goals: list[GoalDraft] = Field(min_length=1, max_length=MAX_GOALS)
