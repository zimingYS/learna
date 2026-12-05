"""`/internal/milestones/suggest` 行为测试。"""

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
ENDPOINT = "/internal/milestones/suggest"
Handler = Callable[[httpx.Request], httpx.Response]

REQUEST_BODY = {
    "project_name": "28考研",
    "stage_name": "基础学习",
    "stage_description": "建立基础知识体系",
    "goal_title": "高等数学基础知识体系",
    "existing_milestone_titles": ["已有里程碑"],
    "project_context": {
        "name": "28考研",
        "description": "考研备考",
        "project_type": "study",
        "status": "active",
        "deadline_type": "soft",
    },
}
VALID_RESULT = {
    "milestones": [
        {
            "title": "完成函数与极限基础学习",
            "description": "完成知识学习并通过章节练习",
            "rationale": "为导数学习建立基础",
        }
    ]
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
            "usage": {"prompt_tokens": 70, "completion_tokens": 30},
        },
    )


def _post(monkeypatch: pytest.MonkeyPatch) -> httpx.Response:
    monkeypatch.setenv("AI_SERVICE_TOKEN", TOKEN)
    get_settings.cache_clear()
    with TestClient(app) as client:
        return client.post(ENDPOINT, headers={HEADER: TOKEN}, json=REQUEST_BODY)


def test_milestones_returned(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(lambda _request: _chat_response(VALID_RESULT))
    response = _post(monkeypatch)
    assert response.status_code == 200
    assert response.json()["data"]["milestones"][0]["title"] == "完成函数与极限基础学习"


def test_context_reaches_prompt(monkeypatch: pytest.MonkeyPatch) -> None:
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
    assert "基础学习" in prompt
    assert "已有里程碑" in prompt
    assert "sk-test-secret" not in prompt


def test_empty_milestones_rejected(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(lambda _request: _chat_response({"milestones": []}))
    response = _post(monkeypatch)
    assert response.status_code == 502
    assert response.json()["code"] == "AI_OUTPUT_INVALID"
