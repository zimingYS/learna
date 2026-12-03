from __future__ import annotations

import json
import logging
import time
from collections.abc import AsyncIterator
from dataclasses import dataclass
from typing import Any

import httpx

from app.config.settings import Settings
from app.llm.errors import (
    LlmNotConfigured,
    LlmOutputInvalid,
    LlmTimeout,
    LlmUpstreamError,
)

logger = logging.getLogger(__name__)

CHAT_COMPLETIONS_PATH = "/chat/completions"
ERROR_BODY_LIMIT = 300
CONTENT_PREVIEW_LIMIT = 120
CONNECT_TIMEOUT_SECONDS = 5.0


@dataclass(frozen=True, slots=True)
class LlmOverride:
    """用户级 LLM 配置覆盖; 由 Rust 在单次内部请求头中传入, 不持久化。"""

    base_url: str
    api_key: str
    model: str


@dataclass(frozen=True, slots=True)
class LlmCompletion:
    """一次成功的结构化补全; 只保留可安全记录的量, 不含密钥与 header"""

    content: dict[str, Any]
    model: str
    prompt_tokens: int | None = None
    completion_tokens: int | None = None


@dataclass(frozen=True, slots=True)
class LlmToolCall:
    """模型请求执行的一次工具调用; arguments 为 JSON 字符串。"""

    id: str
    name: str
    arguments: str


@dataclass(frozen=True, slots=True)
class LlmToolReply:
    """带 tools 的对话结果: 要么是最终文本, 要么是工具调用请求。"""

    content: str | None
    tool_calls: list[LlmToolCall]
    model: str


class LlmClient:
    """OpenAI 兼容 chat/completions 客户端, 强制 JSON 对象输出"""

    def __init__(
        self,
        settings: Settings,
        *,
        transport: httpx.AsyncBaseTransport | None = None,
        override: LlmOverride | None = None,
    ) -> None:
        self._settings = settings
        # 只在测试里注入 MockTransport; 生产走默认连接池
        self._transport = transport
        # 有 override 时优先使用用户配置, 否则回退到 settings 的全局配置
        self._override = override

    @property
    def configured(self) -> bool:
        if self._override is not None:
            return bool(
                self._override.base_url
                and self._override.api_key
                and self._override.model
            )
        return self._settings.llm_ready

    @property
    def model_name(self) -> str:
        if self._override is not None:
            return self._override.model
        return self._settings.llm_name

    @property
    def _api_base(self) -> str:
        if self._override is not None:
            return self._override.base_url.strip().rstrip("/")
        return self._settings.llm_api_base

    @property
    def _secret(self) -> str:
        if self._override is not None:
            return self._override.api_key.strip()
        return self._settings.llm_secret

    async def complete_json(
        self, *, system_prompt: str, user_prompt: str
    ) -> LlmCompletion:
        if not self.configured:
            raise LlmNotConfigured(
                "AI 模型未配置: 需要 LLM_BASE_URL / LLM_API_KEY / LLM_MODEL 三项"
            )

        payload: dict[str, Any] = {
            "model": self.model_name,
            "messages": [
                {"role": "system", "content": system_prompt},
                {"role": "user", "content": user_prompt},
            ],
            "temperature": 0.3,
            "max_tokens": self._settings.llm_max_output_tokens,
            # OpenAI 与 DeepSeek 都支持; 明确要求 JSON 对象, 减少「散文 + JSON 片段」
            "response_format": {"type": "json_object"},
            "stream": False,
        }
        headers = {
            "Authorization": f"Bearer {self._secret}",
            "Content-Type": "application/json",
        }
        url = f"{self._api_base}{CHAT_COMPLETIONS_PATH}"

        started = time.perf_counter()
        try:
            async with httpx.AsyncClient(
                timeout=httpx.Timeout(
                    self._settings.llm_timeout_seconds,
                    connect=CONNECT_TIMEOUT_SECONDS,
                ),
                transport=self._transport,
            ) as client:
                response = await client.post(url, json=payload, headers=headers)
        except httpx.TimeoutException as exc:
            logger.warning(
                "llm timeout: model=%s limit_s=%s",
                self.model_name,
                self._settings.llm_timeout_seconds,
            )
            raise LlmTimeout(
                f"模型调用超时(上限 {self._settings.llm_timeout_seconds:g} 秒)"
            ) from exc
        except httpx.RequestError as exc:
            # 连接拒绝 / DNS / TLS 一律视为上游不可达; 不把完整 URL 抛给前端
            logger.warning("llm unreachable: model=%s", self.model_name)
            raise LlmUpstreamError("模型服务不可达") from exc

        elapsed_ms = int((time.perf_counter() - started) * 1000)

        if response.status_code >= 400:
            hint = " (密钥无效或权限不足)" if response.status_code in (401, 403) else ""
            logger.warning(
                "llm rejected: status=%s model=%s elapsed_ms=%s",
                response.status_code,
                self.model_name,
                elapsed_ms,
            )
            raise LlmUpstreamError(
                f"模型服务返回 {response.status_code}{hint}",
                detail=response.text[:ERROR_BODY_LIMIT],
            )

        try:
            body = response.json()
        except ValueError as exc:
            raise LlmOutputInvalid("模型响应不是合法 JSON") from exc

        completion = LlmCompletion(
            content=_extract_json_object(body),
            model=str(body.get("model") or self.model_name),
            prompt_tokens=_as_int((body.get("usage") or {}).get("prompt_tokens")),
            completion_tokens=_as_int(
                (body.get("usage") or {}).get("completion_tokens")
            ),
        )
        logger.info(
            "llm completed: model=%s elapsed_ms=%s prompt=%s completion=%s",
            completion.model,
            elapsed_ms,
            completion.prompt_tokens,
            completion.completion_tokens,
        )
        return completion

    async def stream_text(
        self, *, system_prompt: str, user_prompt: str
    ) -> AsyncIterator[str]:
        """流式文本补全: 逐段 yield content delta, 供 SSE 直出。"""
        if not self.configured:
            raise LlmNotConfigured(
                "AI 模型未配置: 需要 LLM_BASE_URL / LLM_API_KEY / LLM_MODEL 三项"
            )

        payload: dict[str, Any] = {
            "model": self.model_name,
            "messages": [
                {"role": "system", "content": system_prompt},
                {"role": "user", "content": user_prompt},
            ],
            "temperature": 0.4,
            "max_tokens": self._settings.llm_max_output_tokens,
            "stream": True,
        }
        headers = {
            "Authorization": f"Bearer {self._secret}",
            "Content-Type": "application/json",
        }
        url = f"{self._api_base}{CHAT_COMPLETIONS_PATH}"

        try:
            async with (
                httpx.AsyncClient(
                    timeout=httpx.Timeout(
                        self._settings.llm_timeout_seconds,
                        connect=CONNECT_TIMEOUT_SECONDS,
                    ),
                    transport=self._transport,
                ) as client,
                client.stream("POST", url, json=payload, headers=headers) as response,
            ):
                if response.status_code >= 400:
                    body = (await response.aread()).decode("utf-8", errors="replace")[
                        :ERROR_BODY_LIMIT
                    ]
                    hint = (
                        " (密钥无效或权限不足)"
                        if response.status_code in (401, 403)
                        else ""
                    )
                    logger.warning(
                        "llm stream rejected: status=%s model=%s",
                        response.status_code,
                        self.model_name,
                    )
                    raise LlmUpstreamError(
                        f"模型服务返回 {response.status_code}{hint}",
                        detail=body,
                    )

                async for line in response.aiter_lines():
                    if not line.startswith("data:"):
                        continue
                    data = line[len("data:") :].strip()
                    if data == "[DONE]":
                        break
                    try:
                        chunk = json.loads(data)
                    except ValueError:
                        continue
                    choices = chunk.get("choices") or []
                    if not choices:
                        continue
                    delta = (choices[0].get("delta") or {}).get("content")
                    if isinstance(delta, str) and delta:
                        yield delta
        except httpx.TimeoutException as exc:
            logger.warning(
                "llm stream timeout: model=%s limit_s=%s",
                self.model_name,
                self._settings.llm_timeout_seconds,
            )
            raise LlmTimeout(
                f"模型调用超时(上限 {self._settings.llm_timeout_seconds:g} 秒)"
            ) from exc
        except httpx.RequestError as exc:
            logger.warning("llm stream unreachable: model=%s", self.model_name)
            raise LlmUpstreamError("模型服务不可达") from exc

    async def complete_with_tools(
        self,
        *,
        system_prompt: str,
        messages: list[dict[str, Any]],
        tools: list[dict[str, Any]],
    ) -> LlmToolReply:
        """一次带 tools 的对话补全: 返回纯文本回复或工具调用请求。"""
        if not self.configured:
            raise LlmNotConfigured(
                "AI 模型未配置: 需要 LLM_BASE_URL / LLM_API_KEY / LLM_MODEL 三项"
            )

        payload: dict[str, Any] = {
            "model": self.model_name,
            "messages": [{"role": "system", "content": system_prompt}, *messages],
            "temperature": 0.3,
            "max_tokens": self._settings.llm_max_output_tokens,
            "tools": tools,
            "tool_choice": "auto",
            "stream": False,
        }
        headers = {
            "Authorization": f"Bearer {self._secret}",
            "Content-Type": "application/json",
        }
        url = f"{self._api_base}{CHAT_COMPLETIONS_PATH}"

        try:
            async with httpx.AsyncClient(
                timeout=httpx.Timeout(
                    self._settings.llm_timeout_seconds,
                    connect=CONNECT_TIMEOUT_SECONDS,
                ),
                transport=self._transport,
            ) as client:
                response = await client.post(url, json=payload, headers=headers)
        except httpx.TimeoutException as exc:
            logger.warning("llm tools timeout: model=%s", self.model_name)
            raise LlmTimeout(
                f"模型调用超时(上限 {self._settings.llm_timeout_seconds:g} 秒)"
            ) from exc
        except httpx.RequestError as exc:
            logger.warning("llm tools unreachable: model=%s", self.model_name)
            raise LlmUpstreamError("模型服务不可达") from exc

        if response.status_code >= 400:
            hint = " (密钥无效或权限不足)" if response.status_code in (401, 403) else ""
            logger.warning(
                "llm tools rejected: status=%s model=%s",
                response.status_code,
                self.model_name,
            )
            raise LlmUpstreamError(
                f"模型服务返回 {response.status_code}{hint}",
                detail=response.text[:ERROR_BODY_LIMIT],
            )

        try:
            body = response.json()
        except ValueError as exc:
            raise LlmOutputInvalid("模型响应不是合法 JSON") from exc

        choices = body.get("choices") or []
        if not isinstance(choices, list) or not choices:
            raise LlmOutputInvalid("模型响应缺少 choices")
        first = choices[0] if isinstance(choices[0], dict) else {}
        message = first.get("message") if isinstance(first, dict) else {}
        message = message if isinstance(message, dict) else {}

        content = message.get("content")
        content = (
            content.strip() if isinstance(content, str) and content.strip() else None
        )

        calls: list[LlmToolCall] = []
        raw_calls = message.get("tool_calls")
        for index, raw in enumerate(raw_calls if isinstance(raw_calls, list) else []):
            if not isinstance(raw, dict):
                continue
            function = raw.get("function") or {}
            name = function.get("name") if isinstance(function, dict) else None
            if not isinstance(name, str) or not name:
                continue
            arguments = (
                function.get("arguments") if isinstance(function, dict) else None
            )
            if not isinstance(arguments, str):
                arguments = json.dumps(arguments or {}, ensure_ascii=False)
            calls.append(
                LlmToolCall(
                    id=str(raw.get("id") or f"call_{index}"),
                    name=name,
                    arguments=arguments,
                )
            )

        if content is None and not calls:
            raise LlmOutputInvalid("模型既未返回文本也未返回工具调用")

        return LlmToolReply(
            content=content,
            tool_calls=calls,
            model=str(body.get("model") or self.model_name),
        )


def _extract_json_object(body: dict[str, Any]) -> dict[str, Any]:
    """从 chat/completions 响应里取 content 并解析成对象"""
    choices = body.get("choices")
    if not isinstance(choices, list) or not choices:
        raise LlmOutputInvalid("模型响应缺少 choices")

    first = choices[0]
    message = first.get("message") if isinstance(first, dict) else None
    content = message.get("content") if isinstance(message, dict) else None
    if not isinstance(content, str) or not content.strip():
        raise LlmOutputInvalid("模型未返回内容")

    text = _strip_code_fence(content.strip())
    try:
        parsed = json.loads(text)
    except ValueError as exc:
        raise LlmOutputInvalid(
            "模型输出不是合法 JSON", detail=text[:CONTENT_PREVIEW_LIMIT]
        ) from exc

    if not isinstance(parsed, dict):
        raise LlmOutputInvalid("模型输出的 JSON 顶层必须是对象")
    return parsed


def _strip_code_fence(text: str) -> str:
    """部分 provider 仍会把 JSON 包在 ```json 块里, 剥掉再解析"""
    if not text.startswith("```"):
        return text
    lines = text.split("\n", 1)
    inner = lines[1] if len(lines) > 1 else ""
    if inner.rstrip().endswith("```"):
        inner = inner.rstrip()[: -len("```")]
    return inner.strip()


def _as_int(value: object) -> int | None:
    return value if isinstance(value, int) else None
