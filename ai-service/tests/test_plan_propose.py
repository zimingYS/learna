"""`/internal/plans/propose-adjustment` 的行为测试.

LLM 用 httpx.MockTransport 拦截; 只验证数据进入提示词、结构校验、
两类提案的字段与失败映射, 不连真实模型.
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
PROPOSE = "/internal/plans/propose-adjustment"
ENVELOPE_KEYS = {"code", "message", "data", "request_id", "schema_version"}

ACTIVITY_ID = "11111111-1111-4111-8111-111111111111"
PROJECT_ID = "22222222-2222-4222-8222-222222222222"
TASK_ID = "33333333-3333-4333-8333-333333333333"

Handler = Callable[[httpx.Request], httpx.Response]

REQUEST_BODY = {
    "period_days": 7,
    "project_id": None,
    "context": {
        "period_days": 7,
        "project_id": None,
        "planned_activities": [
            {
                "id": ACTIVITY_ID,
                "scheduled_date": "2026-12-01",
                "starts_at": None,
                "ends_at": None,
                "planned_minutes": 60,
                "activity_type": "task",
                "title": "408 第二章练习",
                "status": "scheduled",
            }
        ],
        "tasks": [
            {
                "id": TASK_ID,
                "project_id": PROJECT_ID,
                "project_name": "408",
                "stage_id": None,
                "title": "第二章线性表练习",
                "status": "todo",
                "priority": 3,
                "estimated_minutes": 90,
            }
        ],
        "recent_sessions": [
            {
                "title": "极限练习",
                "activity_type": "practice",
                "started_at": "2026-11-24T09:00:00Z",
                "duration_minutes": 45,
                "project_name": "考研数学",
                "problems": None,
            }
        ],
    },
}

VALID_RESULT = {
    "proposals": [
        {
            "proposal_type": "schedule_change",
            "target_type": "scheduled_activity",
            "target_id": ACTIVITY_ID,
            "reason": "12-01 的计划与近期数学练习冲突, 建议顺延一天",
            "payload": {
                "action": "reschedule",
                "scheduled_activity_id": ACTIVITY_ID,
                "scheduled_date": "2026-12-02",
                "starts_at": None,
                "ends_at": None,
                "planned_minutes": 60,
            },
        },
        {
            "proposal_type": "roadmap_change",
            "target_type": "learning_task",
            "target_id": None,
            "reason": "408 第二章停滞一周, 拆成可执行的小任务",
            "payload": {
                "action": "create_task",
                "project_id": PROJECT_ID,
                "title": "完成第二章线性表练习",
                "description": None,
                "stage_id": None,
                "priority": 3,
                "estimated_minutes": 90,
            },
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
        return client.post(PROPOSE, headers={HEADER: TOKEN}, json=body or REQUEST_BODY)


def test_proposal_endpoint_returns_two_types(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(_settings(), lambda _request: _chat_response(VALID_RESULT))

    resp = _post(monkeypatch)

    assert resp.status_code == 200
    body = resp.json()
    assert set(body) == ENVELOPE_KEYS
    data = body["data"]
    assert len(data["proposals"]) == 2
    assert data["proposals"][0]["proposal_type"] == "schedule_change"
    assert data["proposals"][1]["proposal_type"] == "roadmap_change"
    assert data["proposals"][1]["target_id"] is None
    assert data["model"] == "deepseek-chat"


def test_real_planning_data_reaches_the_prompt(monkeypatch: pytest.MonkeyPatch) -> None:
    captured: dict[str, object] = {}

    def handler(request: httpx.Request) -> httpx.Response:
        captured["payload"] = json.loads(request.content)
        captured["auth"] = request.headers.get("authorization")
        return _chat_response(VALID_RESULT)

    _override_llm(_settings(), handler)

    _post(monkeypatch)

    payload = captured["payload"]
    assert isinstance(payload, dict)
    _system, user_message = payload["messages"]  # type: ignore[misc]
    prompt = user_message["content"]
    assert "408 第二章练习" in prompt
    assert "第二章线性表练习" in prompt
    assert "极限练习" in prompt
    assert captured["auth"] == "Bearer sk-test-secret"
    assert "sk-test-secret" not in prompt
    assert payload["response_format"] == {"type": "json_object"}


def test_extra_payload_field_is_rejected(monkeypatch: pytest.MonkeyPatch) -> None:
    invalid = {
        "proposals": [
            {
                **VALID_RESULT["proposals"][0],
                "payload": {
                    **VALID_RESULT["proposals"][0]["payload"],
                    "importance_level": 5,
                },
            }
        ]
    }
    _override_llm(_settings(), lambda _request: _chat_response(invalid))

    resp = _post(monkeypatch)

    body = resp.json()
    assert resp.status_code == 502
    assert body["code"] == "AI_OUTPUT_INVALID"


def test_empty_proposals_are_allowed(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(_settings(), lambda _request: _chat_response({"proposals": []}))

    resp = _post(monkeypatch)

    assert resp.status_code == 200
    assert resp.json()["data"]["proposals"] == []


def test_model_not_configured_returns_503(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(
        _settings(configured=False), lambda _request: _chat_response(VALID_RESULT)
    )

    resp = _post(monkeypatch)

    body = resp.json()
    assert resp.status_code == 503
    assert body["code"] == "AI_NOT_CONFIGURED"
