"""`/internal/roadmaps/generate`: 生成学习路线草案.

取数与项目归属校验在 Rust 侧; 本端点只调模型并做严格结构校验.
阶段草案不落库, 由 Rust 在事务中写 roadmaps(draft) + stages.
"""

from __future__ import annotations

import logging

from fastapi import APIRouter, Depends
from pydantic import ValidationError

from app.api.internal.deps import get_llm_client
from app.llm import LlmClient, LlmOutputInvalid
from app.prompts import render_roadmap_prompt, system_prompt
from app.schemas.base import ApiResponse
from app.schemas.roadmaps import RoadmapDraft, RoadmapGenerateRequest

logger = logging.getLogger(__name__)

router = APIRouter()

MAX_REPORTED_ERRORS = 3


@router.post("/roadmaps/generate")
async def generate_roadmap(
    payload: RoadmapGenerateRequest,
    llm: LlmClient = Depends(get_llm_client),  # noqa: B008  FastAPI 依赖注入标准写法
) -> ApiResponse:
    completion = await llm.complete_json(
        system_prompt=system_prompt(),
        user_prompt=render_roadmap_prompt(
            context_json=payload.model_dump_json(),
        ),
    )

    try:
        result = RoadmapDraft.model_validate(completion.content)
    except ValidationError as exc:
        summary = _summarize(exc)
        raise LlmOutputInvalid(
            f"模型输出结构不符合约定: {summary}",
            detail=summary,
        ) from exc

    logger.info(
        "roadmap draft generated: stages=%s model=%s",
        len(result.stages),
        completion.model,
    )

    return ApiResponse.ok(
        {
            "summary": result.summary,
            "stages": [item.model_dump() for item in result.stages],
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
