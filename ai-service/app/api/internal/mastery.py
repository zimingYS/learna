from __future__ import annotations

import logging

from fastapi import APIRouter, Depends
from pydantic import ValidationError

from app.api.internal.deps import get_llm_client
from app.llm import LlmClient, LlmOutputInvalid
from app.prompts import render_mastery_prompt, system_prompt
from app.schemas.base import ApiResponse
from app.schemas.mastery import MasterySuggestRequest, MasterySuggestResult

logger = logging.getLogger(__name__)

router = APIRouter()

MAX_REPORTED_ERRORS = 3


@router.post("/mastery/suggest")
async def suggest_mastery(
    payload: MasterySuggestRequest,
    llm: LlmClient = Depends(get_llm_client),  # noqa: B008  FastAPI 依赖注入标准写法
) -> ApiResponse:
    """掌握度评价建议: 与学习分析同构——Rust 取数、Python 只管「提示词 + 模型 + 校验」。

    前置: Rust 侧规则引擎已算出证据充分程度, `insufficient` 时**不调本端点**
    (ADR-011 D8, 约束 9 的最可靠保证)。到这里来的请求证据至少 `limited`。
    """
    completion = await llm.complete_json(
        system_prompt=system_prompt(),
        user_prompt=render_mastery_prompt(context_json=payload.model_dump_json()),
    )

    try:
        result = MasterySuggestResult.model_validate(completion.content)
    except ValidationError as exc:
        # 结构不可信就整体拒绝, 不做「能捞多少捞多少」的宽容解析
        summary = _summarize(exc)
        raise LlmOutputInvalid(
            f"模型输出结构不符合约定: {summary}",
            detail=summary,
        ) from exc

    logger.info(
        "mastery suggestion done: level=%s confidence=%s",
        result.suggested_level,
        result.confidence,
    )

    return ApiResponse.ok(
        {
            "suggested_level": result.suggested_level,
            "confidence": result.confidence,
            "rationale": result.rationale,
            "evidence_summary": result.evidence_summary,
            "data_note": result.data_note,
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
