"""`/internal/questions/generate`: 生成练习题候选.

取数与归属校验在 Rust 侧; 本端点只调模型并做严格结构校验.
候选不落正式题库, 由 Rust 以 pending_review 写入, 用户 approve 后才进入统计.
"""

from __future__ import annotations

import logging

from fastapi import APIRouter, Depends
from pydantic import ValidationError

from app.api.internal.deps import get_llm_client
from app.llm import LlmClient, LlmOutputInvalid
from app.prompts import render_question_prompt, system_prompt
from app.schemas.base import ApiResponse
from app.schemas.questions import QuestionBatch, QuestionGenerateRequest

logger = logging.getLogger(__name__)

router = APIRouter()

MAX_REPORTED_ERRORS = 3


@router.post("/questions/generate")
async def generate_questions(
    payload: QuestionGenerateRequest,
    llm: LlmClient = Depends(get_llm_client),  # noqa: B008  FastAPI 依赖注入标准写法
) -> ApiResponse:
    completion = await llm.complete_json(
        system_prompt=system_prompt(),
        user_prompt=render_question_prompt(context_json=payload.model_dump_json()),
    )

    try:
        result = QuestionBatch.model_validate(completion.content)
    except ValidationError as exc:
        summary = _summarize(exc)
        raise LlmOutputInvalid(
            f"模型输出结构不符合约定: {summary}",
            detail=summary,
        ) from exc

    logger.info(
        "question drafts generated: type=%s count=%s model=%s",
        payload.question_type,
        len(result.questions),
        completion.model,
    )

    return ApiResponse.ok(
        {
            "questions": [item.model_dump() for item in result.questions],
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
