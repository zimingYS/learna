"""LLM provider 抽象: 只认 OpenAI 兼容的 chat/completions + JSON 对象输出"""

from __future__ import annotations

from app.llm.client import LlmClient, LlmCompletion, LlmOverride
from app.llm.errors import (
    LlmError,
    LlmNotConfigured,
    LlmOutputInvalid,
    LlmTimeout,
    LlmUpstreamError,
)

__all__ = [
    "LlmClient",
    "LlmCompletion",
    "LlmError",
    "LlmNotConfigured",
    "LlmOutputInvalid",
    "LlmOverride",
    "LlmTimeout",
    "LlmUpstreamError",
]
