from __future__ import annotations

import time

from fastapi import APIRouter, Depends

from app.api.internal.deps import get_llm_client
from app.llm import LlmClient, LlmError
from app.schemas.base import ApiResponse

router = APIRouter()

# 探针提示词尽量小: 只验证「能连上、能拿到合法 JSON 结构」, 不追求语义
_PROBE_SYSTEM = "你是一个连通性探针, 只返回 JSON 对象。"
_PROBE_USER = '请只返回 JSON 对象 {"ok": true}。'


@router.post("/llm/test")
async def test_llm(
    llm: LlmClient = Depends(get_llm_client),  # noqa: B008  FastAPI 依赖注入标准写法
) -> ApiResponse:
    """真实发起一次极小模型调用, 验证用户配置的 provider / key / model 是否可用。

    无论成功失败都回 200: 失败原因在 `data.reason` 里给出(已脱敏, 不含密钥),
    这样前端能区分「配置错误」与「ai-service 整体不可达」。
    """
    if not llm.configured:
        return ApiResponse.ok(
            {
                "ok": False,
                "model": None,
                "latency_ms": None,
                "reason": "未配置模型三要素",
            }
        )

    started = time.perf_counter()
    try:
        completion = await llm.complete_json(
            system_prompt=_PROBE_SYSTEM,
            user_prompt=_PROBE_USER,
        )
    except LlmError as exc:
        return ApiResponse.ok(
            {
                "ok": False,
                "model": llm.model_name or None,
                "latency_ms": int((time.perf_counter() - started) * 1000),
                "reason": exc.message,
            }
        )

    return ApiResponse.ok(
        {
            "ok": True,
            "model": completion.model,
            "latency_ms": int((time.perf_counter() - started) * 1000),
            "reason": None,
        }
    )
