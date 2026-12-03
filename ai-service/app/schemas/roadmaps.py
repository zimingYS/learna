"""学习路线草案的请求/输出模型 (M12 Phase 2).

Rust 侧已完成项目归属校验与提示词上下文组装; Python 只负责「模型 + 严格结构校验」.
阶段只生成名称与描述, 不生成任务依赖或完成条件 - 那些仍需用户确认后进入 M04.
"""

from __future__ import annotations

from pydantic import BaseModel, ConfigDict, Field, field_validator

from app.schemas.analysis import ProjectContext

MAX_NAME = 160
MAX_DESCRIPTION = 2000
MAX_SUMMARY = 2000
MAX_STAGES = 12


def _trim_text(value: object, limit: int) -> object:
    if not isinstance(value, str):
        return value
    trimmed = value.strip()
    return trimmed[:limit]


class RoadmapGenerateRequest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    project_name: str = Field(min_length=1, max_length=160)
    goal_description: str = Field(min_length=1, max_length=2000)
    existing_stage_count: int = Field(default=0, ge=0, le=100)
    # Rust 已按 owner/project 过滤; 缺省兼容旧请求
    project_context: ProjectContext | None = None


class RoadmapStage(BaseModel):
    model_config = ConfigDict(extra="forbid")

    name: str = Field(min_length=1)
    description: str | None = None

    @field_validator("name", mode="before")
    @classmethod
    def _trim_name(cls, value: object) -> object:
        return _trim_text(value, MAX_NAME)

    @field_validator("description", mode="before")
    @classmethod
    def _trim_description(cls, value: object) -> object:
        if value is None:
            return None
        return _trim_text(value, MAX_DESCRIPTION)


class RoadmapDraft(BaseModel):
    model_config = ConfigDict(extra="forbid")

    summary: str = Field(min_length=1)
    stages: list[RoadmapStage] = Field(min_length=1, max_length=MAX_STAGES)

    @field_validator("summary", mode="before")
    @classmethod
    def _trim_summary(cls, value: object) -> object:
        return _trim_text(value, MAX_SUMMARY)
