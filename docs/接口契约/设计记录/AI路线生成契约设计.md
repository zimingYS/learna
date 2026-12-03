# AI 路线生成契约设计（M12 Phase 2）

**范围：** `POST /api/v1/ai/roadmaps/generate`
**依据：** PRD §14.1、§14.3；ERD §5.1；M12 模块设计 §4、§10；ADR-024（D-133 ~ D-138）
**状态：** ✅ 已设计并实现（2026-12-01）。

---

## 1. 数据与不变量

- 不新增表；响应写现有 `roadmaps` + `stages`。
- `roadmaps`：`status='draft'`、`source='ai'`、`created_by=当前用户`、`change_summary=AI summary`。
- `stages`：`status='pending'`、`completion_method='user'`、`sequence_no` 按 AI 返回顺序。
- 不产生 `confirmed_at`，不修改现有 active 路线；用户需手动 confirm。
- AI 输出不写任务、里程碑、完成条件、依赖。

---

## 2. 接口

`POST /api/v1/ai/roadmaps/generate`

```json
{
  "project_id": "…",
  "goal_description": "三个月掌握 Rust 异步编程"
}
```

响应：

```json
{
  "roadmap": {
    "id": "…",
    "project_id": "…",
    "version": 1,
    "status": "draft",
    "source": "ai",
    "change_summary": "先打基础，再做项目",
    "confirmed_at": null,
    "created_by": "…",
    "created_at": "…",
    "updated_at": "…"
  },
  "stages": [
    {
      "id": "…",
      "roadmap_id": "…",
      "name": "基础语法",
      "description": "变量、类型与控制流",
      "sequence_no": 1,
      "status": "pending",
      "completion_method": "user",
      "started_at": null,
      "completed_at": null,
      "created_at": "…",
      "updated_at": "…"
    }
  ],
  "model": "deepseek-chat",
  "generated_at": "…"
}
```

---

## 3. 错误映射

| 场景 | 变体 | HTTP | code |
|---|---|---|---|
| 项目不存在 / 非本人 | `NotFound` | 404 | `NOT_FOUND` |
| `goal_description` 空或过长 | `Validation` | 422 | `VALIDATION_ERROR` |
| AI 服务不可达 / 5xx / 结构无效 | `Upstream` | 502 | `UPSTREAM_ERROR` |
| AI 服务未配置 | `Unavailable` | 503 | `SERVICE_UNAVAILABLE` |

---

## 4. 事务边界

- 事务外：读项目名、已有阶段数、调用 ai-service（禁止长事务持锁）。
- 事务内：插入 roadmap（版本 max+1）→ 依次插入 stages → commit。
- 任一写入失败整体回滚；AI 输出校验失败时不开启事务。

---

## 5. 测试

- `roadmap_rules.rs` 单测：阶段数量/名称重复/长度、goal 规范化。
- `tests/roadmap_generate_flow.rs` 集成：
  1. 正常生成 draft + 两阶段并回读列表；
  2. 非法 AI 输出 502 且不落库；
  3. 越权项目 404 且不调用模型。
- Python `tests`：模板存在性、严格 schema、错误分类由既有 LLM 错误测试覆盖；新增端点加入内部鉴权测试。
