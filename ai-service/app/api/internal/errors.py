from __future__ import annotations

import logging

from fastapi import FastAPI, Request
from fastapi.responses import JSONResponse

from app.llm import LlmError
from app.schemas.base import ApiResponse

logger = logging.getLogger(__name__)


def install_llm_error_handler(app: FastAPI) -> None:
    """把 LLM 失败统一成内部信封。

    provider 的原始响应体只写服务端日志, 不进 HTTP 响应 —— 它可能回显
    请求片段(含提示词内容), 属于不该外泄的内部信息。
    """

    @app.exception_handler(LlmError)
    async def _handler(_request: Request, exc: LlmError) -> JSONResponse:
        logger.warning(
            "llm error: code=%s message=%s detail=%s",
            exc.code,
            exc.message,
            exc.detail,
        )
        return JSONResponse(
            status_code=exc.status_code,
            content=ApiResponse.error(exc.code, exc.message).model_dump(),
        )
