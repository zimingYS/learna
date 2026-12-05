"""阶段目标拆解为学习任务的草案模型。

AI 只生成任务草案;正式任务由 Rust 在用户确认后通过任务业务接口创建。
"""

from __future__ import annotations

from pydantic import BaseModel, ConfigDict, Field, field_validator

from app.schemas.analysis import ProjectContext

MAX_TITLE = 160
MAX_DESCRIPTION = 1000
MAX_RATIONALE = 500
MAX_TASKS = 12


def _trim(value: object, limit: int) -> object:
    if not isinstance(value, str):
        return value
    return value.strip()[:limit]


class TaskBreakdownRequest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    project_name: str = Field(min_length=1, max_length=160)
    goal_title: str = Field(min_length=1, max_length=200)
    goal_description: str | None = None
    completion_criteria: list[str] = Field(default_factory=list, max_length=10)
    existing_task_titles: list[str] = Field(default_factory=list, max_length=100)
    project_context: ProjectContext | None = None


class TaskDraft(BaseModel):
    model_config = ConfigDict(extra="forbid")

    title: str = Field(min_length=1)
    description: str | None = None
    estimated_minutes: int | None = Field(default=None, ge=1, le=1440)
    priority: int = Field(default=3, ge=1, le=5)
    rationale: str | None = None

    @field_validator("title", mode="before")
    @classmethod
    def _trim_title(cls, value: object) -> object:
        return _trim(value, MAX_TITLE)

    @field_validator("description", mode="before")
    @classmethod
    def _trim_description(cls, value: object) -> object:
        return None if value is None else _trim(value, MAX_DESCRIPTION)

    @field_validator("rationale", mode="before")
    @classmethod
    def _trim_rationale(cls, value: object) -> object:
        return None if value is None else _trim(value, MAX_RATIONALE)


class TaskBreakdownDraft(BaseModel):
    model_config = ConfigDict(extra="forbid")

    tasks: list[TaskDraft] = Field(min_length=1, max_length=MAX_TASKS)
