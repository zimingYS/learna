"""`/internal/priority/suggest` 行为测试。"""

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
ENDPOINT = "/internal/priority/suggest"
Handler = Callable[[httpx.Request], httpx.Response]

REQUEST_BODY = {
    "project_name": "28考研",
    "project_description": "考研备考",
    "deadline_type": "fixed",
    "deadline_at": "2026-12-31T00:00:00Z",
    "project_context": {
        "name": "28考研",
        "description": "考研备考",
        "project_type": "study",
        "status": "active",
        "deadline_type": "fixed",
    },
}
VALID_RESULT = {
    "suggested_level": 5,
    "rationale": "项目有固定截止日期,且直接关系到长期目标。",
    "confidence": "high",
}


def _settings() -> Settings:
    return Settings(
        ai_service_token=TOKEN,
        llm_base_url="https://llm.example/v1",
        llm_api_key="sk-test-secret",
        llm_model="deepseek-chat",
    )


def _override_llm(handler: Handler) -> None:
    transport = httpx.MockTransport(handler)
    app.dependency_overrides[get_llm_client] = lambda: LlmClient(
        _settings(), transport=transport
    )


def _chat_response(content: object, *, model: str = "deepseek-chat") -> httpx.Response:
    return httpx.Response(
        200,
        json={
            "model": model,
            "choices": [
                {"message": {"content": json.dumps(content, ensure_ascii=False)}}
            ],
            "usage": {"prompt_tokens": 50, "completion_tokens": 20},
        },
    )


def _post(monkeypatch: pytest.MonkeyPatch) -> httpx.Response:
    monkeypatch.setenv("AI_SERVICE_TOKEN", TOKEN)
    get_settings.cache_clear()
    with TestClient(app) as client:
        return client.post(ENDPOINT, headers={HEADER: TOKEN}, json=REQUEST_BODY)


def test_priority_suggestion_returns_level(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(lambda _request: _chat_response(VALID_RESULT))
    response = _post(monkeypatch)
    assert response.status_code == 200
    data = response.json()["data"]
    assert data["suggested_level"] == 5
    assert data["confidence"] == "high"


def test_priority_context_reaches_prompt(monkeypatch: pytest.MonkeyPatch) -> None:
    captured: dict[str, object] = {}

    def handler(request: httpx.Request) -> httpx.Response:
        captured["payload"] = json.loads(request.content)
        return _chat_response(VALID_RESULT)

    _override_llm(handler)
    _post(monkeypatch)
    payload = captured["payload"]
    assert isinstance(payload, dict)
    _system, user_message = payload["messages"]
    prompt = user_message["content"]
    assert "28考研" in prompt
    assert "考研备考" in prompt
    assert "sk-test-secret" not in prompt


def test_priority_level_out_of_range_rejected(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(
        lambda _request: _chat_response({**VALID_RESULT, "suggested_level": 9})
    )
    response = _post(monkeypatch)
    assert response.status_code == 502
    assert response.json()["code"] == "AI_OUTPUT_INVALID"
