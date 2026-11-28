"""内部路由的依赖注入。

`get_llm_client` 单独成依赖的意义: 测试可以用 MockTransport 换掉真实网络,
同时保持端点代码不变 —— 端点要的就是「一个能出 JSON 的 LlmClient」。
"""

from __future__ import annotations

from fastapi import Depends

from app.config.settings import Settings, get_settings
from app.llm import LlmClient


def get_llm_client(
    settings: Settings = Depends(get_settings),  # noqa: B008  FastAPI 依赖注入标准写法
) -> LlmClient:
    return LlmClient(settings)
