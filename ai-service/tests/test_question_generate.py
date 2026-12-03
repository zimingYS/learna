"""`/internal/questions/generate` 的行为测试.

LLM 用 httpx.MockTransport 拦截; 只验证上下文进入提示词、严格结构校验与失败映射.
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
GENERATE = "/internal/questions/generate"
ENVELOPE_KEYS = {"code", "message", "data", "request_id", "schema_version"}

Handler = Callable[[httpx.Request], httpx.Response]

REQUEST_BODY = {
    "question_type": "single_choice",
    "count": 2,
    "difficulty": 2,
    "project_name": None,
    "content_title": "Rust 所有权",
    "topic": "所有权与借用",
    "reference_text": None,
}

VALID_RESULT = {
    "questions": [
        {
            "question_type": "single_choice",
            "stem": "Rust 中一个值最多可以有多少个所有者?",
            "answer_payload": {"option_key": "A"},
            "options": [
                {"option_key": "A", "content": "一个", "is_correct": True},
                {"option_key": "B", "content": "任意多个", "is_correct": False},
            ],
            "analysis": "所有权规则保证同一时刻只有一个所有者。",
            "difficulty": 2,
        },
        {
            "question_type": "single_choice",
            "stem": "借用检查器在什么阶段运行?",
            "answer_payload": {"option_key": "C"},
            "options": [
                {"option_key": "C", "content": "编译期", "is_correct": True},
                {"option_key": "D", "content": "运行期", "is_correct": False},
            ],
            "analysis": "借用检查发生在编译期。",
            "difficulty": 2,
        },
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
        return client.post(GENERATE, headers={HEADER: TOKEN}, json=body or REQUEST_BODY)


def test_question_generation_returns_candidates(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    _override_llm(_settings(), lambda _request: _chat_response(VALID_RESULT))

    resp = _post(monkeypatch)

    assert resp.status_code == 200
    body = resp.json()
    assert set(body) == ENVELOPE_KEYS
    data = body["data"]
    assert len(data["questions"]) == 2
    assert data["questions"][0]["question_type"] == "single_choice"
    assert data["model"] == "deepseek-chat"


def test_context_reaches_the_prompt(monkeypatch: pytest.MonkeyPatch) -> None:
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
    assert "所有权与借用" in prompt
    assert "Rust 所有权" in prompt
    assert "sk-test-secret" not in prompt


def test_mismatched_answer_is_rejected(monkeypatch: pytest.MonkeyPatch) -> None:
    invalid = {
        "questions": [
            {
                **VALID_RESULT["questions"][0],
                "answer_payload": {"option_key": "B"},
            }
        ]
    }
    _override_llm(_settings(), lambda _request: _chat_response(invalid))

    resp = _post(monkeypatch)

    body = resp.json()
    assert resp.status_code == 502
    assert body["code"] == "AI_OUTPUT_INVALID"


def test_extra_fields_are_rejected(monkeypatch: pytest.MonkeyPatch) -> None:
    invalid = {
        "questions": [{**VALID_RESULT["questions"][0], "source": "ai_generated"}]
    }
    _override_llm(_settings(), lambda _request: _chat_response(invalid))

    resp = _post(monkeypatch)

    assert resp.status_code == 502
    assert resp.json()["code"] == "AI_OUTPUT_INVALID"


def test_empty_batch_is_rejected(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(_settings(), lambda _request: _chat_response({"questions": []}))

    resp = _post(monkeypatch)

    assert resp.status_code == 502
    assert resp.json()["code"] == "AI_OUTPUT_INVALID"


def test_model_not_configured_returns_503(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(
        _settings(configured=False), lambda _request: _chat_response(VALID_RESULT)
    )

    resp = _post(monkeypatch)

    body = resp.json()
    assert resp.status_code == 503
    assert body["code"] == "AI_NOT_CONFIGURED"
