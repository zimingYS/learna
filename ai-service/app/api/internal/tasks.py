"""`/internal/tasks/breakdown`: 将阶段目标拆解为任务草案.

项目/目标归属校验在 Rust 侧;本端点只调模型并做严格结构校验。
草案不落库,由 Rust 在用户确认后调用正式任务接口创建。
"""

from __future__ import annotations

import logging

from fastapi import APIRouter, Depends
from pydantic import ValidationError

from app.api.internal.deps import get_llm_client
from app.llm import LlmClient, LlmOutputInvalid
from app.prompts import render_task_breakdown_prompt, system_prompt
from app.schemas.base import ApiResponse
from app.schemas.tasks import TaskBreakdownDraft, TaskBreakdownRequest

logger = logging.getLogger(__name__)

router = APIRouter()

MAX_REPORTED_ERRORS = 3


@router.post("/tasks/breakdown")
async def breakdown_tasks(
    payload: TaskBreakdownRequest,
    llm: LlmClient = Depends(get_llm_client),  # noqa: B008  FastAPI 依赖注入标准写法
) -> ApiResponse:
    completion = await llm.complete_json(
        system_prompt=system_prompt(),
        user_prompt=render_task_breakdown_prompt(
            context_json=payload.model_dump_json()
        ),
    )

    try:
        result = TaskBreakdownDraft.model_validate(completion.content)
    except ValidationError as exc:
        summary = _summarize(exc)
        raise LlmOutputInvalid(
            f"模型输出结构不符合约定: {summary}",
            detail=summary,
        ) from exc

    logger.info(
        "task drafts generated: count=%s model=%s",
        len(result.tasks),
        completion.model,
    )

    return ApiResponse.ok(
        {
            "tasks": [item.model_dump() for item in result.tasks],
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
