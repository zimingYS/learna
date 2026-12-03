"""`/internal/roadmaps/generate` 的行为测试.

LLM 用 httpx.MockTransport 拦截; 验证项目上下文进入提示词、严格结构校验
与失败映射, 不测真实模型.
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
GENERATE = "/internal/roadmaps/generate"
ENVELOPE_KEYS = {"code", "message", "data", "request_id", "schema_version"}

Handler = Callable[[httpx.Request], httpx.Response]

PROJECT_CONTEXT = {
    "name": "Rust 学习",
    "description": "异步编程方向",
    "project_type": "skill_development",
    "status": "active",
    "deadline_type": "soft",
    "goals": [
        {
            "title": "掌握 tokio",
            "goal_type": "outcome",
            "status": "active",
        }
    ],
    "stages": [
        {
            "name": "基础语法",
            "description": "变量与所有权",
            "sequence_no": 1,
            "status": "completed",
        }
    ],
    "artifacts": [
        {
            "title": "命令行工具",
            "artifact_type": "code_project",
            "description": "已完成",
        }
    ],
}

REQUEST_BODY = {
    "project_name": "Rust 学习",
    "goal_description": "三个月掌握 Rust 异步编程",
    "existing_stage_count": 1,
    "project_context": PROJECT_CONTEXT,
}

VALID_RESULT = {
    "summary": "先补基础, 再进入异步编程",
    "stages": [
        {"name": "异步基础", "description": "Future 与 executor"},
        {"name": "并发实践", "description": "tokio 任务与通道"},
    ],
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
        return client.post(GENERATE, headers={HEADER: TOKEN}, json=body or REQUEST_BODY)


def test_roadmap_generation_returns_stages(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    _override_llm(_settings(), lambda _request: _chat_response(VALID_RESULT))

    resp = _post(monkeypatch)

    assert resp.status_code == 200
    body = resp.json()
    assert set(body) == ENVELOPE_KEYS
    data = body["data"]
    assert len(data["stages"]) == 2
    assert data["stages"][0]["name"] == "异步基础"
    assert data["model"] == "deepseek-chat"


def test_project_context_reaches_the_prompt(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    captured: dict[str, object] = {}

    def handler(request: httpx.Request) -> httpx.Response:
        captured["payload"] = json.loads(request.content)
        return _chat_response(VALID_RESULT)

    _override_llm(_settings(), handler)

    _post(monkeypatch)

    payload = captured["payload"]
    assert isinstance(payload, dict)
    _system, user_message = payload["messages"]  # type: ignore[misc]
    prompt = user_message["content"]
    for expected in ["掌握 tokio", "基础语法", "命令行工具"]:
        assert expected in prompt
    assert "sk-test-secret" not in prompt


def test_project_context_extra_field_is_rejected(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    broken = {**PROJECT_CONTEXT, "owner_id": "leak"}
    body = {**REQUEST_BODY, "project_context": broken}

    resp = _post(monkeypatch, body)

    assert resp.status_code == 422


def test_empty_stages_is_rejected(monkeypatch: pytest.MonkeyPatch) -> None:
    broken = {"summary": "空草案", "stages": []}
    _override_llm(_settings(), lambda _request: _chat_response(broken))

    resp = _post(monkeypatch)

    body = resp.json()
    assert resp.status_code == 502
    assert body["code"] == "AI_OUTPUT_INVALID"
