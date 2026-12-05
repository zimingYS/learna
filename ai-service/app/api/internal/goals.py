"""`/internal/goals/suggest`: 阶段目标草案。"""

from __future__ import annotations

import logging

from fastapi import APIRouter, Depends
from pydantic import ValidationError

from app.api.internal.deps import get_llm_client
from app.llm import LlmClient, LlmOutputInvalid
from app.prompts import render_goals_prompt, system_prompt
from app.schemas.base import ApiResponse
from app.schemas.goals import GoalSuggestionDraft, GoalSuggestionRequest

logger = logging.getLogger(__name__)
router = APIRouter()
MAX_REPORTED_ERRORS = 3


@router.post("/goals/suggest")
async def suggest_goals(
    payload: GoalSuggestionRequest,
    llm: LlmClient = Depends(get_llm_client),  # noqa: B008
) -> ApiResponse:
    completion = await llm.complete_json(
        system_prompt=system_prompt(),
        user_prompt=render_goals_prompt(context_json=payload.model_dump_json()),
    )
    try:
        result = GoalSuggestionDraft.model_validate(completion.content)
    except ValidationError as exc:
        summary = _summarize(exc)
        raise LlmOutputInvalid(
            f"模型输出结构不符合约定: {summary}", detail=summary
        ) from exc
    logger.info(
        "goal suggestions: count=%s model=%s", len(result.goals), completion.model
    )
    return ApiResponse.ok(
        {
            "goals": [goal.model_dump() for goal in result.goals],
            "model": completion.model,
            "prompt_tokens": completion.prompt_tokens,
            "completion_tokens": completion.completion_tokens,
        }
    )


def _summarize(exc: ValidationError) -> str:
    parts = []
    for error in exc.errors()[:MAX_REPORTED_ERRORS]:
        location = ".".join(str(item) for item in error["loc"])
        parts.append(f"{location}: {error['msg']}")
    return "; ".join(parts)
