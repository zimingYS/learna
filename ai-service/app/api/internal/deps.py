"""内部路由的依赖注入。

`get_llm_client` 单独成依赖的意义: 测试可以用 MockTransport 换掉真实网络,
同时保持端点代码不变 —— 端点要的就是「一个能出 JSON 的 LlmClient」。

用户级配置通过内部请求头 `X-LLM-*` 透传: Rust 作为唯一写入权威在调用前解密,
ai-service 只在本请求内使用、用完即弃, 不落库。三要素齐全才覆盖全局配置,
缺任一项则回退到 ai-service 的环境变量配置。
"""

from __future__ import annotations

from fastapi import Depends, Request

from app.config.settings import Settings, get_settings
from app.llm import LlmClient, LlmOverride

BASE_URL_HEADER = "x-llm-base-url"
MODEL_HEADER = "x-llm-model"
API_KEY_HEADER = "x-llm-api-key"


def _override_from_headers(headers: object) -> LlmOverride | None:
    """从请求头构造用户级覆盖; 三要素必须齐全, 否则返回 None 走全局配置。"""
    getter = getattr(headers, "get", None)
    if getter is None:
        return None
    base_url = (getter(BASE_URL_HEADER) or "").strip()
    model = (getter(MODEL_HEADER) or "").strip()
    api_key = (getter(API_KEY_HEADER) or "").strip()
    if base_url and model and api_key:
        return LlmOverride(base_url=base_url, model=model, api_key=api_key)
    return None


def get_llm_client(
    request: Request,
    settings: Settings = Depends(get_settings),  # noqa: B008  FastAPI 依赖注入标准写法
) -> LlmClient:
    return LlmClient(settings, override=_override_from_headers(request.headers))
