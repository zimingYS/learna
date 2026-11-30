"""`/internal/plans/propose-adjustment`: 生成计划调整 / 任务创建提案.

取数、归属校验与 payload 白名单的最终裁决都在 Rust 侧; Python 只负责
提示词、模型调用与严格结构校验. 提案不在这里落库.
"""

from __future__ import annotations

import logging

from fastapi import APIRouter, Depends
from pydantic import ValidationError

from app.api.internal.deps import get_llm_client
from app.llm import LlmClient, LlmOutputInvalid
from app.prompts import proposal_template, system_prompt
from app.schemas.base import ApiResponse
from app.schemas.proposals import ProposalResult, ProposeRequest

logger = logging.getLogger(__name__)

router = APIRouter()

MAX_REPORTED_ERRORS = 3
CONTEXT_PLACEHOLDER = "{{context}}"


@router.post("/plans/propose-adjustment")
async def propose_plan_adjustment(
    payload: ProposeRequest,
    llm: LlmClient = Depends(get_llm_client),  # noqa: B008  FastAPI 依赖注入标准写法
) -> ApiResponse:
    """一次提案生成: Rust 已按 owner 过滤, Python 不接收 user_id."""
    completion = await llm.complete_json(
        system_prompt=system_prompt(),
        user_prompt=proposal_template().replace(
            CONTEXT_PLACEHOLDER, payload.context.model_dump_json()
        ),
    )

    try:
        result = ProposalResult.model_validate(completion.content)
    except ValidationError as exc:
        summary = _summarize(exc)
        raise LlmOutputInvalid(
            f"模型输出结构不符合约定: {summary}",
            detail=summary,
        ) from exc

    logger.info(
        "proposals generated: count=%s types=%s",
        len(result.proposals),
        [item.proposal_type for item in result.proposals],
    )

    return ApiResponse.ok(
        {
            "proposals": [item.model_dump(mode="json") for item in result.proposals],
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
