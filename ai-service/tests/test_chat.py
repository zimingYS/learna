"""`/internal/chat` 的行为测试。

LLM 用 httpx.MockTransport 拦截: 只验「历史消息与项目上下文是否进入提示词」
「结构不合法是否被拒」「未配置是否 503」。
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
CHAT = "/internal/chat"
ENVELOPE_KEYS = {"code", "message", "data", "request_id", "schema_version"}

Handler = Callable[[httpx.Request], httpx.Response]

REQUEST_BODY = {
    "messages": [
        {"role": "user", "content": "帮我总结这周的学习情况"},
        {"role": "assistant", "content": "好的, 我先看记录。"},
        {"role": "user", "content": "重点说数学。"},
    ],
    "project": {"name": "考研数学", "description": "高数强化"},
}


def _settings(*, configured: bool = True) -> Settings:
    if not configured:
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
        llm_model="deepseek-chat",
    )


def _override_llm(settings: Settings, handler: Handler) -> None:
    transport = httpx.MockTransport(handler)
    app.dependency_overrides[get_llm_client] = lambda: LlmClient(
        settings, transport=transport
    )


def _chat_response(content: object, *, model: str = "deepseek-chat") -> httpx.Response:
    return httpx.Response(
        200,
        json={
            "model": model,
            "choices": [
                {"message": {"content": json.dumps(content, ensure_ascii=False)}}
            ],
            "usage": {"prompt_tokens": 30, "completion_tokens": 20},
        },
    )


def _post(monkeypatch: pytest.MonkeyPatch, body: dict | None = None) -> httpx.Response:
    monkeypatch.setenv("AI_SERVICE_TOKEN", TOKEN)
    get_settings.cache_clear()
    with TestClient(app) as client:
        return client.post(CHAT, headers={HEADER: TOKEN}, json=body or REQUEST_BODY)


def test_chat_returns_reply(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(
        _settings(),
        lambda _req: _chat_response({"reply": "先复习数学极限。"}),
    )

    resp = _post(monkeypatch)

    body = resp.json()
    assert resp.status_code == 200
    assert set(body) == ENVELOPE_KEYS
    assert body["data"]["reply"] == "先复习数学极限。"
    assert body["data"]["model"] == "deepseek-chat"


def test_history_and_project_reach_the_prompt(monkeypatch: pytest.MonkeyPatch) -> None:
    captured: dict[str, object] = {}

    def handler(request: httpx.Request) -> httpx.Response:
        captured["payload"] = json.loads(request.content)
        return _chat_response({"reply": "好"})

    _override_llm(_settings(), handler)
    _post(monkeypatch)

    payload = captured["payload"]
    assert isinstance(payload, dict)
    system_message, user_message = payload["messages"]  # type: ignore[misc]
    system_prompt = system_message["content"]
    prompt = user_message["content"]
    # 项目上下文进 system prompt; 对话历史进 user prompt
    assert "考研数学" in system_prompt
    assert "高数强化" in system_prompt
    assert "帮我总结这周的学习情况" in prompt
    assert "重点说数学" in prompt
    # 密钥只出现在 Authorization, 不进任何提示词
    assert "sk-global" not in system_prompt
    assert "sk-global" not in prompt
    assert payload["response_format"] == {"type": "json_object"}


def test_blank_messages_are_422(monkeypatch: pytest.MonkeyPatch) -> None:
    resp = _post(monkeypatch, {"messages": []})

    assert resp.status_code == 422


def test_model_not_configured_returns_503(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(
        _settings(configured=False),
        lambda _req: _chat_response({"reply": "好"}),
    )

    resp = _post(monkeypatch)

    body = resp.json()
    assert resp.status_code == 503
    assert body["code"] == "AI_NOT_CONFIGURED"


def test_invalid_reply_structure_is_502(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(_settings(), lambda _req: _chat_response({"message": "缺少 reply"}))

    resp = _post(monkeypatch)

    body = resp.json()
    assert resp.status_code == 502
    assert body["code"] == "AI_OUTPUT_INVALID"


def _post_stream(
    monkeypatch: pytest.MonkeyPatch, body: dict | None = None
) -> httpx.Response:
    monkeypatch.setenv("AI_SERVICE_TOKEN", TOKEN)
    get_settings.cache_clear()
    with TestClient(app) as client:
        return client.post(
            "/internal/chat/stream", headers={HEADER: TOKEN}, json=body or REQUEST_BODY
        )


def test_chat_stream_emits_delta_and_done(monkeypatch: pytest.MonkeyPatch) -> None:
    def handler(_req: httpx.Request) -> httpx.Response:
        content = (
            'data: {"choices":[{"delta":{"content":"你好"}}]}\n\n'
            'data: {"choices":[{"delta":{"content":"!"}}]}\n\n'
            "data: [DONE]\n\n"
        )
        return httpx.Response(
            200, text=content, headers={"content-type": "text/event-stream"}
        )

    _override_llm(_settings(), handler)

    resp = _post_stream(monkeypatch)

    assert resp.status_code == 200
    assert "text/event-stream" in resp.headers["content-type"]
    assert '"delta": "你好"' in resp.text
    assert '"delta": "!"' in resp.text
    assert '"done": true' in resp.text


def test_chat_stream_reports_provider_error(monkeypatch: pytest.MonkeyPatch) -> None:
    def handler(_req: httpx.Request) -> httpx.Response:
        return httpx.Response(401, text='{"error":"invalid api key sk-leaked"}')

    _override_llm(_settings(), handler)

    resp = _post_stream(monkeypatch)

    assert resp.status_code == 200
    assert '"error"' in resp.text
    assert "401" in resp.text
    assert "sk-leaked" not in resp.text
