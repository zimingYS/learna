from __future__ import annotations

from fastapi import APIRouter, Depends

from app.api.internal.deps import get_llm_client
from app.llm import LlmClient
from app.schemas.base import ApiResponse

router = APIRouter()


@router.get("/status")
async def internal_status(
    llm: LlmClient = Depends(get_llm_client),  # noqa: B008  FastAPI 依赖注入标准写法
) -> ApiResponse:
    """供 Rust Gateway 判断「能力是否可用」。

    只回两项: 是否配置齐了模型三要素、用的是哪个模型。
    不回 base_url 与 key (连掩码都不回) —— Rust 与浏览器都不需要这些信息。
    若请求头带了用户级配置, 则以用户配置为准。
    """
    return ApiResponse.ok(
        {
            "llm_configured": llm.configured,
            "model": llm.model_name or None,
        }
    )
