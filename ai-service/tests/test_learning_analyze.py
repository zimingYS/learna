"""`/internal/learning/analyze` 与 `/internal/status` 的行为测试。

LLM 用 httpx.MockTransport 拦截: 不测真实模型(M12 §9 明确), 只验
「提示词是否带上了数据」「结构不合法是否被拒」「各类失败如何映射」。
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
ANALYZE = "/internal/learning/analyze"
STATUS = "/internal/status"
ENVELOPE_KEYS = {"code", "message", "data", "request_id", "schema_version"}

Handler = Callable[[httpx.Request], httpx.Response]

VALID_RESULT = {
    "headline": "数学推进稳定, 408 已停滞一周",
    "findings": [
        {
            "title": "数学极限练习",
            "detail": "11-24 完成 45 分钟极限计算练习, 记录 20 题",
            "evidence": ["11-24 数学 45 分钟: 极限计算"],
        }
    ],
    "problems": [
        {
            "title": "408 连续一周无活动",
            "detail": "区间内无任何 408 学习活动, 任务仍为 pending",
            "severity": "high",
            "evidence": ["tasks: 第二章练习 pending"],
        }
    ],
    "suggestions": [
        {
            "action": "明天用 45 分钟完成 408 第二章线性表练习",
            "rationale": "该章已停滞一周, 继续延后会挤压后续内容",
            "priority": "high",
            "related": "408",
        }
    ],
    "data_note": None,
}

REQUEST_BODY = {
    "analysis_type": "session_summary",
    "period_days": 30,
    "focus": None,
    "context": {
        "period_days": 30,
        "total_minutes": 45,
        "session_count": 1,
        "sessions": [
            {
                "title": "极限练习",
                "activity_type": "practice",
                "started_at": "2026-11-24T09:00:00Z",
                "duration_minutes": 45,
                "project_name": "考研数学",
                "summary": "完成极限计算专题",
                "what_done": "做了 20 题",
                "problems": None,
                "next_steps": None,
            }
        ],
        "contents": [
            {
                "title": "数列的极限",
                "content_type": "knowledge",
                "status": "learning",
                "project_name": "考研数学",
            }
        ],
        "evidence": [
            {
                "evidence_type": "note",
                "title": "错题摘录",
                "description": "3 题计算错误",
            }
        ],
        "tasks": [
            {"title": "第二章线性表练习", "status": "pending", "project_name": "408"}
        ],
    },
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
        return client.post(ANALYZE, headers={HEADER: TOKEN}, json=body or REQUEST_BODY)


def test_analysis_returns_structured_result(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(_settings(), lambda _request: _chat_response(VALID_RESULT))

    resp = _post(monkeypatch)

    assert resp.status_code == 200
    body = resp.json()
    assert set(body) == ENVELOPE_KEYS
    assert body["code"] == "200"
    data = body["data"]
    assert data["analysis_type"] == "session_summary"
    assert data["headline"] == VALID_RESULT["headline"]
    assert data["problems"][0]["severity"] == "high"
    assert data["model"] == "deepseek-chat"
    assert data["prompt_tokens"] == 120
    assert data["completion_tokens"] == 80


def test_real_data_reaches_the_prompt(monkeypatch: pytest.MonkeyPatch) -> None:
    captured: dict[str, object] = {}

    def handler(request: httpx.Request) -> httpx.Response:
        captured["payload"] = json.loads(request.content)
        captured["auth"] = request.headers.get("authorization")
        return _chat_response(VALID_RESULT)

    _override_llm(_settings(), handler)

    _post(monkeypatch)

    payload = captured["payload"]
    assert isinstance(payload, dict)
    system_message, user_message = payload["messages"]  # type: ignore[misc]
    assert system_message["role"] == "system"
    assert user_message["role"] == "user"
    prompt = user_message["content"]
    # Rust 送来的真实业务字段必须原样进入提示词
    assert "极限练习" in prompt
    assert "数列的极限" in prompt
    assert "第二章线性表练习" in prompt
    assert "考研数学" in prompt
    # 密钥只出现在 Authorization, 不进提示词
    assert captured["auth"] == "Bearer sk-test-secret"
    assert "sk-test-secret" not in prompt
    assert payload["response_format"] == {"type": "json_object"}


PROJECT_CONTEXT = {
    "name": "考研数学",
    "description": "基础阶段",
    "project_type": "study",
    "status": "active",
    "deadline_type": "soft",
    "deadline_at": "2027-06-01T00:00:00Z",
    "goals": [
        {
            "title": "完成高数强化",
            "description": "覆盖全部考点",
            "goal_type": "outcome",
            "status": "active",
            "target_at": None,
        }
    ],
    "roadmap": {
        "version": 2,
        "status": "active",
        "source": "user",
        "change_summary": "先基础后强化",
    },
    "stages": [
        {
            "name": "基础阶段",
            "description": "教材与例题",
            "sequence_no": 1,
            "status": "completed",
        }
    ],
    "mastery": [
        {
            "content_title": "数列的极限",
            "current_status": "learning",
            "target_mastery_level": 4,
            "recognized_level": 3,
            "self_level": 3,
            "system_level": None,
            "assessed_at": "2026-11-25T09:00:00Z",
            "assessment_method": "self_report",
        }
    ],
    "reviews": [
        {
            "content_title": "数列的极限",
            "review_type": "spaced_repetition",
            "status": "active",
            "next_review_at": "2026-12-05T09:00:00Z",
            "interval_seconds": 86400,
            "repetition_count": 2,
        }
    ],
    "artifacts": [
        {"title": "高数错题集", "artifact_type": "writing", "description": "整理 40 题"}
    ],
}


def test_project_context_reaches_the_prompt(monkeypatch: pytest.MonkeyPatch) -> None:
    captured: dict[str, object] = {}

    def handler(request: httpx.Request) -> httpx.Response:
        captured["payload"] = json.loads(request.content)
        return _chat_response(VALID_RESULT)

    _override_llm(_settings(), handler)

    body = {
        **REQUEST_BODY,
        "context": {**REQUEST_BODY["context"], "project": PROJECT_CONTEXT},
    }
    _post(monkeypatch, body)

    payload = captured["payload"]
    assert isinstance(payload, dict)
    _system, user_message = payload["messages"]  # type: ignore[misc]
    prompt = user_message["content"]
    for expected in ["完成高数强化", "先基础后强化", "基础阶段", "高数错题集"]:
        assert expected in prompt


def test_project_context_extra_field_is_rejected(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    broken_project = {**PROJECT_CONTEXT, "owner_id": "leak"}
    body = {
        **REQUEST_BODY,
        "context": {**REQUEST_BODY["context"], "project": broken_project},
    }

    resp = _post(monkeypatch, body)

    assert resp.status_code == 422


def test_model_not_configured_returns_503(monkeypatch: pytest.MonkeyPatch) -> None:
    _override_llm(
        _settings(configured=False), lambda _request: _chat_response(VALID_RESULT)
    )

    resp = _post(monkeypatch)

    body = resp.json()
    assert resp.status_code == 503
    assert body["code"] == "AI_NOT_CONFIGURED"
    # PRD §14.3: 必须明说「未配置」, 不得伪装成通用错误
    assert "LLM_BASE_URL" in body["message"]
    assert body["data"] is None


def test_timeout_maps_to_504(monkeypatch: pytest.MonkeyPatch) -> None:
    def handler(request: httpx.Request) -> httpx.Response:
        raise httpx.TimeoutException("read timeout", request=request)

    _override_llm(_settings(), handler)

    resp = _post(monkeypatch)

    body = resp.json()
    assert resp.status_code == 504
    assert body["code"] == "AI_UPSTREAM_TIMEOUT"


def test_unreachable_maps_to_502(monkeypatch: pytest.MonkeyPatch) -> None:
    def handler(request: httpx.Request) -> httpx.Response:
        raise httpx.ConnectError("connection refused", request=request)

    _override_llm(_settings(), handler)

    resp = _post(monkeypatch)

    body = resp.json()
    assert resp.status_code == 502
    assert body["code"] == "AI_UPSTREAM_ERROR"
    assert "不可达" in body["message"]


def test_provider_401_hides_raw_body(monkeypatch: pytest.MonkeyPatch) -> None:
    def handler(_request: httpx.Request) -> httpx.Response:
        return httpx.Response(401, text='{"error":"invalid api key sk-leaked"}')

    _override_llm(_settings(), handler)

    resp = _post(monkeypatch)

    body = resp.json()
    assert resp.status_code == 502
    assert body["code"] == "AI_UPSTREAM_ERROR"
    assert "401" in body["message"]
    assert "密钥无效" in body["message"]
    # provider 原始响应体只进日志, 不得回给调用方(可能回显密钥片段)
    assert "sk-leaked" not in json.dumps(body, ensure_ascii=False)


def test_non_json_content_maps_to_output_invalid(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    def handler(_request: httpx.Request) -> httpx.Response:
        return httpx.Response(
            200,
            json={"choices": [{"message": {"content": "抱歉, 我无法分析这些数据"}}]},
        )

    _override_llm(_settings(), handler)

    resp = _post(monkeypatch)

    body = resp.json()
    assert resp.status_code == 502
    assert body["code"] == "AI_OUTPUT_INVALID"


def test_extra_field_rejected_by_strict_schema(monkeypatch: pytest.MonkeyPatch) -> None:
    # M12 §10 的硬约束: 严格模式, 多一个字段就拒绝, 否则语义会静默漂移
    broken = {**VALID_RESULT, "confidence": 0.9}

    _override_llm(_settings(), lambda _request: _chat_response(broken))

    resp = _post(monkeypatch)

    body = resp.json()
    assert resp.status_code == 502
    assert body["code"] == "AI_OUTPUT_INVALID"


def test_missing_required_field_rejected(monkeypatch: pytest.MonkeyPatch) -> None:
    broken = {"findings": [], "problems": [], "suggestions": []}

    _override_llm(_settings(), lambda _request: _chat_response(broken))

    resp = _post(monkeypatch)

    body = resp.json()
    assert resp.status_code == 502
    assert body["code"] == "AI_OUTPUT_INVALID"
    assert "headline" in body["message"]


def test_illegal_severity_rejected(monkeypatch: pytest.MonkeyPatch) -> None:
    broken = {
        **VALID_RESULT,
        "problems": [
            {"title": "x", "detail": "y", "severity": "critical", "evidence": []}
        ],
    }

    _override_llm(_settings(), lambda _request: _chat_response(broken))

    resp = _post(monkeypatch)

    assert resp.json()["code"] == "AI_OUTPUT_INVALID"


def test_oversized_lists_are_capped_not_rejected(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    many = {
        "headline": "标题",
        "findings": [
            {
                "title": f"发现{i}",
                "detail": "细节",
                "evidence": ["e1", "e2", "e3", "e4", "e5", "e6"],
            }
            for i in range(12)
        ],
        "problems": [],
        "suggestions": [],
        "data_note": "样本偏少",
    }

    _override_llm(_settings(), lambda _request: _chat_response(many))

    resp = _post(monkeypatch)

    assert resp.status_code == 200
    data = resp.json()["data"]
    assert len(data["findings"]) == 8
    assert len(data["findings"][0]["evidence"]) == 5


def test_unknown_analysis_type_rejected(monkeypatch: pytest.MonkeyPatch) -> None:
    body = {**REQUEST_BODY, "analysis_type": "write_my_thesis"}

    resp = _post(monkeypatch, body)

    assert resp.status_code == 422


def test_missing_token_still_guarded(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("AI_SERVICE_TOKEN", TOKEN)
    get_settings.cache_clear()
    _override_llm(_settings(), lambda _request: _chat_response(VALID_RESULT))

    with TestClient(app) as client:
        resp = client.post(ANALYZE, json=REQUEST_BODY)

    assert resp.status_code == 401


def test_status_reports_model_without_leaking_key(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setenv("AI_SERVICE_TOKEN", TOKEN)
    get_settings.cache_clear()
    app.dependency_overrides[get_settings] = lambda: _settings()

    with TestClient(app) as client:
        resp = client.get(STATUS, headers={HEADER: TOKEN})

    body = resp.json()
    assert resp.status_code == 200
    assert body["data"]["llm_configured"] is True
    assert body["data"]["model"] == "deepseek-chat"
    # 连掩码都不回: Rust 与浏览器都不需要
    dumped = json.dumps(body, ensure_ascii=False)
    assert "sk-test-secret" not in dumped
    assert "llm.example" not in dumped
    assert set(body["data"]) == {"llm_configured", "model"}


def test_status_reports_unconfigured(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("AI_SERVICE_TOKEN", TOKEN)
    get_settings.cache_clear()
    app.dependency_overrides[get_settings] = lambda: _settings(configured=False)

    with TestClient(app) as client:
        resp = client.get(STATUS, headers={HEADER: TOKEN})

    body = resp.json()
    assert body["data"]["llm_configured"] is False
    assert body["data"]["model"] is None
