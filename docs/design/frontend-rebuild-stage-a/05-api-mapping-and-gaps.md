# 05 API 能力映射与后端缺口

## 1. 页面 → API 映射

| 页面 | 复用的前端 API / 后端能力 | 状态 |
|---|---|---|
| 登录/注册 | `login` `register`（`/auth/login` `/auth/register`） | ✅ 可用 |
| 初始化向导 | `createProject` / `createGoal` / `createRoadmap` / `createStage` / `fetchAiStatus` | 🟡 部分（掌握度规则配置缺口） |
| 工作台 | `fetchDashboard` `/analytics/dashboard`、`fetchReviewItems`、`fetchSessions`、`fetchProjects`、`fetchTaskSummaries`、`fetchProposals` | 🟡 部分（AI 待确认跨类型聚合缺口） |
| 项目列表 | `fetchProjects`、`fetchTaskSummaries` | 🟡 部分（项目级复习/AI 草案批量计数缺口） |
| 项目详情 | `fetchProject`、`fetchRoadmaps`、`fetchStages`、`fetchTasks`、`fetchProjectContents`、`fetchReviewItems`、`fetchProposals` | ✅ 可用（按页面组合） |
| 目标与阶段 | `fetchGoals`、`fetchRoadmaps`、`fetchStages`、`fetchMilestones`、`applyStageAction` | ✅ 可用 |
| 任务 | `fetchTasks`、`createTask`、`updateTask`、`fetchDependencies`、`fetchTaskContents` | ✅ 可用 |
| 学习项详情 | `fetchProjectContents`、`fetchContent`、`fetchAssessments`、`createAssessment`、`confirmAssessment`、`rejectAssessment`、`fetchEvidence`、`fetchReviewItems` | 🟡 部分（三事件模型与手动认定缺口） |
| 学习执行页 | `createSession`、`updateSession`、`createEvidence`、`startPractice`、`createReviewItem` | ✅ 可用（专注草稿持久化缺口） |
| 项目复习 | `fetchReviewItems`、`submitReview`、`rescheduleReview`、`fetchRescheduleHistory`、`acceptProposal` | ✅ 可用 |
| 复习中心 | 同上 + `fetchReviewRecords`、`fetchPolicies`、`upsertPolicy` | ✅ 可用 |
| AI 建议收件箱 | `fetchProposals`、`acceptProposal`、`rejectProposal`、`fetchAssessments`（建议行）、`createAiSuggestion` | 🟡 部分（无统一 AIDraft/版本/差异聚合） |
| 设置·项目配置 | `fetchProjects`、`updateProject`、项目调度 API | ✅ 可用 |
| 设置·掌握度规则 | 无现成 API | ❌ 缺口 |
| 设置·AI 服务 | `fetchAiStatus` 只读；无配置写入 API | ❌ 缺口 |
| 设置·数据与审计 | `exportAccount`；无备份恢复/审计日志 API | ❌ 缺口 |
| 全局搜索 | 无跨域搜索 API；只能分域查询 | ❌ 缺口 |
| 通知 | 无通知 API；现有 `NotificationBell` 通过多域聚合 | 🟡 前端聚合 |
| 登出 | 无 token 吊销 API；仅前端清除本地 token | ❌ 安全缺口 |

## 2. 后端能力缺口清单

| 编号 | 缺口 | 影响页面 | 严重度 | 建议处理 |
|---|---|---|---|---|
| API-01 | 掌握度事件模型：当前 `mastery-assessments` 以单条记录包含 self/system/recognized 字段，产品要求 AssessmentEvent / DeterminationEvent / CurrentDetermination 分离，且“手动变更当前认定”没有独立接口 | 学习项详情、掌握度、AI 草案确认 | 高 | 先 ADR 明确事件模型；若暂不拆表，前端只能展示现有字段，必须标记“产品规则变更待确认”，禁止伪造三事件 |
| API-02 | 掌握度规则配置（L0–L4 文案、自评是否影响认定、系统/AI 等级上限）无 API | 设置·掌握度规则、初始化 | 高 | 新增用户级配置表与读写 API；确认前设置页只读展示默认规则 |
| API-03 | AI 服务配置（地址、草案保留策略）无 API；`/ai/status` 仅 available/model/reason，无 degraded/unknown 与最后检查时间 | 设置·AI、全局 AI 状态 | 中 | 扩展 status 契约或增加设置 API；前端把未知映射为“未知”而非在线 |
| API-04 | 备份恢复、审计日志、历史保留策略无 API | 设置·数据与审计 | 中 | 新增后端能力；未完成前页面明确“暂不可用”，不提供假按钮 |
| API-05 | 统一 AIDraft 聚合：`proposals` 与掌握度 `ai-suggestions` 分属不同领域，无统一类型/版本历史/差异视图/失效状态查询 | AI 建议收件箱、项目 AI 建议 | 高 | 新增聚合查询 API 或统一 AIDraft 领域服务；此前前端只能分域展示，不可拼装成“已确认” |
| API-06 | 项目级 review/AI 草案批量计数无接口；项目列表无法一次拿齐每个项目的到期/逾期/AI 待确认 | 项目列表、工作台 | 中 | 增加项目摘要批量接口；或明确前端聚合成本与降级策略 |
| API-07 | 全局搜索无跨域接口 | Topbar 全局搜索 | 中 | 新增搜索 API（项目/任务/学习项/复习项）或先限制为当前项目搜索 |
| API-08 | 学习执行专注草稿持久化无接口；刷新/跨设备不保留 | 学习执行页 | 中 | 前端 localStorage 作为临时兜底 + 后端草稿接口（另行确认） |
| API-09 | 登出无 token 吊销接口（已有记忆中的 v0.1 遗留） | 认证 | 高（安全） | 新增 token version/黑名单与退出接口；未实现前不得宣称“安全登出” |
| API-10 | 通知无独立 API | Topbar 通知 | 低 | 可暂用多域聚合；后续补通知中心 |
| API-11 | 练习/成果/生活记录等旧模块无新 IA 入口，但 API 仍存在 | 迁移期 | 低 | 旧路由保留直达；新 IA 验收后决定二期入口或下线 |

## 3. 实施策略

1. **复用现有 API 的页面**：工作台（除 AI 聚合）、项目列表（除批量复习摘要）、项目详情、目标与阶段、任务、项目复习、复习中心、学习执行（除草稿）。
2. **必须先补后端能力的页面**：设置·掌握度规则、设置·AI 配置、设置·数据与审计、AI 建议收件箱（统一草案）、手动认定变更、登出吊销。
3. **可先做前端骨架、后端未就绪时显示能力缺口的页面**：AI 建议收件箱、全局搜索、通知中心；不得提供假按钮或模拟成功。
4. **旧前端不删除**：新前端在独立入口验收通过前，旧页面保留直达；验收通过后再切换主导航并清理旧页面。
