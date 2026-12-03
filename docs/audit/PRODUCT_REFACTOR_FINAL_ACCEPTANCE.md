# Learna 项目中心化重构最终验收（v0.2.0）

**日期：** 2026-12-03
**范围：** Phase 0 至 Phase 7
**结论：** 项目中心化重构完成，v0.2.0 可发布；带明确已知限制。

---

## 1. 20 项目标

| # | 目标 | 状态 | 依据 |
|---|---|---|---|
| 1 | 项目是主要学习工作上下文 | ✅ | 项目工作空间布局/导航/子路由 |
| 2 | 全局与项目导航层级清晰 | ✅ | 11 主入口 + 项目 8 页 + 知识资产二级 |
| 3 | 项目深层路由可刷新/直接打开 | ✅ | 路由测试、`useProjectContext` |
| 4 | 上下文不丢失/不串用 | ✅ | 请求代际 + 项目路由参数 |
| 5 | 全局知识库与项目内容同一资产 | ✅ | LearningContent/ProjectContent、项目内容页 |
| 6 | 项目掌握/复习独立 | ✅ | project_id 过滤、显式共享 |
| 7 | 规划/内容/任务互相关联 | ✅ | TaskContent（Migration 0025） |
| 8 | 项目任务进入项目日程 | ✅ | ScheduledActivity.project_id（Migration 0026） |
| 9 | 全局今日计划聚合全部项目 | ✅ | Today + 项目名/自由学习 |
| 10 | 计划与真实学习分离 | ✅ | 链接表不自动完成计划 |
| 11 | 学习记录关联多内容/任务 | ✅ | session_contents/task_sessions |
| 12 | 学习证据进入掌握度 | ✅ | 既有 M05/M06 + 项目上下文 |
| 13 | 掌握度影响项目复习 | ✅ | project_content_id 复习 + 项目过滤 |
| 14 | 练习/错题进入复习 | ⚠️ | 错题本与项目题池已通；错题到 ReviewItem 的直接关联仍需后续字段 |
| 15 | 成果关联技能/任务 | ⚠️ | 成果-内容-项目已通；任务/技能直连仍需后续模型 |
| 16 | 项目/全局分析一致 | ✅ | M11 项目/内容/Dashboard |
| 17 | AI 识别项目上下文 | ✅ | 分析/路线生成项目上下文补强 |
| 18 | AI Proposal 需确认 | ✅ | Proposal 项目过滤 + 既有确认流 |
| 19 | 用户数据隔离 | ✅ | E2E 跨用户 404/空结果 |
| 20 | AI 不可用不影响手动功能 | ✅ | 既有降级测试 |

---

## 2. 关键实现

- 项目布局：`frontend/src/layouts/ProjectWorkspaceLayout.vue`
- 项目上下文：`frontend/src/composables/useProjectContext.ts`
- 项目内容页：`frontend/src/views/projects/ProjectContentsView.vue`
- 项目执行页：`frontend/src/views/projects/ProjectExecutionView.vue`
- 项目概览指标：`frontend/src/components/projects/ProjectOverviewMetrics.vue`
- TaskContent：Migration `0025`、`backend/src/modules/task/task_content.rs`
- 计划项目/学习关联：Migration `0026`、`backend/src/modules/schedule/link_service.rs`
- 项目题池：`backend/src/modules/practice/selector.rs`
- AI 项目上下文：`backend/src/modules/ai_task/context.rs`
- 端到端验收：`backend/tests/project_refactor_e2e.rs`

---

## 3. 验证

| 检查 | 结果 |
|---|---|
| backend fmt/clippy | Passed |
| TaskContent 5 例 | Passed |
| 日程项目/关联 6 例 | Passed |
| 项目题池 3 + practice_flow 9 | Passed |
| 提案项目过滤 10 | Passed |
| 项目 E2E 1 条完整链路 | Passed |
| 前端 vue-tsc | Passed |
| 前端 41 测试文件 / 272 测试 | Passed |
| 前端 vite build | Passed |
| AI pytest 68 / ruff | Passed |
| 后端全量测试 | 仅 `content_flow::similar_titles_coexist...` 本地 pg_trgm locale 失败；已知环境差异 |
| GitHub CI | 待推送后验证 |

---

## 4. 已知限制

- 错题到 ReviewItem 的直接关联（题目维度）未新增；
- 成果与任务/技能点的直接关联未新增；
- AI Task 没有独立持久化表；路线/分析/提案沿用编排与 Proposal；
- 项目设置页暂时复用项目详情页；
- OCR、登出令牌吊销、导出范围、统一 toast/脏检查等 v0.1 遗留仍在；
- 性能/安全审查为代码级检查，未做外部渗透/压测。

## 5. 发布判断

v0.2.0 完成项目中心化信息架构与核心闭环，已知限制不影响主学习旅程。发布门禁以 GitHub CI 三 job 全绿为准。
