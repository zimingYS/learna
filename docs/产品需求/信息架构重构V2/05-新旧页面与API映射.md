# 新旧页面与 API 映射

**状态：** Phase 0 设计
**用途：** 迁移时逐项对照，避免“页面改了但 API/数据没接上”或“新建第二套数据”。

---

## 1. 当前页面 → 新页面

| 当前路由 | 当前页面 | 新路由 | 新归属 | 处理方式 |
|---|---|---|---|---|
| `/dashboard` | DashboardView | `/dashboard` | 全局 | 保留，补项目入口 |
| `/projects` | ProjectsView | `/projects` | 全局 | 保留 |
| `/projects/:projectId` | ProjectDetailView | `/projects/:projectId` | 项目概览 | 升级为工作空间概览 |
| `/contents` | ContentsView | `/knowledge` | 全局知识库 | 改名 + 保留搜索 |
| `/contents?project=ID` | ContentsView | `/projects/ID/contents` | 项目内容 | 新项目内容视图 |
| `/roadmaps` | RoadmapsView | `/projects/ID/planning` | 项目规划 | 迁入项目；无项目跳项目列表 |
| `/plans` | PlansView | `/today` | 全局今日计划 | 改名；保留计划能力 |
| `/sessions` | SessionsView | `/sessions` | 全局学习记录 | 保留 |
| `/sessions?project=ID` | SessionsView | `/projects/ID/execution` | 项目执行 | 新项目执行视图 |
| `/mastery` | MasteryView | `/projects/ID/mastery` | 项目掌握 | 迁入项目；无项目跳项目列表 |
| `/overall-mastery` | OverallMasteryView | `/overall-mastery` | 个人总体掌握 | 保留，归入数据分析二级 |
| `/reviews` | ReviewView | `/reviews` | 全局复习中心 | 保留 |
| `/questions` | QuestionsView | `/questions` | 全局题库 | 保留，归入知识库二级 |
| `/question-sets` | QuestionSetsView | `/question-sets` | 全局题组 | 保留，归入知识库二级 |
| `/practice` | PracticeView | `/practice` | 全局练习 | 保留；项目内练习另建入口 |
| `/artifacts` | ArtifactsView | `/artifacts` | 全局成果资产 | 保留，归入知识库二级 |
| `/artifacts?project=ID` | ArtifactsView | `/projects/ID/artifacts` | 项目成果 | 项目成果标签 |
| `/ai` | AiAnalysisView | `/ai` | 全局 AI | 保留，归入 AI 助手二级 |
| `/proposals` | ProposalsView | `/proposals` | 全局提案 | 保留，归入 AI 助手二级 |
| `/reports` | ReportsView | `/reports` | 全局分析 | 保留，归入数据分析二级 |
| `/reports?project=ID` | ReportsView | `/projects/ID/analytics` | 项目分析 | 项目分析页 |
| `/life` | LifeView | `/life` | 生活记录 | 保留 |
| `/settings` | SettingsView | `/settings` | 设置 | 保留 |

新增页面（不是重写现有页面）：

| 新路由 | 页面 | 说明 |
|---|---|---|
| `/projects/:id/planning` | 项目规划 | 复用 RoadmapsView 内部组件 |
| `/projects/:id/contents` | 项目内容 | 新列表 + 复用内容详情/关系/标签 |
| `/projects/:id/execution` | 项目执行 | 新项目日程/活动组合 |
| `/projects/:id/mastery` | 项目掌握与复习 | 复用掌握/复习组件 |
| `/projects/:id/practice` | 项目练习与成果 | 复用练习/成果组件 |
| `/projects/:id/analytics` | 项目分析 | 复用 M11 报表组件 |
| `/projects/:id/settings` | 项目设置 | 复用项目表单/调度/危险操作 |
| `/today` | 今日计划 | 由 PlansView 迁移 |

---

## 2. 当前 API 能力映射

### 2.1 全局页

| 页面 | 现有 API |
|---|---|
| Dashboard | `GET /analytics/dashboard`、`GET /projects`、`GET /learning-sessions`、`GET /daily-goals`、`GET /scheduled-activities`、`GET /overall-mastery` |
| Projects | `GET/POST/PATCH/DELETE /projects`、生命周期端点 |
| Knowledge | `GET/POST/PATCH/DELETE /learning-contents`、标签、关系、`project-contents` |
| Today | `GET/PUT /daily-goals`、`GET/POST/PATCH/DELETE /scheduled-activities`、`GET /scheduling/suggestions` |
| Reviews | `GET/POST /reviews`、records、pause/resume/archive/reschedule、policies、shares |
| Sessions | `GET/POST/PATCH/DELETE /learning-sessions`、contents/projects/tasks、`/evidence` |
| Reports | `GET /analytics/dashboard|projects/{id}|contents|reviews|plans|life` |
| Overall mastery | `GET /overall-mastery`、`GET /overall-mastery/{content_id}`、重算 |
| Life | `GET/POST/PATCH/DELETE /life-records`、导入、consents |
| AI | `GET /ai/status`、`POST /ai/analysis`、`POST /ai/roadmaps/generate`、`POST /ai/questions/generate` |
| Proposals | `GET /proposals`、`GET /proposals/{id}`、accept/reject、`POST /ai/plans/propose` |
| Questions | `/questions` CRUD、review、versions、wrong-questions、AI generate |
| Question sets | `/question-sets` CRUD、items 替换 |
| Practice | `/practice-sessions` start/list/fetch/answers/submit/abandon/grade |
| Artifacts | `/artifacts` CRUD、contents、attachments |
| Settings | `/users/me`、password、export、delete |

### 2.2 项目页

| 项目页 | 现有 API | 缺口 |
|---|---|---|
| 概览 | `GET /projects/{id}`、`GET /analytics/projects/{id}`、`GET /analytics/contents?project_id`、`GET /learning-sessions?primary_project_id`、`GET /reviews?project_id`、`GET /artifacts?project_id` | 今日计划项目过滤；可选 overview 聚合 |
| 规划 | goals/roadmaps/stages/milestones/tasks/dependencies 全部已实现 | TaskContent |
| 内容 | `GET /project-contents?project_id`、`POST /project-contents`、`PATCH/DELETE /project-contents/{id}`、`GET/POST /learning-contents` | 项目内容列表 UI；TaskContent |
| 执行 | `GET /learning-sessions?primary_project_id`、`POST/PATCH`、session contents/projects/tasks；`GET/POST/PATCH/DELETE /scheduled-activities` | ScheduledActivity project_id；计划-学习关联 |
| 掌握复习 | mastery-assessments、project-contents、reviews（支持 project_id） | 项目路由/页面；项目复习筛选 UI |
| 练习成果 | practice-sessions（project_id）、wrong-questions（project_id）、question-sets（project_id）、artifacts（project_id） | 项目题池过滤；项目练习 UI |
| 分析 | analytics/projects/{id}、analytics/contents?project_id | 无综合完成率 |
| 设置 | projects CRUD、lifecycle、priority、commitment、events | `theory_enabled`/`practice_enabled` 契约 |

---

## 3. 新增/变更契约清单（Phase 1-5）

### Phase 1

| 契约 | 类型 | 说明 |
|---|---|---|
| `ProjectItem.theory_enabled` | 字段新增（只读） | 布尔；source=`learning_projects.theory_enabled` |
| `ProjectItem.practice_enabled` | 字段新增（只读） | 布尔；source=`learning_projects.practice_enabled` |
| `PUT /projects/{id}/modules`（候选） | 端点新增 | 修改两个开关；需要 ADR 审核，Phase 1 可不提供修改，只提供读取 |

### Phase 2（可选）

| 契约 | 类型 | 说明 |
|---|---|---|
| `GET /analytics/projects/{project_id}/overview` | 端点新增 | 只读聚合：指标、今日待办计数、最近活动、到期复习；owner 校验；只读快照事务 |

### Phase 3

| 契约 | 类型 | 说明 |
|---|---|---|
| `task_contents` 表 | 领域变更 | task_id + project_content_id + relation_type + sequence_no；ADR-033 |
| `GET/POST /projects/{id}/tasks/{task_id}/contents` | 端点新增 | 列出/添加任务内容关联 |
| `DELETE /projects/{id}/tasks/{task_id}/contents/{project_content_id}` | 端点新增 | 解除关联 |

### Phase 4

| 契约 | 类型 | 说明 |
|---|---|---|
| `scheduled_activities.project_id` | 字段新增（可空） | 项目日程过滤；ADR-034 |
| `GET/POST /scheduled-activities` 增加 `project_id` | 查询/请求字段 | 创建时校验一致性 |
| `scheduled_activity_sessions` 表 | 领域变更 | 计划与学习记录多对多；ADR-034 |
| `GET/POST /scheduled-activities/{id}/sessions` | 端点新增 | 关联/查看实际学习 |
| `GET /learning-sessions` 增加 `scheduled_activity_id`（候选） | 查询字段 | 通过链接表过滤，或单独端点 |

### Phase 5

| 契约 | 类型 | 说明 |
|---|---|---|
| `POST /practice-sessions` 的 project 过滤 | 行为补强 | 随机/知识点模式按项目内容集合过滤题池 |
| `GET /questions` 的 project_id 过滤（候选） | 查询字段 | 通过 knowledge_points → project_contents 子查询，不新增题目项目字段 |
| 错题 → 复习关联（候选） | 领域变更 | 需确认 review_type=wrong_question 是否关联题目；Phase 5 评审 |

---

## 4. 数据归属映射

| 数据 | 唯一写入方 | 项目视图 | 全局视图 |
|---|---|---|---|
| 项目 | M02 | `GET /projects/{id}` | 项目列表/首页 |
| 目标/路线/阶段/里程碑/任务 | M04 | 项目规划 | 仅摘要/任务建议 |
| 内容资产 | M03 | 只读详情 + 新建 | 知识库 |
| 项目内容 | M03 | 项目内容页 | 内容详情中的项目列表 |
| 计划活动 | M04 | 项目日程（按项目过滤） | 今日计划 |
| 学习活动 | M05 | 项目执行（主要项目） | 全局学习记录 |
| 掌握评价 | M06 | 项目掌握 | 总体掌握/分析摘要 |
| 复习 | M07 | 项目复习 | 复习中心 |
| 题库/题组 | M08 | 项目练习 | 知识库二级 |
| 成果 | M09 | 项目成果 | 全部成果 |
| 生活 | M10 | 不进入项目 | 生活记录 |

---

## 5. 迁移原则

1. 先加新路由与新页面壳，再逐步迁移组件；旧页面在迁移完成前保持可用。
2. 旧路由 redirect 不得丢失 `q`、`tab`、`project` 等参数。
3. 新项目路由以 `projectId` 为唯一上下文；旧的 `?project=` 仅用于兼容跳转。
4. 不复制业务数据；项目视图只做过滤。
5. 不为迁移删除 API；新增 API 先更新 OpenAPI 与契约文档。
6. 涉及领域模型的变更（TaskContent、ScheduledActivity.project_id、计划-学习链接）必须先通过 ADR，不在 Phase 1 实施。

---

## 6. 不迁移/不改动的能力

- 登录、设置、生活记录保持个人级；
- 个人总体掌握保持全局，不放项目；
- M11 报表保持只读，不在项目模块重复聚合 SQL；
- 后端模块不合并，不跨模块直接导入 Service；
- 既有审计、AI Proposal、软删、归属校验规则不变。
