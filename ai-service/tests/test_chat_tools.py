"""`/internal/chat/tools` 的行为测试。

只验协议: 模型返回 tool_calls 时原样透出、返回文本时作为 reply、
以及 tool 结果消息能正确进入下一轮提示词。真实工具执行由 Rust 测试覆盖。
"""

from __future__ import annotations

import json
from collections.abc import Callable

import httpx
import pytest
from app.api.internal.deps import get_llm_client
from app.config.settings import Settings, get_settings
from app.llm import LlmClient
from app.main import app
from fastapi.testclient import TestClient

TOKEN = "test-internal-token"
HEADER = "X-Internal-Token"
URL = "/internal/chat/tools"
ENVELOPE_KEYS = {"code", "message", "data", "request_id", "schema_version"}

Handler = Callable[[httpx.Request], httpx.Response]

TOOLS = [
    {
        "type": "function",
        "function": {
            "name": "list_projects",
            "description": "列出项目",
            "parameters": {
                "type": "object",
                "properties": {},
                "additionalProperties": False,
            },
        },
    }
]

REQUEST = {
    "messages": [{"role": "user", "content": "我有几个项目?"}],
    "tools": TOOLS,
}


def _settings() -> Settings:
    return Settings(
        ai_service_token=TOKEN,
        llm_base_url="https://llm.example/v1",
        llm_api_key="sk-global",
        llm_model="deepseek-chat",
    )


def _override_llm(handler: Handler) -> None:
    transport = httpx.MockTransport(handler)
    app.dependency_overrides[get_llm_client] = lambda: LlmClient(
        _settings(), transport=transport
    )


def _post(monkeypatch: pytest.MonkeyPatch, body: dict | None = None) -> httpx.Response:
    monkeypatch.setenv("AI_SERVICE_TOKEN", TOKEN)
    get_settings.cache_clear()
    with TestClient(app) as client:
        return client.post(URL, headers={HEADER: TOKEN}, json=body or REQUEST)


def _response(message: dict) -> httpx.Response:
    return httpx.Response(
        200,
        json={"model": "deepseek-chat", "choices": [{"message": message}]},
    )


def test_tool_calls_are_relayed(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(
        lambda _req: _response(
            {
                "content": None,
                "tool_calls": [
                    {
                        "id": "call_1",
                        "type": "function",
                        "function": {"name": "list_projects", "arguments": "{}"},
                    }
                ],
            }
        )
    )

    resp = _post(monkeypatch)

    body = resp.json()
    assert resp.status_code == 200
    assert set(body) == ENVELOPE_KEYS
    assert body["data"]["reply"] is None
    assert body["data"]["tool_calls"] == [
        {"id": "call_1", "name": "list_projects", "arguments": "{}"}
    ]


def test_final_reply_is_returned(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(lambda _req: _response({"content": "你有 1 个项目"}))

    resp = _post(monkeypatch)

    body = resp.json()
    assert body["data"]["reply"] == "你有 1 个项目"
    assert body["data"]["tool_calls"] == []


def test_tool_result_message_reaches_next_round(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    captured: dict[str, object] = {}

    def handler(request: httpx.Request) -> httpx.Response:
        captured["payload"] = json.loads(request.content)
        return _response({"content": "你有 1 个项目"})

    _override_llm(handler)

    body = {
        "messages": [
            {"role": "user", "content": "我有几个项目?"},
            {
                "role": "assistant",
                "content": None,
                "tool_calls": [
                    {
                        "id": "call_1",
                        "type": "function",
                        "function": {"name": "list_projects", "arguments": "{}"},
                    }
                ],
            },
            {"role": "tool", "content": '[{"name": "数学"}]', "tool_call_id": "call_1"},
        ],
        "tools": TOOLS,
    }

    _post(monkeypatch, body)

    payload = captured["payload"]
    assert isinstance(payload, dict)
    messages = payload["messages"]
    assert messages[-1]["role"] == "tool"
    assert messages[-1]["tool_call_id"] == "call_1"
    assert "数学" in messages[-1]["content"]
