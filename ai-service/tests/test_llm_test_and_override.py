"""用户级 AI 配置覆盖与 `/internal/llm/test` 的行为测试。

覆盖: 请求头三要素齐全才覆盖, LlmClient 用 override 优先, 连接测试成功/未配置,
provider 401, 状态端点反映 override.
LLM 用 httpx.MockTransport 拦截, 不测真实模型.
"""

from __future__ import annotations

import json
from collections.abc import Callable

import httpx
import pytest
from app.api.internal.deps import _override_from_headers, get_llm_client
from app.config.settings import Settings, get_settings
from app.llm import LlmClient, LlmOverride
from app.main import app
from fastapi.testclient import TestClient

TOKEN = "test-internal-token"
HEADER = "X-Internal-Token"
LLM_HEADERS = {
    "X-LLM-Base-Url": "https://api.deepseek.com",
    "X-LLM-Model": "deepseek-chat",
    "X-LLM-Api-Key": "sk-user-key",
}
ENVELOPE_KEYS = {"code", "message", "data", "request_id", "schema_version"}

Handler = Callable[[httpx.Request], httpx.Response]


def _settings(*, configured: bool = False) -> Settings:
    if not configured:
        # 显式置空 llm_*, 否则会被根 .env 的真实配置污染, 让「未配置」用例失真
        return Settings(
            ai_service_token=TOKEN,
            llm_base_url=None,
            llm_api_key=None,
            llm_model=None,
        )
    return Settings(
        ai_service_token=TOKEN,
        llm_base_url="https://llm.example/v1",
        llm_api_key="sk-global",
        llm_model="gpt-global",
    )


def _chat_response(content: object, *, model: str = "deepseek-chat") -> httpx.Response:
    return httpx.Response(
        200,
        json={
            "model": model,
            "choices": [
                {"message": {"content": json.dumps(content, ensure_ascii=False)}}
            ],
            "usage": {"prompt_tokens": 5, "completion_tokens": 2},
        },
    )


def _use_client(
    settings: Settings, handler: Handler, override: LlmOverride | None = None
) -> None:
    transport = httpx.MockTransport(handler)
    app.dependency_overrides[get_llm_client] = lambda: LlmClient(
        settings, transport=transport, override=override
    )


def test_override_from_headers_requires_all_three() -> None:
    # 生产环境 request.headers 大小写不敏感, 用 httpx.Headers 模拟
    good = _override_from_headers(httpx.Headers(LLM_HEADERS))
    assert good == LlmOverride(
        base_url="https://api.deepseek.com",
        model="deepseek-chat",
        api_key="sk-user-key",
    )
    # 缺任一项都不覆盖, 回退全局配置
    assert (
        _override_from_headers(httpx.Headers({"X-LLM-Base-Url": "https://x"})) is None
    )
    assert _override_from_headers(httpx.Headers({})) is None


def test_client_prefers_override_over_global() -> None:
    client = LlmClient(
        _settings(configured=False),
        override=LlmOverride(
            base_url="https://x", model="user-model", api_key="sk-user-key"
        ),
    )
    assert client.configured is True
    assert client.model_name == "user-model"


def test_llm_test_success(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("AI_SERVICE_TOKEN", TOKEN)
    get_settings.cache_clear()
    _use_client(
        _settings(configured=False),
        lambda _req: _chat_response({"ok": True}),
        override=LlmOverride(
            base_url="https://x", model="deepseek-chat", api_key="sk-user-key"
        ),
    )

    with TestClient(app) as client:
        resp = client.post("/internal/llm/test", headers={HEADER: TOKEN})

    body = resp.json()
    assert resp.status_code == 200
    assert set(body) == ENVELOPE_KEYS
    assert body["data"]["ok"] is True
    assert body["data"]["model"] == "deepseek-chat"
    # 探针响应不得泄漏密钥
    assert "sk-user-key" not in json.dumps(body, ensure_ascii=False)


def test_llm_test_unconfigured(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("AI_SERVICE_TOKEN", TOKEN)
    get_settings.cache_clear()
    _use_client(_settings(configured=False), lambda _req: _chat_response({"ok": True}))

    with TestClient(app) as client:
        resp = client.post("/internal/llm/test", headers={HEADER: TOKEN})

    body = resp.json()
    assert resp.status_code == 200
    assert body["data"]["ok"] is False
    assert "未配置" in body["data"]["reason"]


def test_llm_test_provider_401(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("AI_SERVICE_TOKEN", TOKEN)
    get_settings.cache_clear()

    def handler(_req: httpx.Request) -> httpx.Response:
        return httpx.Response(401, text='{"error":"invalid api key sk-leaked"}')

    _use_client(
        _settings(configured=False),
        handler,
        override=LlmOverride(base_url="https://x", model="m", api_key="sk-user-key"),
    )

    with TestClient(app) as client:
        resp = client.post("/internal/llm/test", headers={HEADER: TOKEN})

    body = resp.json()
    assert resp.status_code == 200
    assert body["data"]["ok"] is False
    assert "401" in body["data"]["reason"]
    # provider 原始响应只进日志, 不回显
    assert "sk-leaked" not in json.dumps(body, ensure_ascii=False)


def test_status_reflects_override(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("AI_SERVICE_TOKEN", TOKEN)
    get_settings.cache_clear()
    app.dependency_overrides[get_llm_client] = lambda: LlmClient(
        _settings(configured=False),
        override=LlmOverride(
            base_url="https://x", model="user-model", api_key="sk-user-key"
        ),
    )

    with TestClient(app) as client:
        resp = client.get("/internal/status", headers={HEADER: TOKEN})

    body = resp.json()
    assert body["data"]["llm_configured"] is True
    assert body["data"]["model"] == "user-model"
