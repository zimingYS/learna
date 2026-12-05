"""`/internal/tasks/breakdown` 的行为测试。

LLM 用 httpx.MockTransport 拦截;验证目标上下文进入提示词、严格结构校验与失败映射。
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
ENDPOINT = "/internal/tasks/breakdown"
ENVELOPE_KEYS = {"code", "message", "data", "request_id", "schema_version"}

Handler = Callable[[httpx.Request], httpx.Response]

PROJECT_CONTEXT = {
    "name": "28考研",
    "description": "考研备考",
    "project_type": "study",
    "status": "active",
    "deadline_type": "soft",
    "goals": [{"title": "高等数学", "goal_type": "performance", "status": "active"}],
}

REQUEST_BODY = {
    "project_name": "28考研",
    "goal_title": "高等数学基础知识体系",
    "goal_description": "系统掌握高等数学基础",
    "completion_criteria": ["完成知识学习", "完成练习"],
    "existing_task_titles": ["复习函数"],
    "project_context": PROJECT_CONTEXT,
}

VALID_RESULT = {
    "tasks": [
        {
            "title": "学习极限定义",
            "description": "理解极限定义并完成基础例题",
            "estimated_minutes": 60,
            "priority": 3,
            "rationale": "为导数学习建立基础",
        }
    ]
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
        llm_api_key="sk-test-secret",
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
            "usage": {"prompt_tokens": 120, "completion_tokens": 80},
        },
    )


def _post(monkeypatch: pytest.MonkeyPatch, body: dict | None = None) -> httpx.Response:
    monkeypatch.setenv("AI_SERVICE_TOKEN", TOKEN)
    get_settings.cache_clear()
    with TestClient(app) as client:
        return client.post(ENDPOINT, headers={HEADER: TOKEN}, json=body or REQUEST_BODY)


def test_breakdown_tasks_returns_tasks(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(_settings(), lambda _request: _chat_response(VALID_RESULT))

    response = _post(monkeypatch)

    assert response.status_code == 200
    body = response.json()
    assert set(body) == ENVELOPE_KEYS
    assert len(body["data"]["tasks"]) == 1
    assert body["data"]["tasks"][0]["title"] == "学习极限定义"
    assert body["data"]["model"] == "deepseek-chat"


def test_goal_context_reaches_prompt(monkeypatch: pytest.MonkeyPatch) -> None:
    captured: dict[str, object] = {}

    def handler(request: httpx.Request) -> httpx.Response:
        captured["payload"] = json.loads(request.content)
        return _chat_response(VALID_RESULT)

    _override_llm(_settings(), handler)
    _post(monkeypatch)

    payload = captured["payload"]
    assert isinstance(payload, dict)
    _system, user_message = payload["messages"]
    prompt = user_message["content"]
    for expected in ["高等数学基础知识体系", "完成知识学习", "复习函数"]:
        assert expected in prompt
    assert "sk-test-secret" not in prompt


def test_empty_tasks_rejected(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(_settings(), lambda _request: _chat_response({"tasks": []}))

    response = _post(monkeypatch)

    assert response.status_code == 502
    assert response.json()["code"] == "AI_OUTPUT_INVALID"
