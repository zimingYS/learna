from __future__ import annotations

from fastapi import APIRouter, Depends

from app.config.settings import Settings, get_settings
from app.schemas.base import ApiResponse

router = APIRouter()


@router.get("/status")
async def internal_status(
    settings: Settings = Depends(get_settings),  # noqa: B008  FastAPI 依赖注入标准写法
) -> ApiResponse:
    """供 Rust Gateway 判断「能力是否可用」。

    只回两项: 是否配置齐了模型三要素、用的是哪个模型。
    不回 base_url 与 key (连掩码都不回) —— Rust 与浏览器都不需要这些信息。
    """
    return ApiResponse.ok(
        {
            "llm_configured": settings.llm_ready,
            "model": settings.llm_name or None,
        }
    )
