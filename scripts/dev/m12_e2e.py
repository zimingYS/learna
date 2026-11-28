"""M12 AI 分析端到端联调：真实 HTTP 打本地后端，验证真实学习数据能进 AI 链路。

用法：python scripts/dev/m12_e2e.py [base_url]

前置：后端与 ai-service 均已启动。ai-service 侧的 LLM_* 配置决定本次能走多远：
- 已配置 → 断言真实模型返回的结构化结果，五类分析全跑
- 未配置 → 断言失败信息明确可读，且核心业务端点不受影响
两种状态都算通过，脚本会打印当前档位。
"""

from __future__ import annotations

import json
import sys
import urllib.error
import urllib.request
import uuid
from datetime import datetime, timedelta, timezone

BASE = sys.argv[1] if len(sys.argv) > 1 else "http://127.0.0.1:8081/api/v1"
ANALYSIS_TIMEOUT = 120
ANALYSIS_TYPES = [
    "session_summary",
    "content_analysis",
    "problem_analysis",
    "achievement_summary",
    "next_steps",
]


def call(method: str, path: str, token: str | None = None, body: dict | None = None, timeout: int = 15):
    url = f"{BASE}{path}"
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(url, data=data, method=method)
    req.add_header("Content-Type", "application/json")
    if token:
        req.add_header("Authorization", f"Bearer {token}")

    try:
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            return resp.status, json.loads(resp.read().decode())
    except urllib.error.HTTPError as exc:
        return exc.code, json.loads(exc.read().decode())


def ok(method: str, path: str, token: str | None = None, body: dict | None = None, timeout: int = 15):
    status, payload = call(method, path, token, body, timeout)
    if status != 200:
        raise SystemExit(f"[FAIL] {method} {path} -> {status} {payload}")
    return payload["data"]


def expect(status_code: int, method: str, path: str, token: str | None = None, body: dict | None = None, timeout: int = 15):
    status, payload = call(method, path, token, body, timeout)
    if status != status_code:
        raise SystemExit(f"[FAIL] 期望 {status_code} 实得 {status}：{method} {path} {payload}")
    return payload


def iso(delta_minutes: int) -> str:
    moment = datetime.now(timezone.utc) + timedelta(minutes=delta_minutes)
    return moment.isoformat().replace("+00:00", "Z")


def main() -> None:
    suffix = uuid.uuid4().hex[:8]
    auth = ok(
        "POST",
        "/auth/register",
        body={
            "email": f"m12-e2e-{suffix}@example.com",
            "password": "P@ssw0rd123",
            "display_name": "AI 联调用户",
        },
    )
    token = auth["token"]
    print(f"✓ 注册用户 {auth['user']['email']}")

    status_data = ok("GET", "/ai/status", token)
    available = bool(status_data["available"])
    print(
        f"✓ AI 状态：available={available} model={status_data['model']} "
        f"reason={status_data['reason']}"
    )

    # 空数据必须被拦在模型调用之前
    empty = expect(422, "POST", "/ai/analysis", token, {"analysis_type": "session_summary"})
    assert "没有可分析的数据" in empty["message"], empty
    print("✓ 空数据：422 且不发模型请求")

    project = ok("POST", "/projects", token, {"name": "考研数学"})
    ok(
        "POST",
        "/learning-contents",
        token,
        {"content_type": "knowledge_point", "title": "数列的极限"},
    )
    ok(
        "POST",
        "/learning-contents",
        token,
        {"content_type": "skill_point", "title": "极限计算技巧"},
    )
    session = ok(
        "POST",
        "/learning-sessions",
        token,
        {
            "title": "极限计算专题",
            "activity_type": "practice",
            "primary_project_id": project["id"],
            "started_at": iso(-120),
            "ended_at": iso(-40),
            "summary": "练习数列极限与等价无穷小替换",
            "what_done": "做了 20 道计算题，其中 17 题独立完成",
            "problems": "含根号的等价无穷小替换仍在犹豫，第 3 题卡了 15 分钟",
            "next_steps": "下次先复习替换公式再做题",
        },
    )
    ok(
        "POST",
        "/evidence",
        token,
        {
            "evidence_type": "note",
            "title": "错题摘录",
            "description": "3 题计算错误，问题集中在等价无穷小替换的适用条件",
        },
    )
    print(f"✓ 真实数据已就绪：项目 / 2 个内容 / 活动 {session['duration_minutes']} 分钟 / 1 条证据")

    if available:
        for analysis_type in ANALYSIS_TYPES:
            payload = ok(
                "POST",
                "/ai/analysis",
                token,
                {"analysis_type": analysis_type, "period_days": 30},
                timeout=ANALYSIS_TIMEOUT,
            )
            assert payload["analysis_type"] == analysis_type, payload
            assert payload["headline"].strip(), payload
            assert payload["model"], payload
            context = payload["context"]
            assert context["session_count"] == 1, context
            assert context["content_count"] == 2, context
            assert context["evidence_count"] == 1, context
            assert context["total_minutes"] > 0, context
            print(
                f"  ✓ {analysis_type}: {payload['headline']} "
                f"(观察 {len(payload['findings'])} / 问题 {len(payload['problems'])} / "
                f"建议 {len(payload['suggestions'])})"
            )

            # 结论不得改数据：分析后活动条数与时长不变
            listed = ok("GET", "/learning-sessions?page=1&page_size=10", token)
            assert listed["total"] == 1, listed
        print("✓ 五类分析全部返回结构化结果，且未改动任何业务数据")
    else:
        failed = expect(
            502,
            "POST",
            "/ai/analysis",
            token,
            {"analysis_type": "session_summary"},
            timeout=ANALYSIS_TIMEOUT,
        )
        message = failed["message"]
        assert "未配置" in message or "AI_NOT_CONFIGURED" in message, failed
        print("✓ 模型未配置：分析返回 502 且文案明确指向缺少 LLM_* 配置")
        print("  （在 .env 填入 LLM_BASE_URL / LLM_MODEL / LLM_API_KEY 后重跑可验证真实模型输出）")

    # PRD §14.3：AI 不可用时核心功能照常
    listed = ok("GET", "/learning-sessions?page=1&page_size=10", token)
    assert listed["total"] == 1, listed
    ok("GET", "/projects", token)
    ok("GET", "/learning-contents?page=1&page_size=10", token)
    print("✓ 降级：AI 链路异常时学习活动/项目/内容端点均正常")

    # 归属隔离
    other = ok(
        "POST",
        "/auth/register",
        body={
            "email": f"m12-other-{suffix}@example.com",
            "password": "P@ssw0rd123",
            "display_name": "他人",
        },
    )
    other_token = other["token"]
    expect(404, "POST", "/ai/analysis", other_token, {
        "analysis_type": "session_summary",
        "project_id": project["id"],
    })
    empty_other = expect(422, "POST", "/ai/analysis", other_token, {"analysis_type": "session_summary"})
    assert "没有可分析的数据" in empty_other["message"], empty_other
    print("✓ 归属隔离：他人项目 404；他人自己无数据时只见自己的空集")

    print("\n全部通过")


if __name__ == "__main__":
    main()
