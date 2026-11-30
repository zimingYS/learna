"""AI 提案的输入 / 输出模型 (M12 Phase 1).

输入来自 Rust 侧已按 owner 过滤的数据快照; 输出是 LLM 必须严格遵守的
`schedule_change` / `roadmap_change` 两类提案. 结构比分析更严格:
提案会进入业务写路径 (用户接受后), 因此不允许额外字段, 也不做宽容解析.
"""

from __future__ import annotations

from typing import Annotated, Literal
from uuid import UUID

from pydantic import BaseModel, ConfigDict, Field, ValidationInfo, field_validator

MAX_PROPOSALS = 10
MAX_REASON = 500
MAX_TITLE = 200
MAX_DESCRIPTION = 5000

# ==================== 请求: Rust -> Python ====================


class PlannedActivityDigest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    id: UUID
    scheduled_date: str
    starts_at: str | None = None
    ends_at: str | None = None
    planned_minutes: int = Field(ge=0, le=1440)
    activity_type: str
    title: str | None = None
    status: str


class TaskDigest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    id: UUID
    project_id: UUID
    project_name: str
    stage_id: UUID | None = None
    title: str
    status: str
    priority: int
    estimated_minutes: int | None = None


class RecentSessionDigest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    title: str | None = None
    activity_type: str
    started_at: str
    duration_minutes: int
    project_name: str | None = None
    problems: str | None = None


class ProposalContext(BaseModel):
    model_config = ConfigDict(extra="forbid")

    period_days: int = Field(ge=1, le=30)
    project_id: UUID | None = None
    planned_activities: list[PlannedActivityDigest]
    tasks: list[TaskDigest]
    recent_sessions: list[RecentSessionDigest]


class ProposeRequest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    period_days: int = Field(ge=1, le=30)
    project_id: UUID | None = None
    context: ProposalContext


# ==================== 输出: LLM -> 校验后 ====================


class ScheduleChangePayload(BaseModel):
    model_config = ConfigDict(extra="forbid")

    action: Literal["reschedule", "change_duration", "cancel"]
    scheduled_activity_id: UUID
    scheduled_date: str | None = None
    starts_at: str | None = None
    ends_at: str | None = None
    planned_minutes: int | None = Field(default=None, ge=1, le=1440)


class RoadmapChangePayload(BaseModel):
    model_config = ConfigDict(extra="forbid")

    action: Literal["create_task"]
    project_id: UUID
    title: str = Field(min_length=1, max_length=MAX_TITLE)
    description: str | None = Field(default=None, max_length=MAX_DESCRIPTION)
    stage_id: UUID | None = None
    priority: int | None = Field(default=None, ge=1, le=5)
    estimated_minutes: int | None = Field(default=None, ge=1, le=1440)

    @field_validator("title", "description", mode="before")
    @classmethod
    def _trim_text(cls, value: object, info: ValidationInfo) -> object:
        if isinstance(value, str):
            limit = MAX_TITLE if info.field_name == "title" else MAX_DESCRIPTION
            return value.strip()[:limit]
        return value


class ScheduleDraft(BaseModel):
    model_config = ConfigDict(extra="forbid")

    proposal_type: Literal["schedule_change"]
    target_type: Literal["scheduled_activity"]
    target_id: UUID
    reason: str = Field(min_length=1, max_length=MAX_REASON)
    payload: ScheduleChangePayload

    @field_validator("reason", mode="before")
    @classmethod
    def _trim_reason(cls, value: object) -> object:
        return value.strip()[:MAX_REASON] if isinstance(value, str) else value


class RoadmapDraft(BaseModel):
    model_config = ConfigDict(extra="forbid")

    proposal_type: Literal["roadmap_change"]
    target_type: Literal["learning_task"]
    target_id: None = None
    reason: str = Field(min_length=1, max_length=MAX_REASON)
    payload: RoadmapChangePayload

    @field_validator("reason", mode="before")
    @classmethod
    def _trim_reason(cls, value: object) -> object:
        return value.strip()[:MAX_REASON] if isinstance(value, str) else value


ProposalDraft = Annotated[
    ScheduleDraft | RoadmapDraft,
    Field(discriminator="proposal_type"),
]


class ProposalResult(BaseModel):
    """LLM 输出的唯一合法形态; 多一个字段即整体失败."""

    model_config = ConfigDict(extra="forbid")

    proposals: list[ProposalDraft] = Field(
        default_factory=list, max_length=MAX_PROPOSALS
    )
