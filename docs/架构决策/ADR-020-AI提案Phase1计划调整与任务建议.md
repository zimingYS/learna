# ADR-020: AI 提案 Phase 1 —— 计划调整与任务建议

**状态：** 已落定（2026-11-30，M12 Phase 1）
**影响范围：** M12 AI 智能服务（`plan_change`、`change_proposals`）、M04 调度（`scheduled_activities.proposal_id`）、M04 任务（AI 创建任务）
**前置：** PRD §4.4 / §4.5 / §14.1 / §16.2；TAD §6.4；ERD V1.2 §5.5；M12 文档 §3 决策 4~6；ADR-006（删除语义）、ADR-017（调度 Phase 1）

## 背景

M12 的分析链路已落地（同步、不落库），但 AI 建议无法转成可执行变更：`change_proposals` 没有 Migration，`plan_change` 是空壳，三项决策未定。用户确认 Phase 1 范围为「计划调整 + 任务建议」，过期只返回 `is_expired`，接受失败整体回滚保持 `pending`。

## 决策

### D-101：Phase 1 只做两类提案

| `proposal_type` | `target_type` | 动作 | 落地 |
|---|---|---|---|
| `schedule_change` | `scheduled_activity` | `reschedule` / `change_duration` / `cancel` | 更新计划活动 |
| `roadmap_change` | `learning_task` | `create_task` | 创建学习任务 |

**不做**：`content_create`、`mastery_change`（依赖 M03/M06 未冻结的确认流程）、`roadmap` 结构变更、AI 自动应用、批量接受。

### D-102：提案生成同步调用，外部 HTTP 不进事务

`POST /api/v1/ai/plans/propose` 同步调用 Python `/internal/plans/propose-adjustment`，超时沿用 `AiClient` 90s。取数 → 调模型 → 校验 → 写 `change_proposals`，其中 HTTP 调用在事务外。不建 `ai_tasks` 表（v1 同步，ERD 无此表）。

### D-103：建 `change_proposals`，并补 `scheduled_activities.proposal_id`

Migration `0018` 按 ERD §5.5 建表，字段：`id / owner_id / proposal_type / target_type / target_id / payload / reason / status / created_at / reviewed_at / applied_at`。

- `payload` 为 JSONB，结构由服务层白名单校验，**不能绕过领域规则**；
- `target_id` 可空：`create_task` 生成时为空，接受后回填新任务 ID；
- 状态 CHECK 保留 ERD 五值（`pending / accepted / rejected / expired / applied`），Phase 1 代码只产生 `pending / rejected / applied`；
- 索引 `(owner_id, status, created_at DESC)`；
- `scheduled_activities` 增加可空 `proposal_id` 外键（`ON DELETE SET NULL`），用于追溯「这条计划由哪条提案改过」。ADR-017 预留的列在此补齐。

### D-104：payload 严格结构 + 白名单

`schedule_change`：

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

- `reschedule`：`scheduled_date` 必填；`starts_at` / `ends_at` 可空但必须成对合法；`planned_minutes` 可选；
- `change_duration`：`planned_minutes` 必填（1–1440），其他时间字段忽略；
- `cancel`：只允许 `scheduled → cancelled`；
- 出现 `importance_level`、`status` 等白名单外字段 → 422。

`roadmap_change`：

```json
{
  "action": "create_task",
  "project_id": "uuid",
  "title": "完成第 2 章练习",
  "description": "可选",
  "stage_id": "uuid 或 null",
  "priority": 3,
  "estimated_minutes": 90
}
```

- `title` 1–200；`priority` 1–5，缺省 3；`estimated_minutes` 1–1440，可空；
- `stage_id` 必须属于该项目；`milestone_id` 不在 Phase 1 开放；
- 任何 payload 不得直接修改 `importance_level`（PRD §5.1）。

### D-105：过期只返回 `is_expired`，不写 `expired`

提案生成后 7 天视为过期。列表/详情返回 `is_expired: bool`；`accept` 时过期返回 409，`reject` 仍允许（用于清理）。数据库 `status` 保持 `pending`，不引入后台任务。理由：避免「库里 pending、API 说 expired」的两套事实。

### D-106：接受是单事务，失败整体回滚保持 `pending`

`accept` 在一个事务内完成：`SELECT … FOR UPDATE` → 过期/状态校验 → payload 校验 → 执行领域变更 → 置 `applied` + `reviewed_at` / `applied_at` → 写审计日志。任一步失败整体回滚，提案保持 `pending`，用户修复冲突后可重试。**不引入 `accepted` 中间态**。

### D-107：`roadmap_change` 只创建任务

接受时 `INSERT learning_tasks`：`status='todo'`、`created_source='ai'`、`priority` 缺省 3；`target_id` 回填新任务 ID。不创建路线 / 阶段 / 里程碑，不改项目重要程度。

### D-108：`schedule_change` 复用 M04 校验

接受时在同一事务内直接执行目标 SQL（M12 文档方案 A），复用 `schedule::rules` 纯函数：

- `ensure_editable`：只允许 `proposed / scheduled`；
- `validate_interval` / `parse_minutes`；
- 冲突检测复用与 `activity_service` 相同的 SQL 条件（同 owner、同日、`status IN ('proposed','scheduled')`、时间重叠、排除自身）。冲突返回 409，提案保持 `pending`。

### D-109：归属校验一律 404，目标不存在不泄漏

提案、计划活动、项目、阶段均按 `owner_id` 过滤。他人数据与不存在统一 404/422，不提供 ID 探测。

### D-110：审计以结构化日志代替审计表

项目当前无审计表（`README §6.4`）。接受提案写 `tracing::warn!`，字段包含 `owner_id`、`proposal_id`、`proposal_type`、`action`、`target_id`。审计表落地后再替换，不在本阶段新建审计表。

## 后果

- AI 建议第一次产生业务写入，但被限制在「用户逐条接受 + 同事务领域校验」内；
- 过期不落状态，减少一个状态机分支与后台任务依赖；
- `scheduled_activities.proposal_id` 让计划变更可追溯；
- 任务创建不经过 `task::service`，而是同事务直接 INSERT + 复用规则，符合 M12 文档方案 A；后续提案类型增多时再抽 `apply_in_tx` 接口；
- 内容创建、掌握度提案、AI 生成路线仍不在本阶段，占位端点不得表现为已完成。
