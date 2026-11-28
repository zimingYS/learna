from __future__ import annotations

import logging

from fastapi import APIRouter, Depends
from pydantic import ValidationError

from app.api.internal.deps import get_llm_client
from app.llm import LlmClient, LlmOutputInvalid
from app.prompts import render_user_prompt, system_prompt
from app.schemas.analysis import AnalysisRequest, AnalysisResult
from app.schemas.base import ApiResponse

logger = logging.getLogger(__name__)

router = APIRouter()

MAX_REPORTED_ERRORS = 3


@router.post("/learning/analyze")
async def analyze_learning(
    payload: AnalysisRequest,
    llm: LlmClient = Depends(get_llm_client),  # noqa: B008  FastAPI 依赖注入标准写法
) -> ApiResponse:
    """一次学习分析: 取数与归属校验已在 Rust 侧完成, 这里只管「提示词 + 模型 + 校验」。

    刻意不接收 user_id, 也不回查任何数据库 —— Python 侧拿到的只有 Rust 已经
    过滤好的数据快照, 从结构上杜绝「Python 自己去查别人数据」的可能。
    """
    completion = await llm.complete_json(
        system_prompt=system_prompt(),
        user_prompt=render_user_prompt(
            analysis_type=payload.analysis_type,
            context_json=payload.context.model_dump_json(),
            period_days=payload.period_days,
            focus=payload.focus,
        ),
    )

    try:
        result = AnalysisResult.model_validate(completion.content)
    except ValidationError as exc:
        # 结构不可信就整体拒绝, 不做「能捞多少捞多少」的宽容解析
        summary = _summarize(exc)
        raise LlmOutputInvalid(
            f"模型输出结构不符合约定: {summary}",
            detail=summary,
        ) from exc

    logger.info(
        "analysis done: type=%s findings=%s problems=%s suggestions=%s",
        payload.analysis_type.value,
        len(result.findings),
        len(result.problems),
        len(result.suggestions),
    )

    return ApiResponse.ok(
        {
            "analysis_type": payload.analysis_type.value,
            "headline": result.headline,
            "findings": [item.model_dump() for item in result.findings],
            "problems": [item.model_dump() for item in result.problems],
            "suggestions": [item.model_dump() for item in result.suggestions],
            "data_note": result.data_note,
            "model": completion.model,
            "prompt_tokens": completion.prompt_tokens,
            "completion_tokens": completion.completion_tokens,
        }
    )


def _summarize(exc: ValidationError) -> str:
    """把 pydantic 错误压成一行, 只保留前几个, 足够定位是哪个字段不听话"""
    parts = []
    for error in exc.errors()[:MAX_REPORTED_ERRORS]:
        location = ".".join(str(item) for item in error["loc"])
        parts.append(f"{location}: {error['msg']}")
    return "; ".join(parts)
