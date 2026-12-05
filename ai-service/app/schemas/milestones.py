"""阶段里程碑 AI 建议模型。AI 只出草案,用户确认后才创建正式里程碑。"""

from __future__ import annotations

from pydantic import BaseModel, ConfigDict, Field, field_validator

from app.schemas.analysis import ProjectContext

MAX_TITLE = 200
MAX_DESCRIPTION = 1000
MAX_MILESTONES = 8


def _trim(value: object, limit: int) -> object:
    if not isinstance(value, str):
        return value
    return value.strip()[:limit]


class MilestoneSuggestionRequest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    project_name: str = Field(min_length=1, max_length=160)
    stage_name: str = Field(min_length=1, max_length=100)
    stage_description: str | None = None
    goal_title: str | None = None
    goal_description: str | None = None
    existing_milestone_titles: list[str] = Field(default_factory=list, max_length=50)
    project_context: ProjectContext | None = None


class MilestoneDraft(BaseModel):
    model_config = ConfigDict(extra="ignore")

    title: str = Field(min_length=1)
    description: str | None = None
    rationale: str | None = None

    @field_validator("title", mode="before")
    @classmethod
    def _title(cls, value: object) -> object:
        return _trim(value, MAX_TITLE)

    @field_validator("description", mode="before")
    @classmethod
    def _description(cls, value: object) -> object:
        return None if value is None else _trim(value, MAX_DESCRIPTION)

    @field_validator("rationale", mode="before")
    @classmethod
    def _rationale(cls, value: object) -> object:
        return None if value is None else _trim(value, 500)


class MilestoneSuggestionDraft(BaseModel):
    model_config = ConfigDict(extra="ignore")

    milestones: list[MilestoneDraft] = Field(min_length=1, max_length=MAX_MILESTONES)
