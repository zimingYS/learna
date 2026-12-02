#!/usr/bin/env python3
"""UX-02：仅通过本地 Backend 公开 API 创建虚构、可重置的演示数据。"""

from __future__ import annotations

import json
import os
import sys
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime, timedelta, timezone
from typing import Any

EMAIL = "ux-demo@example.com"
DEFAULT_PASSWORD = "LearnaUxDemo2026!"
DEFAULT_BASE = "http://127.0.0.1:8081/api/v1"
CN_TZ = timezone(timedelta(hours=8), "Asia/Shanghai")

PROJECT_SPECS = [
    {
        "key": "theory",
        "name": "UX Demo｜考研理论（数学二）",
        "project_type": "study",
        "importance_level": 5,
        "description": "虚构考研场景：以讲义、练习和错题复习推进数学二。",
        "goal": "数学二形成稳定的基础解题能力",
        "child_goal": "完成极限与线性代数第一轮复习",
        "roadmap": "基础学习 → 专题强化",
        "stages": ["基础理论与例题", "专题练习与错题复盘"],
        "tasks": [
            ("theory_done", "完成极限定义与性质讲义", "completed", 0, 5, 60),
            ("theory_progress", "整理极限错题并完成自评", "in_progress", 0, 4, 45),
            ("theory_todo", "复习矩阵的秩并完成 12 题", "todo", 1, 4, 45),
            ("theory_unscheduled", "制作本周公式主动回忆卡", "todo", 1, 2, 30),
        ],
    },
    {
        "key": "rust",
        "name": "UX Demo｜Rust 全栈实践",
        "project_type": "skill_development",
        "importance_level": 4,
        "description": "虚构实践场景：实现 Rust/Axum + PostgreSQL 学习记录服务。",
        "goal": "交付可运行的学习记录后端",
        "child_goal": "完成项目、任务与事务测试闭环",
        "roadmap": "领域基础 → API 与数据库集成",
        "stages": ["Rust 与 Web 基础", "数据库与集成验证"],
        "tasks": [
            ("rust_done", "实现健康检查与统一响应", "completed", 0, 4, 90),
            ("rust_progress", "完成项目与任务 API", "in_progress", 0, 5, 50),
            ("rust_todo", "编写 PostgreSQL 事务集成测试", "todo", 1, 4, 60),
            ("rust_unscheduled", "整理个人部署检查清单", "todo", 1, 2, 30),
        ],
    },
    {
        "key": "mixed",
        "name": "UX Demo｜混合型学习科学笔记站",
        "project_type": "deliverable",
        "importance_level": 3,
        "description": "虚构混合场景：把学习科学理论转化为可交互笔记站。",
        "goal": "发布一个带复习反馈的学习笔记原型",
        "child_goal": "验证主动回忆理论并产出页面设计",
        "roadmap": "理论实验 → 数据建模与界面交付",
        "stages": ["理论验证与实验记录", "原型实现与复盘"],
        "tasks": [
            ("mixed_done", "完成主动回忆实验记录", "completed", 0, 3, 40),
            ("mixed_progress", "设计学习记录数据结构", "in_progress", 0, 4, 35),
            ("mixed_todo", "实现复习反馈表单", "todo", 1, 4, 45),
            ("mixed_unscheduled", "写一篇虚构实验复盘", "todo", 1, 2, 30),
        ],
    },
]
PROJECT_NAMES = {spec["name"] for spec in PROJECT_SPECS}
CONTENT_SPECS = [
    ("shared", "主动回忆与间隔重复", "knowledge_point"),
    ("math", "高等数学：极限与连续", "knowledge_point"),
    ("linear", "线性代数：矩阵的秩", "knowledge_point"),
    ("ownership", "Rust 所有权与借用", "knowledge_point"),
    ("axum", "Axum 请求处理与状态共享", "skill_point"),
    ("sqlx", "SQLx 事务与 PostgreSQL 查询", "skill_point"),
    ("behavior", "学习行为数据建模", "skill_point"),
]
CONTENT_LINKS = [
    ("theory", "shared", 3, 5, "learning"),
    ("theory", "math", 3, 4, "learning"),
    ("theory", "linear", 3, 3, "not_started"),
    ("rust", "ownership", 3, 5, "learning"),
    ("rust", "axum", 3, 4, "learning"),
    ("rust", "sqlx", 2, 3, "not_started"),
    ("mixed", "shared", 2, 4, "learning"),
    ("mixed", "behavior", None, 3, "not_started"),
]
TASK_CONTENT_LINKS = [
    ("theory", "theory_done", "math", "required"),
    ("theory", "theory_progress", "shared", "practice"),
    ("theory", "theory_todo", "linear", "required"),
    ("rust", "rust_done", "ownership", "required"),
    ("rust", "rust_progress", "axum", "required"),
    ("rust", "rust_todo", "sqlx", "practice"),
    ("mixed", "mixed_done", "shared", "practice"),
    ("mixed", "mixed_progress", "behavior", "required"),
]
SESSION_SPECS = [
    ("theory_base", "theory", "极限基础讲义精读", 30, 60, "theory_done", "math", "theory", None),
    ("theory_review", "theory", "主动回忆与错题归因", 80, 45, "theory_progress", "shared", "review", "mixed"),
    ("rust_base", "rust", "所有权练习与健康检查实现", 55, 90, "rust_done", "ownership", "practice", None),
    ("rust_api", "rust", "Axum 项目与任务接口联调", 7, 50, "rust_progress", "axum", "practice", None),
    ("mixed_theory", "mixed", "主动回忆小实验", 100, 40, "mixed_done", "shared", "mixed", None),
    ("mixed_model", "mixed", "学习行为数据模型草案", 3, 35, "mixed_progress", "behavior", "practice", None),
]


class SeedFailure(RuntimeError):
    pass


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args: Any, **kwargs: Any) -> None:
        return None


class LocalApi:
    def __init__(self, base: str) -> None:
        parsed = urllib.parse.urlsplit(base)
        if parsed.scheme not in {"http", "https"} or parsed.hostname not in {"localhost", "127.0.0.1"}:
            raise SeedFailure("LEARNA_API_BASE 只允许 http(s)://localhost 或 127.0.0.1")
        if parsed.username or parsed.password or parsed.query or parsed.fragment:
            raise SeedFailure("LEARNA_API_BASE 不得包含凭据、query 或 fragment")
        _ = parsed.port
        self.base = base.rstrip("/")
        self.opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect())

    def call(
        self, step: str, method: str, path: str, *, token: str | None = None, body: dict | None = None
    ) -> tuple[int, dict[str, Any]]:
        url = f"{self.base}{path}"
        data = json.dumps(body, ensure_ascii=False).encode() if body is not None else None
        request = urllib.request.Request(url, data=data, method=method)
        request.add_header("Content-Type", "application/json")
        if token:
            request.add_header("Authorization", f"Bearer {token}")
        try:
            with self.opener.open(request, timeout=15) as response:
                status, raw = response.status, response.read().decode()
        except urllib.error.HTTPError as exc:
            status, raw = exc.code, exc.read().decode(errors="replace")
        except (urllib.error.URLError, TimeoutError, OSError) as exc:
            raise SeedFailure(f"{step}失败：无法连接本地 Backend（{url}）：{exc.reason if isinstance(exc, urllib.error.URLError) else exc}") from exc
        try:
            payload = json.loads(raw) if raw else {}
        except json.JSONDecodeError as exc:
            raise SeedFailure(f"{step}失败：{method} {path} 返回非 JSON（HTTP {status}）") from exc
        if not isinstance(payload, dict):
            raise SeedFailure(f"{step}失败：{method} {path} 响应不是对象")
        return status, payload

    def data(
        self, step: str, method: str, path: str, *, token: str | None = None,
        body: dict | None = None, allow_null: bool = False,
    ) -> Any:
        status, payload = self.call(step, method, path, token=token, body=body)
        if status != 200 or payload.get("code") != "200" or ("data" not in payload):
            detail = json.dumps(payload, ensure_ascii=False)[:1200]
            raise SeedFailure(f"{step}失败：{method} {path} → HTTP {status}，响应 {detail}")
        result = payload["data"]
        if result is None and not allow_null:
            raise SeedFailure(f"{step}失败：{method} {path} 的 data 意外为 null")
        return result


def iso(value: datetime) -> str:
    return value.astimezone(timezone.utc).isoformat().replace("+00:00", "Z")


def ensure(condition: bool, step: str, detail: Any) -> None:
    if not condition:
        raise SeedFailure(f"{step}失败：{detail}")


def authenticate(api: LocalApi, password: str, reset: bool) -> str:
    registration = {"email": EMAIL, "password": password, "display_name": "UX 演示用户（虚构）"}
    status, payload = api.call("注册 demo 用户", "POST", "/auth/register", body=registration)
    if status == 200 and payload.get("code") == "200":
        print("✓ 已注册全新的 ux-demo 账号")
        return payload["data"]["token"]
    if status != 422:
        detail = json.dumps(payload, ensure_ascii=False)[:1200]
        raise SeedFailure(f"注册 demo 用户失败：HTTP {status}，响应 {detail}")

    auth = api.data("登录已有 demo 用户", "POST", "/auth/login", body={"email": EMAIL, "password": password})
    token = auth["token"]
    if reset:
        api.data(
            "注销旧 demo 账号及其数据", "DELETE", "/users/me", token=token,
            body={"password": password, "confirm_email": EMAIL}, allow_null=True,
        )
        auth = api.data("重置后重新注册 demo 用户", "POST", "/auth/register", body=registration)
        token = auth["token"]
        print("✓ 已通过公开注销 API 清除旧 demo 账号并重新注册")
    else:
        print("✓ 已登录现有 ux-demo 账号")
    return token


def seed_projects(api: LocalApi, token: str, now: datetime) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for spec in PROJECT_SPECS:
        key = spec["key"]
        body = {name: spec[name] for name in ("name", "project_type", "importance_level", "description")}
        body.update(deadline_type="soft", deadline_at=iso(now + timedelta(days=180)))
        project = api.data(f"创建项目 {key}", "POST", "/projects", token=token, body=body)
        pid = project["id"]
        api.data(f"激活项目 {key}", "POST", f"/projects/{pid}/activate", token=token)
        goal = api.data(f"创建主目标 {key}", "POST", f"/projects/{pid}/goals", token=token, body={"title": spec["goal"], "goal_type": "outcome"})
        api.data(f"创建子目标 {key}", "POST", f"/projects/{pid}/goals", token=token, body={"title": spec["child_goal"], "goal_type": "completion", "parent_goal_id": goal["id"]})
        roadmap = api.data(f"创建路线 {key}", "POST", f"/projects/{pid}/roadmaps", token=token, body={"source": "user", "change_summary": spec["roadmap"]})
        rid = roadmap["id"]
        stages = []
        for index, name in enumerate(spec["stages"], 1):
            stage = api.data(f"创建阶段 {key}-{index}", "POST", f"/projects/{pid}/roadmaps/{rid}/stages", token=token, body={"name": name, "sequence_no": index})
            stages.append(stage["id"])
        api.data(f"关联目标与阶段 {key}", "PUT", f"/projects/{pid}/goals/{goal['id']}/stages", token=token, body={"links": [{"stage_id": stages[0], "contribution": "primary"}]})
        api.data(f"确认路线 {key}", "POST", f"/projects/{pid}/roadmaps/{rid}/confirm", token=token)
        api.data(f"开始首阶段 {key}", "POST", f"/projects/{pid}/roadmaps/{rid}/stages/{stages[0]}/start", token=token)
        tasks = {}
        for task_key, title, status, stage_index, priority, minutes in spec["tasks"]:
            task = api.data(f"创建任务 {task_key}", "POST", f"/projects/{pid}/tasks", token=token, body={"title": title, "stage_id": stages[stage_index], "priority": priority, "estimated_minutes": minutes})
            if status != "todo":
                task = api.data(f"更新任务状态 {task_key}", "PATCH", f"/projects/{pid}/tasks/{task['id']}", token=token, body={"status": status})
            tasks[task_key] = task["id"]
        result[key] = {"id": pid, "stages": stages, "tasks": tasks}
        print(f"✓ {spec['name']}：2 目标 / 1 路线 / 2 阶段 / 4 任务")
    return result


def seed_contents(api: LocalApi, token: str, projects: dict[str, Any]) -> tuple[dict[str, str], dict[tuple[str, str], str]]:
    contents = {}
    for key, title, content_type in CONTENT_SPECS:
        created = api.data(f"创建内容 {key}", "POST", "/learning-contents", token=token, body={"title": title, "content_type": content_type, "description": "UX 演示用虚构学习材料，不含真实个人信息。"})
        contents[key] = created["item"]["id"]
    links = {}
    for project_key, content_key, target, priority, status in CONTENT_LINKS:
        body = {"project_id": projects[project_key]["id"], "content_id": contents[content_key], "priority": priority}
        if target is not None:
            body["target_mastery_level"] = target
        link = api.data(f"关联项目内容 {project_key}/{content_key}", "POST", "/project-contents", token=token, body=body)
        if status != "not_started":
            link = api.data(f"设置项目内容状态 {project_key}/{content_key}", "PATCH", f"/project-contents/{link['id']}", token=token, body={"current_status": status})
        links[(project_key, content_key)] = link["id"]
    for project_key, task_key, content_key, relation in TASK_CONTENT_LINKS:
        api.data(f"关联任务内容 {task_key}/{content_key}", "POST", f"/projects/{projects[project_key]['id']}/tasks/{projects[project_key]['tasks'][task_key]}/contents", token=token, body={"project_content_id": links[(project_key, content_key)], "relation_type": relation, "sequence_no": 1})
    print("✓ 7 个 LearningContent / 8 个项目上下文 / 8 条 TaskContent；共享内容状态独立")
    return contents, links


def seed_sessions(api: LocalApi, token: str, now: datetime, projects: dict[str, Any], contents: dict[str, str]) -> dict[str, Any]:
    sessions = {}
    for key, project_key, title, age_hours, minutes, task_key, content_key, kind, related in SESSION_SPECS:
        ended = now - timedelta(hours=age_hours)
        started = ended - timedelta(minutes=minutes)
        body = {
            "title": title, "activity_type": kind, "started_at": iso(started), "ended_at": iso(ended),
            "duration_minutes": minutes, "primary_project_id": projects[project_key]["id"],
            "contents": [{"content_id": contents[content_key], "contribution_type": "primary"}],
            "tasks": [{"task_id": projects[project_key]["tasks"][task_key], "contribution_minutes": minutes}],
            "summary": f"完成“{title}”，形成一条可追溯的虚构学习记录。",
            "what_done": "完成预设练习并记录问题；数据仅用于开发/测试。",
            "next_steps": "按计划继续复习或实现下一项任务。",
        }
        if related:
            body["related_project_ids"] = [projects[related]["id"]]
        session = api.data(f"创建学习记录 {key}", "POST", "/learning-sessions", token=token, body=body)
        ensure(session["duration_minutes"] > 0, f"创建学习记录 {key}", "有效时长必须大于 0")
        sessions[key] = {**session, "started": started, "minutes": minutes, "project_key": project_key}
    for key, evidence_type, title in [
        ("theory_base", "test_result", "极限基础练习结果"),
        ("rust_api", "note", "Axum 联调笔记"),
        ("mixed_theory", "note", "主动回忆实验观察"),
    ]:
        api.data(f"创建学习证据 {key}", "POST", "/evidence", token=token, body={"session_id": sessions[key]["id"], "evidence_type": evidence_type, "title": title, "description": "虚构演示证据，仅用于验证真实 API 关联。"})
    print(f"✓ 6 条有效 LearningSession（共 {sum(item['minutes'] for item in sessions.values())} 分钟）/ 3 条证据")
    return sessions


def seed_mastery(api: LocalApi, token: str, links: dict[tuple[str, str], str]) -> None:
    evaluations = [
        ("theory", "shared", 1), ("theory", "shared", 2), ("theory", "math", 1),
        ("rust", "ownership", 1), ("rust", "ownership", 2), ("rust", "axum", 3),
        ("mixed", "shared", 2),
    ]
    for project_key, content_key, level in evaluations:
        api.data(f"创建掌握评价 {project_key}/{content_key}/L{level}", "POST", "/mastery-assessments", token=token, body={"project_content_id": links[(project_key, content_key)], "self_level": level, "assessment_reason": "基于虚构学习和练习记录的用户自评。"})
    print("✓ 7 条只追加 MasteryAssessment；另有未设目标和未评价内容")


def seed_reviews(api: LocalApi, token: str, now: datetime, links: dict[tuple[str, str], str], sessions: dict[str, Any]) -> dict[str, str]:
    reviews = {}
    for key, project_key, content_key, review_type in [
        ("due", "theory", "shared", "spaced_repetition"),
        ("overdue", "theory", "math", "wrong_question"),
        ("upcoming", "rust", "ownership", "spaced_repetition"),
        ("recorded", "rust", "axum", "spaced_repetition"),
        ("shared_mixed", "mixed", "shared", "manual"),
    ]:
        item = api.data(f"创建复习项 {key}", "POST", "/reviews", token=token, body={"project_content_id": links[(project_key, content_key)], "review_type": review_type})
        reviews[key] = item["id"]
    due_at = now + timedelta(hours=2)
    if due_at.astimezone(CN_TZ).date() != now.astimezone(CN_TZ).date():
        due_at = now
    for key, target, reason in [
        ("due", due_at, "安排到脚本运行日当天"),
        ("overdue", now - timedelta(days=2), "构造已逾期复习"),
        ("upcoming", now + timedelta(days=3), "构造未来复习"),
        ("shared_mixed", now + timedelta(days=5), "共享内容在另一项目独立调度"),
    ]:
        api.data(f"设置复习日期 {key}", "POST", f"/reviews/{reviews[key]}/reschedule", token=token, body={"new_next_review_at": iso(target), "reason": reason})
    api.data(f"提交复习记录", "POST", f"/reviews/{reviews['recorded']}/records", token=token, body={"performance": "good", "user_feedback": "虚构复习反馈：能够独立完成接口联调。", "learning_session_id": sessions["rust_api"]["id"], "duration_minutes": 20})
    print("✓ 5 个项目复习项：今日 / 逾期 / 未来 / 已产生记录；共享内容独立调度")
    return reviews


def seed_schedule(api: LocalApi, token: str, now: datetime, projects: dict[str, Any], sessions: dict[str, Any], reviews: dict[str, str]) -> None:
    today = now.astimezone(CN_TZ).date()
    api.data("设置今日学习目标", "PUT", f"/daily-goals/{today}", token=token, body={"target_minutes": 180, "note": "UX 虚构目标：理论学习、实践与复习。"})
    api.data("设置昨日学习目标", "PUT", f"/daily-goals/{today - timedelta(days=1)}", token=token, body={"target_minutes": 90, "note": "UX 历史目标。"})
    base = sessions["theory_base"]
    completed = api.data("创建已完成计划", "POST", "/scheduled-activities", token=token, body={"scheduled_date": str(base["started"].astimezone(CN_TZ).date()), "planned_minutes": 60, "activity_type": "task", "task_id": projects["theory"]["tasks"]["theory_done"], "project_id": projects["theory"]["id"]})
    api.data("关联计划与真实学习", "POST", f"/scheduled-activities/{completed['id']}/sessions", token=token, body={"learning_session_id": base["id"]})
    api.data("完成计划但不伪造学习", "PATCH", f"/scheduled-activities/{completed['id']}", token=token, body={"status": "completed"})
    activities = [
        ("今日任务计划", str(today), 45, "task", "theory", "theory_todo", None),
        ("今日复习计划", str(today), 20, "review", "theory", None, "due"),
        ("逾期计划", str(today - timedelta(days=2)), 60, "task", "rust", "rust_todo", None),
        ("未来计划", str(today + timedelta(days=2)), 45, "task", "mixed", "mixed_todo", None),
    ]
    for step, date, minutes, kind, project_key, task_key, review_key in activities:
        body = {"scheduled_date": date, "planned_minutes": minutes, "activity_type": kind, "project_id": projects[project_key]["id"]}
        if task_key:
            body["task_id"] = projects[project_key]["tasks"][task_key]
        if review_key:
            body["review_item_id"] = reviews[review_key]
        api.data(f"创建{step}", "POST", "/scheduled-activities", token=token, body=body)
    print("✓ 今日 / 昨日目标；今日、已完成、逾期、未来 ScheduledActivity；3 个待安排 todo 任务")


def create_question(api: LocalApi, token: str, key: str, stem: str, content_id: str) -> str:
    question = api.data(f"创建题目 {key}", "POST", "/questions", token=token, body={
        "question_type": "single_choice", "stem": stem, "answer_payload": {"option_key": "B"},
        "options": [{"option_key": "A", "content": "错误演示项", "is_correct": False}, {"option_key": "B", "content": "正确演示项", "is_correct": True}],
        "analysis": "UX 演示题解析：B 为本题预设答案。", "difficulty": 2,
        "knowledge_point_ids": [content_id], "review_status": "approved",
    })
    return question["id"]


def submit_practice(api: LocalApi, token: str, started: dict[str, Any], answers: dict[str, str]) -> None:
    session_id = started["session"]["id"]
    for question in started["questions"]:
        question_id = question["question_id"]
        api.data(f"提交练习作答 {question_id}", "POST", f"/practice-sessions/{session_id}/answers", token=token, body={"question_id": question_id, "answer": {"option_key": answers[question_id]}, "duration_seconds": 45})
    result = api.data("提交练习会话", "POST", f"/practice-sessions/{session_id}/submit", token=token)
    ensure(result["status"] == "completed", "提交练习会话", result)


def seed_practice_and_artifacts(api: LocalApi, token: str, projects: dict[str, Any], contents: dict[str, str], sessions: dict[str, Any]) -> None:
    shared_q = create_question(api, token, "主动回忆", "哪种做法属于主动回忆？", contents["shared"])
    math_q = create_question(api, token, "极限", "极限复习时应优先验证哪一类基础条件？", contents["math"])
    rust_q = create_question(api, token, "所有权", "Rust 移动值之后，原绑定通常还能否继续使用？", contents["ownership"])
    question_set = api.data("创建考研题组", "POST", "/question-sets", token=token, body={"title": "UX 考研理论与错题小题组", "project_id": projects["theory"]["id"], "question_ids": [shared_q, math_q]})
    started = api.data("开始考研题组练习", "POST", "/practice-sessions", token=token, body={"mode": "question_set", "question_set_id": question_set["id"], "project_id": projects["theory"]["id"], "learning_session_id": sessions["theory_base"]["id"]})
    submit_practice(api, token, started, {shared_q: "B", math_q: "A"})
    for project_key, question_id, answer, session_key in [("rust", rust_q, "B", "rust_api"), ("mixed", shared_q, "A", "mixed_theory")]:
        started = api.data(f"开始 {project_key} 自定义练习", "POST", "/practice-sessions", token=token, body={"mode": "custom", "question_ids": [question_id], "project_id": projects[project_key]["id"], "learning_session_id": sessions[session_key]["id"]})
        submit_practice(api, token, started, {question_id: answer})
    for project_key, title, artifact_type, content_keys in [
        ("rust", "虚构 Rust 学习记录 API 原型", "code_project", ["ownership", "axum"]),
        ("mixed", "虚构主动回忆实验复盘", "writing", ["shared", "behavior"]),
    ]:
        artifact = api.data(f"创建成果 {project_key}", "POST", "/artifacts", token=token, body={"project_id": projects[project_key]["id"], "title": title, "description": "UX 演示成果；链接指向保留示例域名，不属于真实用户。", "artifact_type": artifact_type, "links": [{"link_type": "demo", "url": f"https://example.com/ux-demo/{project_key}", "title": "虚构演示说明"}]})
        api.data(f"关联成果内容 {project_key}", "PUT", f"/artifacts/{artifact['id']}/contents", token=token, body={"items": [{"content_id": contents[key], "contribution": "primary" if index == 0 else "supporting"} for index, key in enumerate(content_keys)]})
    print("✓ 3 道已审核题 / 1 题组 / 3 次已完成练习 / 2 道错题 / 2 项成果")


def verify_seed(api: LocalApi, token: str, now: datetime, projects: dict[str, Any], links: dict[tuple[str, str], str], sessions: dict[str, Any]) -> dict[str, Any]:
    project_list = api.data("回读项目列表", "GET", "/projects?page=1&page_size=100&include_archived=true", token=token)
    ensure(project_list["total"] == 3, "回读项目列表", project_list)
    session_list = api.data("回读学习记录", "GET", "/learning-sessions?page=1&page_size=100", token=token)
    expected_minutes = sum(item["minutes"] for item in sessions.values())
    ensure(session_list["total"] == 6 and all(item["duration_minutes"] > 0 for item in session_list["items"]), "回读学习记录", session_list)
    for key, project in projects.items():
        tasks = api.data(f"回读任务状态 {key}", "GET", f"/projects/{project['id']}/tasks?page=1&page_size=100", token=token)
        statuses = {item["status"] for item in tasks["items"]}
        ensure({"completed", "in_progress", "todo"} <= statuses, f"回读任务状态 {key}", statuses)
    today = now.astimezone(CN_TZ).date()
    activities = api.data("回读计划活动", "GET", f"/scheduled-activities?from={today - timedelta(days=10)}&to={today + timedelta(days=10)}", token=token)["items"]
    ensure(any(item["scheduled_date"] == str(today) and item["status"] == "scheduled" for item in activities), "回读今日计划", activities)
    ensure(any(item["scheduled_date"] < str(today) and item["status"] == "scheduled" for item in activities), "回读逾期计划", activities)
    ensure(any(item["scheduled_date"] > str(today) for item in activities), "回读未来计划", activities)
    ensure(any(item["status"] == "completed" for item in activities), "回读已完成计划", activities)
    assessments = api.data("回读掌握历史", "GET", "/mastery-assessments?page=1&page_size=100", token=token)
    ensure(assessments["total"] == 7, "回读掌握历史", assessments)
    review_counts = {}
    for due in ("today", "overdue", "upcoming"):
        data = api.data(f"回读复习队列 {due}", "GET", f"/reviews?due={due}&page=1&page_size=100", token=token)
        ensure(data["total"] >= 1, f"回读复习队列 {due}", data)
        review_counts[due] = data["total"]
    practices = api.data("回读练习结果", "GET", "/practice-sessions?page=1&page_size=100&status=completed", token=token)
    wrong = api.data("回读错题", "GET", "/wrong-questions?status=all&page=1&page_size=100", token=token)
    artifacts = api.data("回读成果", "GET", "/artifacts?page=1&page_size=100", token=token)
    ensure(practices["total"] == 3 and wrong["total"] == 2 and artifacts["total"] == 2, "回读练习错题成果", {"practice": practices["total"], "wrong": wrong["total"], "artifacts": artifacts["total"]})
    theory_shared = api.data("回读考研共享内容", "GET", f"/project-contents/{links[('theory', 'shared')]}", token=token)
    mixed_shared = api.data("回读混合共享内容", "GET", f"/project-contents/{links[('mixed', 'shared')]}", token=token)
    ensure(theory_shared["content_id"] == mixed_shared["content_id"] and theory_shared["current_status"] == "learning" and mixed_shared["current_status"] == "achieved", "验证共享内容项目状态独立", {"theory": theory_shared, "mixed": mixed_shared})
    dashboard = api.data("回读真实报表", "GET", f"/analytics/dashboard?from={today - timedelta(days=14)}&to={today}", token=token)
    ensure(dashboard["summary"] == {"total_minutes": expected_minutes, "session_count": 6, "active_days": 6, "active_project_count": 3}, "核对 Dashboard 统计", dashboard["summary"])
    ai_status = api.data("读取 AI 可用状态", "GET", "/ai/status", token=token)
    return {"projects": 3, "sessions": 6, "minutes": expected_minutes, "assessments": 7, "reviews": review_counts, "practice_sessions": 3, "wrong_questions": 2, "artifacts": 2, "ai_available": ai_status["available"]}


def main() -> None:
    base = os.environ.get("LEARNA_API_BASE", DEFAULT_BASE)
    password = os.environ.get("LEARNA_DEMO_PASSWORD", DEFAULT_PASSWORD)
    reset = os.environ.get("LEARNA_DEMO_RESET") == "1"
    api = LocalApi(base)
    token = authenticate(api, password, reset)
    existing = api.data("检查既有演示项目", "GET", "/projects?page=1&page_size=100&include_archived=true", token=token)
    matched = [item for item in existing["items"] if item["name"] in PROJECT_NAMES]
    if len(matched) == 3 and not reset:
        print("✓ 三个 UX Demo 项目均已存在，本次不写入数据；如需按当前日期重建，请设置 LEARNA_DEMO_RESET=1")
        return
    if matched:
        raise SeedFailure("检测到不完整的 UX Demo 项目集合；为避免重复或混用数据，请设置 LEARNA_DEMO_RESET=1 后重建")
    now = datetime.now(timezone.utc).replace(microsecond=0)
    projects = seed_projects(api, token, now)
    contents, links = seed_contents(api, token, projects)
    sessions = seed_sessions(api, token, now, projects, contents)
    seed_mastery(api, token, links)
    reviews = seed_reviews(api, token, now, links, sessions)
    seed_schedule(api, token, now, projects, sessions, reviews)
    seed_practice_and_artifacts(api, token, projects, contents, sessions)
    summary = verify_seed(api, token, now, projects, links, sessions)
    print("\nUX Demo 创建并通过 API 回读校验（未输出 token 或密码）：")
    print(json.dumps({"account": EMAIL, "project_ids": {key: value["id"] for key, value in projects.items()}, **summary}, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    try:
        main()
    except SeedFailure as exc:
        print(f"\n[UX Demo 失败] {exc}", file=sys.stderr)
        sys.exit(1)
    except KeyboardInterrupt:
        print("\n[UX Demo 中断] 用户中止；部分已创建数据可用 LEARNA_DEMO_RESET=1 清理", file=sys.stderr)
        sys.exit(130)
