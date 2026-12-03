# Learna 产品重构仓库与功能审计（P0-01）

**审计日期：** 2026-12-02
**代码基线：** `main` 提交 `6a7573a`（v0.1.0 发布后）
**审计方式：** 阅读真实路由、页面、API Client、后端 Router/Service/DTO、Migration、测试与 CI；不以 README 描述作为实现证据。
**审计约束：** 本任务未修改业务代码、Migration、配置或依赖。

---

## 1. 基线事实

| 项 | 事实 |
|---|---|
| 分支 | `main` |
| 工作区 | 干净 |
| 最近提交 | `6a7573a docs(ia): 完成 V0.2 产品信息架构 Phase 0 设计` |
| 前端框架 | Vue 3 + TypeScript + Vite + Pinia + Vue Router |
| 后端 | Rust + Axum + SQLx + PostgreSQL |
| AI 服务 | Python + FastAPI + Pydantic |
| OpenAPI | `2.10.0`，125 个 path |
| 后端集成测试 | 26 个 `backend/tests/*.rs` |
| 前端测试 | 39 个 `frontend/tests/*.ts` |
| AI 测试 | 6 个 `ai-service/tests/test_*.py` |
| CI | backend fmt/clippy/test；frontend lint/test/build；AI ruff/pytest |

正式文档路径：

- `docs/AGENTS.md`、`docs/README.md`、`CONTRIBUTING.md`
- `docs/产品需求/Learna产品需求规格说明书V1.0.md`
- `docs/架构设计/Learna系统设计方案V1.0.md`
- `docs/数据库设计/Learna领域模型与ERD设计文档V1.2.md`
- `docs/接口契约/openapi.yaml`、`接口清单.md`、`设计记录/`
- `docs/架构决策/ADR-001` 至 `ADR-034`
- `docs/模块设计/M01` 至 `M12`
- `docs/工程规范/`、`docs/开发指南/`

---

## 2. 模块真实状态

状态口径：

- ✅ 已实现且有测试
- 🟡 已实现但测试不足（页面级）
- 🟠 部分实现
- ⚪ 仅有界面/占位
- ❌ 未实现
- 🐞 存在明确缺陷
- ❓ 无法确认

| 模块 | 后端 | 前端 | 测试 | 结论 |
|---|---|---|---|---|
| M01 认证与账号 | 注册/登录/JWT/资料/改密/导出/注销/审计 | Login、Settings | `auth_flow.rs`、`user_account_flow.rs`、`user-api.test.ts` | ✅ |
| M02 项目管理 | CRUD、生命周期、调度配置、事件 | 列表、详情、调度面板 | `project_flow.rs`、`project_scheduling_flow.rs`、`projects-api.test.ts` | 🟡 页面级测试不足 |
| M03 学习内容 | 内容/标签/关系/ProjectContent | 内容树、详情、项目关联 | `content_flow.rs`、`contents-*.test.ts` | 🟡 项目内容视图缺失 |
| M04 学习规划 | 目标/路线/阶段/里程碑/任务/依赖/计划/优先级 | 规划工作台、计划页 | `task_flow.rs`、`roadmap_flow.rs`、`schedule_flow.rs`、`priority_flow.rs` | 🟡 任务-内容关系缺失 |
| M05 学习活动 | 会话/证据/多项目/多任务/多内容 | 活动页、计时/补记 | `session_flow.rs`、`sessions-*.test.ts` | 🟡 项目执行入口缺失 |
| M06 掌握度 | 自评/系统/AI/确认/拒绝/历史 | 掌握页、总体掌握 | `mastery_flow.rs`、`overall_mastery_flow.rs` | 🟡 项目上下文路由未接 |
| M07 复习 | 队列/反馈/策略/分享/延期/历史 | 复习页、工具面板 | 复习逻辑测试位于后端/API 测试 | 🟡 项目复习视图缺失 |
| M08 题库练习 | 题库/审核/题组/练习/主观/错题/AI 题 | 题库/题组/练习 | `question_flow.rs`、`question_set_flow.rs`、`practice_flow.rs` | 🟡 项目题池过滤不足 |
| M09 成果 | 成果/链接/内容/附件 | 成果页、附件组件 | `artifact_flow.rs`、`artifact_asset_flow.rs` | 🟡 项目成果页未独立 |
| M10 生活记录 | 记录/导入/授权/统计 | 生活页 | `life_log_flow.rs`、`life-api.test.ts` | ✅ |
| M11 数据分析 | Dashboard/项目/内容/复习/计划/生活 | 报告页、项目选择 | `report_flow.rs`、`plan_analysis_flow.rs` | ✅ 只读聚合 |
| M12 AI | 状态/分析/路线/题/提案 | AI 页、提案页 | `ai_analysis_flow.rs`、`roadmap_generate_flow.rs`、`proposal_flow.rs` | 🟡 项目上下文 UI 不完整 |

---

## 3. 当前路由与页面映射

| 路由 | 页面 | 主要 API/模块 | 项目上下文 |
|---|---|---|---|
| `/login` | LoginView | `auth` | 无 |
| `/dashboard` | DashboardView | analytics/projects/sessions/goals/mastery | 全局 |
| `/projects` | ProjectsView | projects | 全局 |
| `/projects/:projectId` | ProjectDetailView | projects、scheduling、events | 仅本页 |
| `/contents` | ContentsView | contents/tags/relations/project-contents | 无；仅 `q` |
| `/sessions` | SessionsView | learning-sessions/evidence | 无；API 支持项目过滤 |
| `/mastery` | MasteryView | mastery-assessments/project-contents | Store 项目选择 |
| `/overall-mastery` | OverallMasteryView | overall-mastery | 全局 |
| `/reviews` | ReviewView | reviews/policies/shares | 无；API 支持项目过滤 |
| `/questions` | QuestionsView | questions/wrong-questions/AI | 无 |
| `/question-sets` | QuestionSetsView | question-sets | 无 |
| `/practice` | PracticeView | practice-sessions | 无路由 |
| `/artifacts` | ArtifactsView | artifacts/assets | 页面筛选 |
| `/roadmaps` | RoadmapsView | planning APIs | `?project=`；默认第一个 active |
| `/plans` | PlansView | daily-goals/scheduled-activities/suggestions | 全局 |
| `/life` | LifeView | life-records/consents | 个人 |
| `/ai` | AiAnalysisView | ai/status/analysis | Store 项目选择 |
| `/proposals` | ProposalsView | proposals | 全局 |
| `/reports` | ReportsView | analytics | 全局/项目选择 |
| `/settings` | SettingsView | users/me | 个人 |
| `/:pathMatch(.*)*` | NotFoundView | 无 | 无 |

当前 `App.vue` 有 18 个平级导航入口；项目详情通过 4 个全局链接离开项目上下文。

---

## 4. 主要组件与 API 对应

| 页面/组件 | 关键组件 | API Client |
|---|---|---|
| ProjectDetail | ProjectOverviewCard、ProjectLifecycleCard、ProjectSchedulingPanel | `projects.ts`、`projectScheduling.ts` |
| Contents | ContentTreePanel、ContentDetailPanel、ContentRelationPanel、ContentTagPanel、ProjectLinkPanel | `contents.ts` |
| Planning | GoalPanel、RoadmapPanel、StageBoard、TaskPanel | `planning.ts`、`ai.ts` |
| Plans | DailyGoalPanel、ActivityListPanel、ActivityFormDialog | `schedule.ts` |
| Sessions | SessionFormDialog、EvidencePanel、SessionList | `sessions.ts` |
| Mastery | MasteryRowList、评价表单、历史面板 | `mastery.ts` |
| Reviews | ReviewToolsPanel、队列/反馈/历史 | `review.ts` |
| Questions | QuestionListPanel、QuestionFormDialog、QuestionAiGenerateDialog | `question.ts`、`ai.ts` |
| QuestionSets | 题组列表/编辑 | `question.ts` |
| Practice | PracticeRunner、结果/错题 | `practice.ts` |
| Artifacts | ArtifactList/Detail、ArtifactAttachments | `artifact.ts` |
| Reports | 六个 Panel | `analytics.ts` |
| AI | AI 状态/分析/报告 | `ai.ts` |
| Proposals | diff/接受/拒绝 | `proposals.ts` |

---

## 5. 关键数据库表与关系

已核对 Migration：

| 表 | 关键事实 |
|---|---|
| `learning_projects` | 有 `theory_enabled`/`practice_enabled`，但 DTO/OpenAPI 未暴露 |
| `project_contents` | 项目+内容唯一；目标等级/状态/优先级/自动复习 |
| `learning_tasks` | 项目/阶段/里程碑；无内容关联 |
| `scheduled_activities` | task_id/review_item_id/content_id；无 project_id |
| `daily_learning_goals` | 用户+日期唯一 |
| `learning_sessions` | primary_project_id；session_projects/session_contents/task_sessions |
| `learning_evidence` | 可关联 session，证据快照 |
| `mastery_assessments` | 项目内容评价；历史追加 |
| `review_items` | project_content_id 可空；个人/项目作用域 |
| `review_records` | learning_session_id 可空 |
| `questions` / `question_knowledge_points` | 题目无 project_id；知识点关联 content |
| `question_sets` | project_id 可空 |
| `wrong_question_states` | project_id 可空 |
| `artifacts` | project_id 可空；附件表独立 |
| `change_proposals` | 提案表存在；**无独立 `ai_tasks` 表，也无 ai_task_id/model/prompt 字段** |
| `audit_events` | 横切审计，无业务外键 |

---

## 6. 现有测试覆盖

- 后端 26 个集成测试，覆盖认证、项目、内容、规划、任务、计划、活动、证据、掌握、总体掌握、复习、题库、题组、练习、成果、附件、生活、报表、AI、提案、审计、JSON 信封；
- 前端 39 个测试文件，以 API 契约、Store、规则/表单为主；**项目/页面级路由与跨模块组合测试不足**；
- AI 6 个测试文件，覆盖内部鉴权、分析、提案、Prompt、生成题；
- CI 三栈全绿是当前验收门禁。

未覆盖重点：

- 项目子路由刷新/切换/竞态；
- 项目功能开关显隐；
- 项目日程与全局日程一致性；
- 计划-学习显式关联；
- TaskContent 同项目校验；
- 项目题池过滤；
- AI 项目上下文权限边界。

---

## 7. 当前项目上下文传递

- 只有 `ProjectDetailView` 从 `route.params.projectId` 读取项目；
- `RoadmapsView` 读 `?project=`，无参数时 `projects[0]`（第一个 active）；
- `MasteryView` 用 Store 项目选择；
- `AiAnalysisView` 用 Store 项目选择；
- `ContentsView`/`SessionsView`/`ReviewView`/`QuestionsView`/`PracticeView` 无页面级项目过滤；
- 项目详情四个入口均指向无项目参数的全局路由；
- 从全局回到项目没有来源上下文；
- 浏览器的刷新/深链只能恢复 `/projects/:id`，不能恢复项目子功能。

---

## 8. 已存在的跨模块联动

| 联动 | 现状 |
|---|---|
| 项目 → 规划 | 后端嵌套在 `/projects/{id}`；前端通过 `?project=` |
| 内容 → 项目 | `project-contents` 存在；内容详情可关联项目 |
| 任务 → 计划 | `scheduled_activities.task_id` |
| 复习 → 计划 | `review_item_id` |
| 计划 → 学习 | 无显式关联；仅 task/content 可间接关联 |
| 学习 → 任务/内容/证据 | `task_sessions`、`session_contents`、`learning_evidence` |
| 学习/练习 → 掌握 | 掌握评价可引用证据；练习结果当前未直接进入 mastery API |
| 掌握 → 复习 | 项目内容可创建复习项 |
| 成果 → 内容/项目 | artifacts.project_id、artifact_contents |
| 提案 → 计划 | schedule_change 应用到 ScheduledActivity |
| AI → 提案 | 路线/计划/题生成 |

---

## 9. 缺失或断裂的业务流程

1. 项目内无法从概览进入规划/内容/执行/掌握/练习/分析并保持上下文。
2. 任务无法表达预期项目内容（TaskContent 缺失）。
3. 项目日程不能稳定按项目过滤（ScheduledActivity 无 project_id）。
4. 计划与实际学习无显式关联（无链接表/外键）。
5. 项目内随机/专项练习可能抽到其他项目内容。
6. 项目级活动/复习/掌握/成果页面缺失（API 已支持部分过滤）。
7. 全局今日计划无法显示/分组项目归属。
8. 项目概览无统一、真实的聚合口径。
9. 项目功能开关无法驱动导航。
10. AI 项目上下文未贯穿页面与提案过滤。
11. 全局导航层级过平。
12. 旧路由与新项目路由无兼容方案。

---

## 10. 兼容性风险

- `theory_enabled`/`practice_enabled` 进 `ProjectItem` 属新增只读字段，需更新 OpenAPI/前端类型/测试，旧客户端应兼容；
- 路由改名为 `/knowledge`、`/today` 需要旧 URL 跳转并保留 query；
- 项目子路由必须避免与 `/projects/:id` 的匹配冲突；
- 若新增 `scheduled_activities.project_id`，旧数据可空，不能强制回填；
- TaskContent/计划-学习链接需新 Migration，历史数据不能因外键失败；
- 不合并 M02-M12，不重复统计；
- AI Task 当前没有独立持久化表，项目化 AI 不能假装已有完整任务历史。

---

## 11. 最需要解决的 15 个问题（优先级）

| # | 问题 | 优先级 | 证据 |
|---|---|---|---|
| 1 | 项目上下文丢失、项目子路由缺失 | P0 | 路由表、ProjectDetail 链接、Roadmaps 默认项目 |
| 2 | 无 ProjectWorkspaceLayout/项目二级导航 | P0 | App.vue、ProjectDetailView |
| 3 | 项目功能开关未进 API | P0 | `learning_projects` vs `ProjectItem` |
| 4 | ScheduledActivity 无项目上下文 | P0 | migration 0016 |
| 5 | 计划与 LearningSession 无显式关联 | P0 | migration 0016/0006 |
| 6 | Task 与 ProjectContent 无关联 | P1 | migration 0004/0005 |
| 7 | 项目内容视图缺失 | P1 | ContentsView 全局树 |
| 8 | 项目练习未按项目过滤 | P1 | `practice/selector.rs` Random |
| 9 | 项目活动/复习/掌握/成果页面缺失 | P1 | Sessions/Reviews/Mastery/Artifacts 页面 |
| 10 | 项目概览指标未定义 | P1 | M11 仅任务/阶段/时间；内容分析独立 |
| 11 | 全局今日计划无项目身份 | P1 | ScheduledActivity 字段 |
| 12 | AI 项目上下文未贯穿 UI/提案过滤 | P2 | api/ai.ts、ProposalsView |
| 13 | 旧路由/全局导航兼容未实现 | P2 | router/index.ts、App.vue |
| 14 | 跨项目共享内容影响提示不足 | P2 | ContentsView/ProjectLinkPanel |
| 15 | AI Task 无独立持久化/审计字段 | P2 | `change_proposals` 表 |

---

## 12. 工程检查命令（实际存在）

| 命令 | 用途 |
|---|---|
| `bash scripts/check/check.sh` | 三栈格式/静态检查（以脚本实际内容为准） |
| `bash scripts/test/test.sh` | 三栈测试（需 PostgreSQL/AI 环境） |
| `cd backend && cargo fmt --all -- --check` | Rust 格式 |
| `cd backend && cargo clippy --all-targets -- -D warnings` | Rust 静态检查 |
| `DATABASE_URL=... cargo test` | 后端集成测试 |
| `cd frontend && node node_modules/vue-tsc/bin/vue-tsc.js --noEmit -p tsconfig.app.json` | 前端类型 |
| `cd frontend && node node_modules/vitest/vitest.mjs run` | 前端测试 |
| `cd frontend && node node_modules/vite/bin/vite.js build` | 前端构建 |
| `cd ai-service && uv run pytest -q`、`uv run ruff check app tests` | AI 测试/静态检查 |

注：本地 Windows 全量后端测试需 `CARGO_PROFILE_TEST_DEBUG=0`；pre-push 因本地 locale 的 pg_trgm 测试差异，约定由 CI 验收。

---

## 13. 审计边界

- 未逐行审查全部 26 个后端测试与 39 个前端测试，仅按文件与关键实现归类；
- 未运行完整三栈测试（本任务只审计，不修改）；
- AI Task 的“任务”在代码中是编排过程，不是独立表；项目化 AI 需要另行设计任务持久化，不在 P0-01 决策；
- 本报告是 P0-02 至 P0-05 的输入，不代表任何领域模型或 API 变更已批准。
