"""Mastery suggestion input/output models (M06 phase 2 / ADR-011 D8).

Separate from `AnalysisResult`: a mastery suggestion is "one level + rationale",
not a three-section list; forcing them into one shape wastes fields.

Strictness matches `analysis.py`:
- Missing field / type error / level out of range / empty string -> reject
- Overlong text -> normalize by truncation (redundant only, no semantic change)

Business caps (evidence-adequacy level ceiling) are NOT validated here -- Python
handles structure only; business rules are re-checked by Rust per ADR-011 D3,
with out-of-range results rejected as upstream error 502.
"""

from __future__ import annotations

from typing import Literal

from pydantic import BaseModel, ConfigDict, Field, field_validator

MAX_RATIONALE = 800
MAX_EVIDENCE_SUMMARY = 800
MAX_DATA_NOTE = 300
MAX_CONTENT_TITLE = 200
MAX_EVIDENCE_ITEM = 160
MAX_EVIDENCE_ITEMS = 20

SuggestedLevel = Literal[0, 1, 2, 3, 4]


class MasteryEvidenceItem(BaseModel):
    """One real evidence digest; id from Rust DB, model sees but never fabricates."""

    model_config = ConfigDict(extra="forbid")

    evidence_type: str
    title: str | None = None
    description: str | None = None

    @field_validator("title", "description", mode="before")
    @classmethod
    def _trim(cls, value: object) -> object:
        if isinstance(value, str) and len(value) > MAX_EVIDENCE_ITEM:
            return value[:MAX_EVIDENCE_ITEM]
        return value


class MasterySuggestRequest(BaseModel):
    """Rust 侧完成取数/归属过滤后送来的判定快照。"""

    model_config = ConfigDict(extra="forbid")

    content_title: str = Field(min_length=1, max_length=MAX_CONTENT_TITLE)
    content_type: str
    self_level: int | None = Field(default=None, ge=0, le=4)
    recognized_level: int | None = Field(default=None, ge=0, le=4)
    evidence_adequacy: str
    objective_count: int = Field(ge=0)
    practice_sessions: int = Field(ge=0)
    session_count: int = Field(ge=0)
    active_days: int = Field(ge=0)
    evidence_count: int = Field(ge=0)
    evidence: list[MasteryEvidenceItem]

    @field_validator("evidence", mode="before")
    @classmethod
    def _cap_items(cls, value: object) -> object:
        if not isinstance(value, list):
            return value
        return value[:MAX_EVIDENCE_ITEMS]


class MasterySuggestResult(BaseModel):
    """The only valid LLM output shape; extra field fails validation (extra=forbid).

    `suggested_level = None` means "insufficient evidence, model refuses level";
    Rust will not persist a row in that case.
    """

    model_config = ConfigDict(extra="forbid")

    suggested_level: SuggestedLevel | None = None
    confidence: float | None = Field(default=None, ge=0, le=1)
    rationale: str = Field(min_length=1)
    evidence_summary: str = Field(min_length=1)
    data_note: str | None = None

    @field_validator("rationale", mode="before")
    @classmethod
    def _trim_rationale(cls, value: object) -> object:
        return _trim(value, MAX_RATIONALE)

    @field_validator("evidence_summary", mode="before")
    @classmethod
    def _trim_summary(cls, value: object) -> object:
        return _trim(value, MAX_EVIDENCE_SUMMARY)

    @field_validator("data_note", mode="before")
    @classmethod
    def _trim_note(cls, value: object) -> object:
        return None if value is None else _trim(value, MAX_DATA_NOTE)


def _trim(value: object, limit: int) -> object:
    if isinstance(value, str) and len(value) > limit:
        return value[:limit]
    return value
