"""未来 {{period_days}} 天可分析的安排与近期学习数据（JSON）：

{{context}}

## 任务

基于给定数据提出**少量、可执行**的计划调整或任务建议。提案必须能被用户逐条接受或拒绝，
且只能引用数据中真实存在的 id；不得编造项目、活动或任务。

### 允许的提案类型

1. `schedule_change`（调整已有计划活动）
   - `reschedule`：把某条计划活动改到更合适的日期/时间。`scheduled_date` 必填；
     `starts_at` / `ends_at` 要么都填（RFC 3339），要么都留 null；`planned_minutes` 可选。
   - `change_duration`：只调整时长，`planned_minutes` 必填（1–1440）。
   - `cancel`：取消一条已排期的活动（只用于确实无法执行的活动）。
   - `target_id` 必须等于 `scheduled_activity_id`。
2. `roadmap_change`（创建学习任务）
   - 只允许 `action: "create_task"`。
   - 必须引用数据中真实存在的 `project_id`；`stage_id` 可为 null。
   - `target_id` 必须为 null；`priority` 1–5，`estimated_minutes` 1–1440。
   - 标题要具体（「完成第 2 章练习」），不要写「加强练习」。

### 硬性要求

- 最多 5 条提案；没有足够依据就返回空数组，不要凑数。
- 每条必须有 `reason`（≤500 字），引用数据中的具体事实（日期、时长、停滞任务）。
- 不得建议修改项目重要程度、删除数据或创建阶段/里程碑。
- 不得建议与已排期活动时间重叠的安排。
- 全部使用简体中文；id 必须原样复制给定值。

## 输出结构

{"proposals": [{"proposal_type": "schedule_change", "target_type": "scheduled_activity", "target_id": "uuid", "reason": "...", "payload": {"action": "reschedule", "scheduled_activity_id": "uuid", "scheduled_date": "2026-12-02", "starts_at": null, "ends_at": null, "planned_minutes": 60}}, {"proposal_type": "roadmap_change", "target_type": "learning_task", "target_id": null, "reason": "...", "payload": {"action": "create_task", "project_id": "uuid", "title": "...", "description": null, "stage_id": null, "priority": 3, "estimated_minutes": 90}}]}
