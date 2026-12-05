"""项目优先级 AI 建议模型。AI 只给建议,正式权重由用户确认。"""

from __future__ import annotations

from typing import Literal

from pydantic import BaseModel, ConfigDict, Field, field_validator

from app.schemas.analysis import ProjectContext


class PrioritySuggestionRequest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    project_name: str = Field(min_length=1, max_length=160)
    project_description: str | None = None
    deadline_type: str = "none"
    deadline_at: str | None = None
    project_context: ProjectContext | None = None


class PrioritySuggestion(BaseModel):
    model_config = ConfigDict(extra="forbid")

    suggested_level: int = Field(ge=1, le=5)
    rationale: str = Field(min_length=1)
    confidence: Literal["high", "medium", "low"] = "medium"

    @field_validator("rationale", mode="before")
    @classmethod
    def _trim(cls, value: object) -> object:
        if not isinstance(value, str):
            return value
        return value.strip()[:500]
