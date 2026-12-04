# ADR-038 Todo 边界与完成语义

**状态：** 已批准并实现（2026-12-04）
**依据：** `docs/product/PRODUCT_BASELINE_V2.md` §3、M13 实现

## 决策

1. Todo 是独立领域（M13），**不并入** `LearningTask` 或 `ScheduledActivity`。
2. 数据表 `todos`：`owner_id` 必填；`project_id` 可空；`due_date` 可空。
3. 完成必须写 `completed_at`；取消完成清空；**删除不代表完成**。
4. Todo 不参与项目进度、任务完成率、掌握度或复习统计。
5. 今日/逾期/全部筛选以业务日期为准：今日 = `due_date = today`；逾期 = `due_date < today` 且未完成。
6. Todo 可转为正式任务：转换是显式用户操作，需保留来源（v1.0 基线要求；当前实现未交付，排 P1）。
7. 导航上 Todo 属于“工作台/Today Plan”，不新增一级入口。

## 后果

- 需要独立的 CRUD、完成/取消、筛选与首页汇总。
- 转换功能必须在后端以事务保证“创建任务 + 关联来源 + 标记 Todo 已转换”，不得前端串行拼接。
- 删除 Todo 不影响任何项目数据。

## 验证

`todo_flow.rs`（完成时间、筛选、隔离、删除、与项目任务分离）、`todos-api.test.ts`、工作台快捷组件截图验收。
