# Learna 信息架构重构 V2（Phase 0 设计基线）

**状态：** Phase 0 设计文档已产出，待项目负责人审核
**日期：** 2026-12-02
**目标版本：** v0.2.0（Phase 1-6 完成后）
**本阶段约束：** 仅审计与设计；不修改业务代码、不修改 Migration、不删除页面或 API

---

## 1. 本目录是什么

本目录是 Learna 产品信息架构重构的 Phase 0 交付，回答：

- 当前页面、路由、API、领域模型实际是什么；
- 为什么要从“平级功能模块导航”转向“项目中心工作空间 + 全局跨项目入口”；
- v0.2 的全局导航、项目工作空间、路由与跨模块流程如何设计；
- 哪些领域缺口需要先评审，哪些可以复用现有能力；
- Phase 1-6 的任务、依赖、验收、测试与风险。

## 2. 文档清单

| 文档 | 内容 |
|---|---|
| `01-当前架构审计与问题清单.md` | 当前路由、导航、页面/API、数据模型审计；问题分级 |
| `02-产品信息架构V2.md` | 新版产品模型、全局/项目导航、路由方案、旧路由兼容 |
| `03-项目工作空间设计.md` | 项目头部、二级导航、八个页面职责、功能开关、指标口径 |
| `04-用户工作流设计.md` | 11 条跨模块业务链路与触发条件 |
| `05-新旧页面与API映射.md` | 现有页面/API 到新结构的映射；新增契约清单 |
| `06-UI重构路线图.md` | Phase 0-6 任务、依赖、验收、测试与风险 |
| `docs/架构设计/应用流程设计V2.md` | 前端组合、后端边界、项目上下文与聚合架构 |
| `docs/架构决策/ADR-032-项目中心工作空间与信息架构V2.md` | 信息架构与项目工作空间（草案） |
| `docs/架构决策/ADR-033-任务与项目学习内容关联.md` | TaskContent 领域关系（草案） |
| `docs/架构决策/ADR-034-计划活动项目上下文与学习记录关联.md` | 计划项目上下文与执行关联（草案） |

## 3. 用户已确认的四项决策

1. 项目工作空间：Project Detail + Project Internal Navigation。
2. 学习内容：Hybrid，全局知识库 + 项目内内容关联与独立学习状态。
3. 学习计划与执行：Hybrid，项目内任务/项目日程 + 全局今日计划。
4. 全局功能：Both，保留跨项目总览，同时提供项目内部完整管理。

## 4. 本轮不做什么

- 不创建 `ProjectWorkspaceLayout.vue`、不修改 Vue Router、不迁移页面。
- 不新增或修改数据库 Migration。
- 不新增 TaskContent、ScheduledActivity.project_id 或计划-学习记录关联表。
- 不修改后端模块边界，不合并 M02-M12 Service。
- 不把本目录的设计描述成已经实现。

## 5. 审核时需要重点确认

1. 全局主导航是否接受“10 个主入口 + 二级分组”的组织方式（题库/题组/成果/AI 提案进入二级）。
2. 项目工作空间是否采用 8 个页面（概览、规划、内容、执行、掌握与复习、练习与成果、分析、设置）。
3. `theory_enabled` / `practice_enabled` 是否在 Phase 1 先开放到 `ProjectItem` 契约，用它控制项目导航。
4. ADR-033（TaskContent）与 ADR-034（计划项目上下文/执行关联）是否进入 Phase 3/4 正式评审。
5. 项目概览是否接受“分开展示规划/内容/掌握/时间/成果指标，不输出综合完成率”。

## 6. 建议路径与仓库现状的对应关系

用户建议的 `docs/product/`、`docs/architecture/`、`docs/planning/` 是通用英文目录。Learna 现有文档体系使用中文目录与中文文件名；为保持单一体系，本阶段采用：

| 建议路径 | 实际路径 |
|---|---|
| `docs/product/PRODUCT_INFORMATION_ARCHITECTURE_V2.md` | `docs/产品需求/信息架构重构V2/02-产品信息架构V2.md` |
| `docs/product/PROJECT_WORKSPACE_DESIGN.md` | `docs/产品需求/信息架构重构V2/03-项目工作空间设计.md` |
| `docs/product/USER_WORKFLOW_DESIGN.md` | `docs/产品需求/信息架构重构V2/04-用户工作流设计.md` |
| `docs/architecture/APPLICATION_FLOW_DESIGN.md` | `docs/架构设计/应用流程设计V2.md` |
| `docs/planning/UI_REFACTOR_ROADMAP.md` | `docs/产品需求/信息架构重构V2/06-UI重构路线图.md` |
