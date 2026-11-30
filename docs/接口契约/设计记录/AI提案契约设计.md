# AI 提案契约设计（M12 Phase 1）

**范围：** 计划调整提案（`schedule_change`）、任务创建提案（`roadmap_change`）、生成 / 列表 / 详情 / 接受 / 拒绝
**依据：** PRD §4.4 / §4.5 / §14.1 / §16.2；TAD §6.4；ERD V1.2 §5.5；ADR-020（D-101 ~ D-110）
**状态：** ✅ Phase 1 已实现（2026-11-30）。内容创建、掌握度提案、AI 生成路线不在本阶段。

---

## 1. 数据

Migration `0018`：

### `change_proposals`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | UUID PK | |
| `owner_id` | UUID FK → users | `ON DELETE CASCADE` |
| `proposal_type` | VARCHAR(40) | `schedule_change` / `roadmap_change` |
| `target_type` | VARCHAR(40) | `scheduled_activity` / `learning_task` |
| `target_id` | UUID NULL | 目标 ID；`create_task` 接受后回填 |
| `payload` | JSONB | 白名单结构 |
| `reason` | TEXT | 1–500 字，AI 必须给出理由 |
| `status` | VARCHAR(20) | 五值 CHECK；Phase 1 只产生 `pending / rejected / applied` |
| `created_at` | TIMESTAMPTZ | |
| `reviewed_at` | TIMESTAMPTZ NULL | 接受 / 拒绝时间 |
| `applied_at` | TIMESTAMPTZ NULL | 应用成功时间 |

索引：`(owner_id, status, created_at DESC)`。

### `scheduled_activities.proposal_id`

可空 UUID，FK → `change_proposals(id) ON DELETE SET NULL`。提案接受后写入，用于追溯。

**不变量**：

- 提案必须属于一个用户；AI 提案的 owner 必须拥有目标实体（ERD §6 第 9 条）；
- `accepted` 与 `applied` 在 Phase 1 合并：接受成功即 `applied`；失败不落任何状态（保持 `pending`）；
- `expired` 不写入数据库，只由 `created_at + 7d` 计算 `is_expired`；
- `payload` 不得越过领域校验；接受失败必须整体回滚。

---

## 2. 端点

| 方法 | 路径 | 说明 |
|---|---|---|
| POST | `/api/v1/ai/plans/propose` | 生成提案（同步调模型，落库 `pending`） |
| GET | `/api/v1/proposals` | 列表（`status`、`page`、`page_size`） |
| GET | `/api/v1/proposals/{id}` | 详情 |
| POST | `/api/v1/proposals/{id}/accept` | 接受并应用（单事务） |
| POST | `/api/v1/proposals/{id}/reject` | 拒绝 |

### 2.1 生成请求

```json
{
  "period_days": 7,
  "project_id": "uuid 或省略"
}
```

- `period_days` 1–30，缺省 7（提案窗口短期才有意义）；
- `project_id` 限定项目；不属于当前用户 → 404。

### 2.2 生成响应

```json
{
  "items": [
    {
      "id": "uuid",
      "proposal_type": "schedule_change",
      "target_type": "scheduled_activity",
      "target_id": "uuid",
      "payload": {},
      "reason": "本周三的计划与已有复习冲突",
      "status": "pending",
      "is_expired": false,
      "created_at": "2026-11-30T10:00:00Z",
      "reviewed_at": null,
      "applied_at": null
    }
  ],
  "model": "deepseek-chat",
  "generated_at": "2026-11-30T10:00:05Z",
  "context": {
    "period_days": 7,
    "project_id": null,
    "planned_count": 3,
    "task_count": 5,
    "session_count": 4,
    "truncated": false
  }
}
```

生成 0 条提案时返回 `items: []`，不报错。

### 2.3 列表

`GET /api/v1/proposals?status=pending&page=1&page_size=20`

- `status` ∈ `pending / accepted / rejected / expired / applied`；缺省返回全部；
- 按 `created_at DESC, id DESC`；
- 每项带 `is_expired`。

### 2.4 接受 / 拒绝

`POST /api/v1/proposals/{id}/accept` → 返回应用后的提案（`status=applied`，`target_id` 可能被回填）。

`POST /api/v1/proposals/{id}/reject` → 返回 `status=rejected`。

- 非 `pending` → 409；
- 过期（`is_expired`）接受 → 409；拒绝允许；
- 目标已被删除 / 状态不可编辑 / 时间冲突 → 409 或 404，提案保持 `pending`。

---

## 3. payload 契约

### 3.1 schedule_change

```json
{
  "action": "reschedule",
  "scheduled_activity_id": "uuid",
  "scheduled_date": "2026-12-02",
  "starts_at": "2026-12-02T19:00:00+08:00",
  "ends_at": "2026-12-02T20:00:00+08:00",
  "planned_minutes": 60
}
```

| `action` | 必填 | 可选 | 应用 |
|---|---|---|---|
| `reschedule` | `scheduled_activity_id`、`scheduled_date` | `starts_at` / `ends_at`、`planned_minutes` | 更新日期、时间、时长；冲突检测 |
| `change_duration` | `scheduled_activity_id`、`planned_minutes` | — | 只更新时长 |
| `cancel` | `scheduled_activity_id` | — | `scheduled → cancelled` |

- `starts_at` / `ends_at` 必须同为 null 或同为合法 RFC 3339，且 `ends_at >= starts_at`；
- `planned_minutes` 1–1440；
- 白名单外字段（如 `importance_level`、`status`）→ 422。

### 3.2 roadmap_change

```json
{
  "action": "create_task",
  "project_id": "uuid",
  "title": "完成第 2 章练习",
  "description": null,
  "stage_id": null,
  "priority": 3,
  "estimated_minutes": 90
}
```

- 只允许 `create_task`；
- `title` 1–200；`priority` 1–5（缺省 3）；`estimated_minutes` 1–1440（可空）；
- `stage_id` 必须属于 `project_id` 对应项目；
- 接受后创建 `learning_tasks`：`status=todo`、`created_source=ai`。

---

## 4. 生成链路

```text
POST /api/v1/ai/plans/propose
  → plan_change::service::generate(state, owner_id, req)
      1. 校验 period_days / project_id 归属
      2. 取数（只读，owner 过滤）：
           - 未来 period_days 天的计划活动（proposed / scheduled）
           - 未完成任务（todo / in_progress / blocked）
           - 近 period_days 天学习活动摘要
      3. 事务外调 AiClient → /internal/plans/propose-adjustment
      4. 校验返回结构（serde + payload 白名单）
      5. 逐条校验目标归属与可应用性（不写业务变更）
      6. 单事务 INSERT change_proposals（pending）
      7. 返回本次生成的提案
```

模型输出不合法 → 502；没有可分析数据 → 422，且不调用模型。

## 5. 接受链路

```text
POST /api/v1/proposals/{id}/accept
  → plan_change::service::accept(&db, owner_id, id)
      BEGIN
      1. SELECT … FROM change_proposals WHERE id = $1 AND owner_id = $2 FOR UPDATE
      2. 非 pending → 409；is_expired → 409
      3. payload::validate(proposal_type, payload)?
      4. 按类型执行：
           schedule_change：
             - 锁活动（owner_id + id）
             - ensure_editable(status)
             - 按 action 更新 / 取消；冲突检测（排除自身）
             - UPDATE scheduled_activities SET proposal_id = $proposal_id
           roadmap_change：
             - 校验项目 / 阶段归属
             - INSERT learning_tasks（todo, ai）
             - UPDATE change_proposals SET target_id = 新任务 ID
      5. UPDATE change_proposals SET status='applied', reviewed_at=now(), applied_at=now()
      6. tracing::warn!(proposal.apply)
      COMMIT
```

**任何一步失败 → 整体回滚，提案保持 `pending`。** 不接受「先 accepted 再异步应用」。

## 6. 错误映射

| 场景 | HTTP | code |
|---|---|---|
| 未认证 | 401 | `UNAUTHORIZED` |
| 提案 / 目标不存在、非本人 | 404 | `NOT_FOUND` |
| 提案已处理（非 pending） | 409 | `CONFLICT` |
| 提案已过期（accept） | 409 | `CONFLICT` |
| 计划活动状态不可编辑 | 409 | `CONFLICT` |
| 新时段与已有计划冲突 | 409 | `CONFLICT` |
| payload 结构非法 / 越界 / 白名单外字段 | 422 | `VALIDATION_ERROR` |
| 项目 / 阶段不属于当前用户 | 404 / 422 | `NOT_FOUND` / `VALIDATION_ERROR` |
| ai-service 未配置 | 503 | `SERVICE_UNAVAILABLE` |
| 模型超时 / 返回结构非法 | 502 | `UPSTREAM_ERROR` |
| 无计划 / 任务 / 活动可分析 | 422 | `VALIDATION_ERROR` |

## 7. 事务边界

| 操作 | 事务 |
|---|---|
| 生成提案 | 取数与模型调用在事务外；落库单事务 |
| 接受 | 单事务：锁提案 → 校验 → 领域变更 → 置 applied → 审计 |
| 拒绝 | 单语句 |
| 列表 / 详情 | 只读 |

## 8. 测试要点

- 生成：桩 ai-service 返回 2 条提案（各类型），断言落库、`is_expired=false`、目标归属；
- 越权：他人项目 / 提案 / 活动一律 404；
- 接受 `reschedule`：日期 / 时间更新，`proposal_id` 写入，状态 `applied`；
- 接受 `create_task`：任务创建、`created_source=ai`、`target_id` 回填；
- 冲突：新时段与另一活动重叠 → 409 且提案仍 `pending`；
- 已处理 / 过期 → 409；
- 拒绝：`status=rejected`，不产生业务变更；
- payload 白名单：出现 `importance_level` → 422；
- 模型不可用 → 502/503，不产生提案。
