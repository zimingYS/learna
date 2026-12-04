# Learna UX-00 只读体验审计（IA V2）

> **历史文档说明（2026-12-04 更新）**：本文记录旧页面体系，仅作历史参考。
> 当前 v1.0 验收基线为 `docs/product/PRODUCT_BASELINE_V2.md`；Rebuild 导航与路由以 `frontend/src/router/index.ts`、`RebuildLayout.vue` 为准。
> 当前 UX 使用逻辑评估见 `docs/product/SYSTEM_USAGE_LOGIC_REVIEW_2026-12-04.md`。


> 审计日期：2026-12-02  
> 审计对象：当前工作树（包含任务开始前已经存在的未提交业务改动，本任务不改动这些文件）  
> 审计方式：静态阅读路由、Vue 视图/组件、Pinia store、API client，以及为核实口径所必需的 Rust service/SQL 与 ADR。  
> 交付边界：只新增本文档；不修改代码、不安装依赖、不格式化、不提交。  
> 证据等级：“静态确定”表示可由当前分支或 SQL 直接推出；“待运行时验证”表示仍需浏览器、故障注入或特定数据/视口复核。本文不把任何未运行检查写成通过，也不使用“已经修复”的表述。

---

## 1. 审计依据、基线与口径

### 1.1 阅读依据

- `D:/Downloads/Learna_UX专项整改与交互重构_Agent指令包.md`：UX-00 及 3.1–3.14。
- `docs/AGENTS.md`、`docs/README.md`、`docs/工程规范/交付报告模板.md`。
- `docs/产品需求/项目概念设计-v0.1.md`。
- `docs/产品需求/信息架构重构V2/01-当前架构审计与问题清单.md`、同目录 02–06。
- `docs/架构决策/ADR-010-学习活动时长计时删除与证据边界.md`。
- 为避免沿用旧 Phase 0 缺口，另核对 ADR-015、018、023、028、032、034、035 及当前 Backend 实现。
- `frontend/src/router/index.ts`、`App.vue`、`styles/tokens.css`、`styles/forms.css`，以及主要 views、components、stores、api。

### 1.2 文档状态冲突的处理

1. IA V2 的 02/03 文档仍标为“Phase 0 / 待审核”，但 ADR-032 标为“已批准并实现”，当前代码也已有工作空间、路由与 flags。本文用 **ADR-032 + 当前代码 + 本次指令包**作为 IA 核对基线，不把 Phase 0 的“尚未实现”直接当成现状。
2. ADR-034/035 顶部标为“已批准并实现”，正文仍残留“未批准/候选/不实施”等草案语句。本文只确认代码里已经存在的 `project_id`、TaskContent、计划—学习链接，不据残留文字推断业务尚未落地。
3. 指令包要求 AI 不可用时可“前往设置配置模型服务”，但 `docs/AGENTS.md:122-126` 要求密钥保存在服务端，当前 IA V2 设置页也只定义资料/密码/导出/注销。本文把“AI 设置入口”记为**需要产品裁决的断点**，不建议在前端增加 API Key 表单。

### 1.3 分级规则

- **P0**：核心流程被确定阻断、写错业务事实/项目作用域，或存在数据安全问题。
- **P1**：主要流程断点、跨页范围错误、明显误导用户理解的指标/状态。
- **P2**：可用性、状态分态、信息层级、响应式、组件重复等质量缺陷。
- **P3**：局部过期文案、低频兼容性或装饰性细节。
- 仅影响读侧展示且不改变业务事实的指标问题通常列 P1；只有实际写入错误事实、错误项目或核心不可达才列 P0。条件性风险不会写成“已复现”。

### 1.4 覆盖范围与结论摘要

本文按 **23 个逻辑页面**计数：项目概览与项目设置分开，项目掌握与个人总体掌握分开，项目执行与全局学习记录分开，项目分析与全局报告分开；全局/项目复习和全局/项目成果作为同一逻辑页的两个作用域检查。全局 Shell 单列，不计入 23 页。

- **P0 共 6 项**：规划主区域不可达、ProjectContent 默认 L0、同型项目路由切换混作用域、复习项目过滤失效、项目内创建个人复习、项目内错题跨项目读写。
- 主要问题不是“缺一套新数据”：全局/项目大多复用同一 API；真正缺口是过滤参数未生效、preset/固定作用域不完整、路由切换不刷新、动作未串成闭环。
- 计划完成未伪造 LearningSession；掌握和复习算法仍由 Backend 执行；AI 题审核与成果附件均有真实实现。这些不应被误报为“完全未实现”。
- 严重度完整计数与 ID 清单见第 5 节；最优先 10 项见第 9 节。

---

## 2. 全局 Shell、路由与专项事实核对

### 2.1 当前路由与导航事实

- `frontend/src/router/index.ts:35-99` 已有项目工作空间及 overview/planning/contents/execution/mastery/reviews/practice/artifacts/analytics/settings 子路由。
- `frontend/src/App.vue:14-100` 有 11 个主入口和 4 个“知识资产”次入口；`/practice` 虽在 `router/index.ts:155-159` 保留，但不在任何侧栏入口中。
- `ProjectWorkspaceLayout.vue:30-38` 的 `<RouterView/>` 没有按 `projectId` 设置 key；`useProjectContext.ts:52-65` 只保证项目头部请求有 generation，子页面是否刷新仍取决于各页自己。
- `ProjectNavigation.vue:33-42` 用完整路径相等判断 active；进入 `/reviews` 或 `/artifacts` 深链时，对应的“掌握与复习/练习与成果”均不激活。

### 2.2 全局 Shell 问题表

| ID | 级别 | 问题与代码证据 | 影响 |
|---|---|---|---|
| G-01 | P1 | **窄屏没有折叠导航策略。** `App.vue:672-733` 只把 sidebar 改为横向 `overflow-x:auto`，保留全部入口并隐藏滚动条，没有当前项滚入视野或“更多”菜单。 | 主流程入口需要长距离横滑；实际 320px 表现待运行时验证。 |
| G-02 | P1 | **全局练习/错题缺少可发现入口，深链 active 也断裂。** `/practice` 存在于 `router/index.ts:155-159`，但 `App.vue:14-100` 未收录；`ProjectNavigation.vue:33-42` 又不把 reviews/artifacts 映射到所属 tab。 | 路由存在不等于用户可达；与 ADR-032 D-172/D-173 不一致。 |
| G-03 | P2 | **页面名、导航名和 IA 分组不一致。** 例如侧栏“今日计划/知识库/学习记录/数据分析/AI 助手/提案中心”，页面分别写“学习计划/学习内容/学习活动/报告/AI 分析/AI 提案”（`PlansView.vue:117-123`、`ContentsView.vue:46-52`、`SessionsView.vue:72-78`、`ReportsView.vue:193-199`、`AiAnalysisView.vue:27-33`、`ProposalsView.vue:122-128`）；`App.vue:79-100` 还把“个人总体掌握”放入知识资产。 | 削弱位置感；与 ADR-032 D-172 的归属不一致。 |
| G-04 | P2 | **Tokens 尚未覆盖布局/排版/状态系统。** `tokens.css:4-52` 只有颜色、圆角、阴影和 ease，无页面宽度、间距、字号、控件高度、断点 token；`--ink-4:#a4aec0`（`:19-23`）被用于表单 hint、指标说明等重要文字（`forms.css:89-93`、`DashboardView.vue:1117-1122`）。 | 各页重复定义并产生语义漂移；实际对比度未测量，不宣称 WCAG 已失败。 |
| G-05 | P2 | **公共 Dialog 缺焦点与脏数据保护。** `ModalDialog.vue:12-30,33-53` 有 Esc、遮罩关闭、滚动锁，但无 focus trap、初始焦点/焦点恢复、dirty guard 或 submitting close guard；Life/Proposal/Review 等处仍使用 `window.confirm`。 | 表单可因 Esc/遮罩直接丢失，确认交互不一致。 |
| G-06 | P1 | **全局搜索既可能旧响应覆盖新词，也不能直达所选内容/题目。** `GlobalSearch.vue:29-93` 无 generation/取消；`:101-107,173-199` 每个内容或题目只携带相同关键词跳列表，不携带 item id。 | 慢网下结果可能与当前词不符；点击具体结果仍要再次找。乱序覆盖待故障注入验证。 |
| G-07 | P2 | **通知 badge 将同一逾期复习重复计入。** `NotificationBell.vue:19-25,60-71` 直接相加 overdue 与 today；Backend `review/service.rs:45-55` 的 today 为 `<= 今日末`，overdue 为 `< now`，二者重叠。 | 待办总数可高于去重后的真实事项数；不是跨用户安全问题。 |

### 2.3 粉色悬浮快捷按钮来源

- 对 `frontend/src` 检索 `position: fixed`、`floating`、`fab`、“悬浮/快捷按钮”等，仅 `components/ui/ModalDialog.vue:58-72` 的模态遮罩命中 `position: fixed`。
- **结论仅限源码：未找到 Learna 前端实现该悬浮按钮的证据。** 不断言截图中的按钮一定来自浏览器扩展，也不建议直接删除；真实 DOM 来源检查为 **Not Run**。

---

## 3. 逐页职责、目标、操作与状态总表

> 下表的“问题”列链接到第 4 节。Loading/Error/Empty/Disabled 只描述代码中确实存在或缺失的分支，不代表已经做过视觉验收。

| # | 页面与真实职责 / 最重要目标 | 当前主操作与次操作 | 空错载禁用、响应式与复用 | 问题 |
|---|---|---|---|---|
| 01 | **首页 Dashboard**：聚合今日目标、活动、项目、趋势、掌握与近期记录；目标是回答“今天做什么”。 | 主：跳项目/计划/记录；次：报告、生活、AI。没有直接 Start。 | 有 skeleton 和局部 empty；6 请求 `Promise.allSettled`，但 3 个失败被静默；1280px 双栏，有 1180/760px 等断点。 | D-01～D-06 |
| 02 | **项目列表**：创建、筛选、分页并进入项目；目标是识别下一项目。 | 主：新建、整卡进入；次：状态/归档筛选、分页。 | 有 skeleton、分页 disabled、创建 Dialog；无搜索，grid 单卡会拉满。复用 ProjectCard/Form/EmptyState。 | PL-01～PL-02 |
| 03 | **项目概览**：当前实际同时承担资料、生命周期、危险区、指标和调度；目标应是看清下一步。 | 主：编辑/截止；次：暂停/完成/归档/永久删除、调度配置、模块跳转。 | 有项目级 load/error/retry；指标多源 allSettled；1120px。复用 OverviewCard/Lifecycle/Danger/Metrics/Scheduling。 | O-01～O-05 |
| 04 | **项目设置**：管理资料、模块、生命周期、调度和危险操作；与概览共用同一实现。 | 主：编辑与生命周期；次：临时优先级、投入保障、事件、purge。 | 有 actionPending、归档确认和 PurgeProjectDialog 二次确认；问题是职责没有从概览分离。 | O-01、O-04、O-05 |
| 05 | **项目规划**：目标、路线、阶段、里程碑、任务、依赖、TaskContent。 | 主：创建结构/推进状态；次：AI 草案、关联内容、依赖、删除。 | 有各 panel loading/error 与分页；1080px 双栏折单栏。**项目路由主体被空态门禁遮住。** | P0-01、PLN-01～PLN-02 |
| 06 | **项目内容**：ProjectContent 列表、关联/新建、目标/状态/优先级、解除关联。 | 主：关联已有、新建并关联；次：行内编辑、查看全局资产、解除。 | 有 loading/error/empty 和 creating disabled；900px 添加区折单栏；手写一套简化 ProjectLink 逻辑。 | P0-02、P0-03、PC-01～PC-04 |
| 07 | **全局知识库**：共享内容树、正文、标签、关系、项目复用。 | 主：搜索/选择/新建/编辑；次：归档/purge、标签/关系/项目关联。 | 有分页、选中高亮和局部 loading；未选时仍保留 400px+1fr 双栏；1080px 折单栏。 | KB-01～KB-03 |
| 08 | **今日计划**：用户级 DailyGoal、单日 ScheduledActivity、建议与状态。 | 主：添加计划、保存目标；次：编辑、完成/跳过/取消、删除。 | 有 loading/error/empty、表单保存 disabled；`Promise.all` 强耦合；1000px 单列，date-bar 不换行。 | T-01～T-04 |
| 09 | **项目执行/项目日程**：项目周计划、项目 Session、计划—记录手动链接。 | 主：添加计划、记录学习、关联已有记录；次：状态、编辑、解除、删除。 | 有分域 error 和链接行级状态；双栏折单栏；复用 ActivityList/Form 与 SessionList/Detail/Form。 | E-01～E-04 |
| 10 | **全局学习记录**：全部 LearningSession、计时/补录、证据与项目/内容/任务关联。 | 主：记录一次学习、开始/暂停/结束计时；次：筛选、详情、关联、软删。 | 有分页、筛选、详情与多个编辑器；计时仅内存；1080px 折单栏。 | S-01～S-07 |
| 11 | **项目掌握**：ProjectContent 清单、自评、系统/AI 建议、确认/拒绝、历史与证据。 | 主：保存自评；次：生成建议、确认/拒绝。 | 有 submitting disabled、历史 loading、空态；960px 双栏折单栏；复用 LevelBadge/AssessmentHistory。 | M-01～M-04 |
| 12 | **个人总体掌握**：跨项目派生快照与历史，手动触发 Backend 重算。 | 主：执行总体评估；次：选择内容、看快照/历史。 | 有 loading/error/empty 和 evaluating disabled；820px 折单栏；详情无请求代际。 | OM-01～OM-02 |
| 13 | **复习中心/项目复习**：队列、反馈、调度状态、策略、共享、改期。 | 主：提交复习；次：新建、暂停/恢复/归档/延期、分享。 | 有 loading/error、反馈 disabled 和选择占位；固定前 100；960px 折单栏。 | P0-04、P0-05、R-01～R-04 |
| 14 | **题库**：全局共享题目的 CRUD、筛选、版本、审核、AI 候选。 | 主：新建/编辑/审核；次：AI 生成、归档、筛选。 | 有 loading/error/empty、AI 生成 disabled；固定前 50；900px 折单栏。 | Q-01～Q-03 |
| 15 | **题组**：创建 manual 有序题组、查看、删除。 | 主：选择题并创建；次：查看、删除、刷新。 | 有 loading/error/empty、创建 disabled；固定前 100；860px 折单栏。 | QS-01～QS-03 |
| 16 | **练习与错题**：六模式配置、作答、自评、交卷/放弃、结果、历史、错题状态。 | 主：开始练习、提交答案、交卷；次：题号导航、自评、错题状态。 | 有 loading/finishing disabled、错误提示；进行中数据仅页面内存；WrongQuestionPanel 无窄屏 media query。 | P0-06、PR-01～PR-06 |
| 17 | **成果/项目成果**：成果 CRUD、筛选、链接、技能点、附件。 | 主：新建/编辑；次：关联技能点、上传/下载/删除附件、删除成果。 | 有 loading/error/empty、表单/上传 disabled；固定前 50；900px 折单栏。 | A-01～A-03 |
| 18 | **项目分析**：当前复用完整 ReportsView；目标应仅是当前项目投入/任务/阶段/内容。 | 主：日期/粒度、项目选择；无 drilldown。 | 各 panel 有 loading，但共享 error；项目路由仍加载全局/生活 panel；1240px。 | REP-01～REP-06 |
| 19 | **全局报告**：个人总览、项目、内容、复习、计划、生活六类只读报表。 | 主：区间/粒度/项目筛选；次：无。 | 有多 panel loading 和部分空态；多个图仍无条件绘制；900px 双栏折单栏。 | REP-02～REP-06 |
| 20 | **生活记录**：可选的睡眠/运动/饮食/体重、导入、AI 授权。 | 主：新建/编辑；次：导入、删除、授权/撤销、日期筛选。 | 有 loading/error/empty、删除确认、导入状态；固定前 50；toolbar 可换行。 | L-01～L-02 |
| 21 | **AI 分析**：五类只读分析、时间/项目范围、状态和结果。 | 主：开始分析；次：重新检测、手动去记录。 | 有 running disabled、服务降级、结果来源/时间；旧结果与新筛选可并存；空卡 min-height 320px。 | AI-01～AI-05 |
| 22 | **提案中心**：生成计划建议、状态/项目筛选、接受/拒绝。 | 主：生成建议、接受；次：拒绝、筛选。 | 有 loading/error/empty、generating/busyId disabled；固定前 50；无卡片级冲突状态。 | PP-01～PP-05 |
| 23 | **全局设置**：资料、密码、JSON 导出、永久注销。 | 主：保存资料/改密；次：导出、注销。 | 各操作有 pending；注销有密码+完整邮箱；资料失败无重试；880px 表单页。 | SET-01～SET-02；AI 设置冲突见 AI-02 |

---

## 4. 逐页问题表与实现证据

### 4.1 首页 Dashboard

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| D-01 | P1 | **未设目标仍显示 `0 / 0 分钟`，且超额完成被封顶。** `DashboardView.vue:66-76` 将缺目标归为 0，`Math.min(100, ...)` 截断；`:458-466` 始终渲染该比值。`DailyGoalPanel.vue:59-69` 又允许显式 0。 | 未配置、显式 0、真实 0 无法区分；每日目标是目标而非硬上限。 |
| D-02 | P1 | **“项目达成率”实为生命周期完成占比。** `DashboardView.vue:127-135,523-530` 公式为 completed / 非 archived；项目仅取前 100（`:367-375`）。 | 不是学习目标达成，也不是单项目进度或掌握度。应改名/移除并明确分母。 |
| D-03 | P1 | **项目“投入 %”只是相对最大项目归一化。** `DashboardView.vue:159-173,760-768` 使用 `minutes / 最大项目 minutes`；Backend `report/queries.rs:90-107` 只给 Top 5。 | 不是项目进度；无记录项目的“投入 0%”还会与截止信息混排。 |
| D-04 | P1 | **本周活跃天数与正式报表不同，总体掌握百分比是前端自定义。** 周活跃仅计 `minutes>0`（`DashboardView.vue:78-85`）；正式 SQL 按有记录日期去重且含 0 分钟（`report/queries.rs:23-31`）。首页又把前 100 个 overall snapshot 的平均 L0–L4 除以 4 得到 `%`（`DashboardView.vue:87-100,367-375`）。 | 同一个“活跃/掌握”在不同页面含义不同；不是 Backend 已定义的总体指标。 |
| D-05 | P1 | **请求失败会被当成真实空数据，且空数据仍画趋势。** `DashboardView.vue:397-409` 对 goal/activity/overall rejected 不加入 failures；`:208-263,599-691` 无最低数据量条件。 | 用户无法区分“没有”与“没加载到”；不符合“有数据才展示图表”。 |
| D-06 | P1 | **今日行动没有携带上下文，AI 横幅也不是 AI 结果。** `activityAction()` 仅去 `/plans`、`/reviews`、`/sessions`（`DashboardView.vue:307-315`）；`:179-197,693-722` 只用截止数/分钟拼接规则文案，却标“AI 学习助手/为你定制”。 | 不能从活动直接 Start；规则提示被误认为模型建议。 |

### 4.2 项目列表

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| PL-01 | P1 | **卡片没有真实进度、最近学习和生命周期更多菜单。** `ProjectCard.vue:65-90` 只有描述、重要程度、截止、`updated_at` 与“查看详情”；`updated_at` 可由配置修改产生，不等于最近学习。 | 不满足项目列表的“识别状态并进入下一步”；管理能力只能进详情后再找。 |
| PL-02 | P2 | **缺搜索，单项目会被拉成整宽；筛选重置和错误空态不完整。** `ProjectsView.vue:56-78` 只有状态/归档；`:340-344` 为 `auto-fill,minmax(330px,1fr)`；`clearFilter` 只清 status（`:21-23`），首次失败仍可进入 EmptyState（`:80-100`）。 | 单卡布局与筛选反馈不稳定；是否“巨型空白”需视口实测，不把拉宽误报成窄卡。 |

### 4.3 项目概览与项目设置

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| O-01 | P1 | **概览与设置完全同构，管理配置混入概览。** 两路由都指向 `ProjectDetailView.vue`（`router/index.ts:38-43,92-97`）；页面同时渲染 Lifecycle、Danger（`ProjectDetailView.vue:196-209`）和 Scheduling（`:243`），后者包含临时标记、投入保障与事件（`ProjectSchedulingPanel.vue:75-111`）。 | 直接违反“概览只负责状态/近期/下一步”；设置也没有独立信息层级。 |
| O-02 | P1 | **概览没有当前阶段、下一任务、今日项目计划或 Start/Schedule 主操作。** `ProjectDetailView.vue:196-243` 只有资料、指标和四个链接；`ProjectWorkspaceHeader.vue:37-64` 也只有“项目设置”，没有 IA 的快速操作。 | 用户仍无法在进入项目后 10 秒内知道下一步。 |
| O-03 | P1 | **概览任务完成率把 cancelled 计入分母。** `ProjectOverviewMetrics.vue:56-63` 将 cancelled 加入 taskTotal；IA `03-项目工作空间设计.md:302-310` 要求排除 cancelled。 | 读数与 IA 公式不一致；不能把该数字当综合完成率或掌握度。 |
| O-04 | P1 | **概览日期与部分失败口径不稳定。** `ProjectOverviewMetrics.vue:26-35` 用 UTC `toISOString` 生成日期，而 Dashboard 用浏览器本地日、报表用 Asia/Shanghai；`:32-53,94-121` 多请求失败只显示首个 error，多个未知值仍以 0 渲染；“待复习”实际是未来 24h+已到期（`:69-74`）。 | 跨午夜和局部失败时容易误解；窗口名称也不精确。 |
| O-05 | P2 | **“学习活动”和“学习计划”是重复目标且产生重复 key。** `ProjectDetailView.vue:54-70` 两项均去 `/execution`，`:221-226` 又以 `entry.to` 为 key。 | 当前导航存在确定的重复入口，不是仅凭截图猜测。 |

### 4.4 项目规划

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| P0-01 | P0 | **项目工作空间内规划主体被永久空态门禁遮住。** `RoadmapsView.vue:134-140` 项目分支只 `store.setProject()` 后 return，本地 `projects` 始终 `[]`；`:212-239` 又以 `projects.length===0` 显示“没有进行中的项目”并用 `v-else` 排除规划主体。 | 静态可确定的核心阻断；AI 路线按钮却仍可能可用，页面状态自相矛盾。 |
| PLN-01 | P1 | **任务不能安排到今日/开始学习，也没有未安排任务视图。** `TaskPanel.vue:116-137,174-199` 只有状态筛选、关联内容、依赖、编辑、删除；`stores/planning.ts:187-205` 只按 status 查询。 | Task → Schedule → Start 主链路断开。TaskContent 已通过 `TaskContentsDialog` 存在，不能误报为缺失。 |
| PLN-02 | P2 | **任务/阶段详情分裂，写操作缺统一 pending/代际。** 基本字段、TaskContent、依赖分别在 `TaskFormDialog.vue:125-255`、`TaskContentsDialog.vue:173-276`、`TaskDependencyDialog.vue:104-170`；`stores/planning.ts:287-300` 的统一 run 无操作 pending。 | 已有能力被拆成多次寻找；慢网下缺明确保存状态。 |

### 4.5 项目内容

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| P0-02 | P0 | **关联/新建均把未设目标写成 L0。** `ProjectContentsView.vue:77-82,100-109` 固定 `target_mastery_level:0`；正确注释见 `api/contents.ts:158-164` 和 `ProjectLinkPanel.vue:21-24`；Backend `mastery/rules.rs:281-327` 在有目标时以 `recognized>=target` 判定 achieved。 | 会写错项目目标事实，并使任何 L0–L4 认定满足目标。既有数据是否受影响需另行审计，不应静默批量改写。 |
| P0-03 | P0 | **同型项目路由切换可形成“头部 B、列表 A、写入混用”。** Layout `<RouterView/>` 无 key（`ProjectWorkspaceLayout.vue:30-38`）；本页只在 `onMounted` load（`ProjectContentsView.vue:51-68`），而 projectId computed 会随路由变。旧 links 的 update/detach 仍按旧 id，新增关联却使用新 projectId。 | 静态路径可推出项目作用域混乱；A→B、前进/后退需运行时补验。不是跨用户越权，但可能写错同一用户的项目。 |
| PC-01 | P1 | **新建成功、关联失败时没有可恢复状态。** `ProjectContentsView.vue:91-117` 顺序执行 createContent/attachContent，第二步失败后未保留 created id；重试会再次创建。 | 全局资产已创建却表现为整体失败，可能重复创建同标题内容。 |
| PC-02 | P1 | **项目上下文信息、筛选和执行入口不足。** 本页只加载内容资产与 ProjectContent（`ProjectContentsView.vue:51-60`），模板 `:166-263` 无当前认定、关联任务、最近学习、复习状态、自动复习、类型/状态筛选或 Start。 | 不满足 Hybrid 项目内容视图；不是缺少 ProjectContent 模型。 |
| PC-03 | P1 | **目标无法清除，achieved 控件与全局实现漂移。** `ProjectContentsView.vue:222-253` 的“未设置”被 disabled，change 直接 `Number(value)`；状态 options 无 achieved。正确对照在 `ProjectLinkPanel.vue:80-85,129-161`。 | null 与 L0 再次混淆；已达成内容回显/禁用不一致。 |
| PC-04 | P2 | **固定首 100 条并混淆错误/空态/归档。** `ProjectContentsView.vue:55-60` 两请求均 page_size=100；`:149-151` 找不到标题统一称“内容已归档”；`:200-208` 数量用 links.length，失败后也可显示真实空白文案。 | 超阈值后资产不可达，标题和计数可能误导；需分页/加载更多及独立错误状态。 |

### 4.6 全局知识库

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| KB-01 | P1 | **“在全部内容中搜索”与实际查询不符。** 空态承诺见 `ContentTreePanel.vue:102-106`；`stores/contents.ts:77-87,161-165` 搜索仍保留 parent_id/root_only。 | 用户在子层级搜索会漏掉其他层级结果。 |
| KB-02 | P1 | **共享资产编辑与解除关联的保护不一致。** `ContentFormDialog.vue:123-205` 编辑正文没有多项目影响提示；`ProjectLinkPanel.vue:111-127` 解除关联直接执行，而项目内容页 `ProjectContentsView.vue:130-140` 有确认。 | 全局正文可能影响多个项目；同一业务动作在两个入口风险等级不同。 |
| KB-03 | P2 | **未选内容仍保留双栏占位，URL 状态也不完整。** `ContentsView.vue:77-90,227-249` 始终挂载右栏；`ContentDetailPanel.vue:54-58,145-153` 显示 48px padding 占位；`ContentsView.vue:34-40` 仅挂载时读取 q，搜索/选中不写 URL。 | 是结构性留白证据，但没有固定“巨型高度”；刷新/分享不能恢复相同选中态。 |

### 4.7 今日计划

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| T-01 | P1 | **只有目标、建议和计划 CRUD，没有执行中心的关键队列。** `PlansView.vue:57-69,138-172` 不加载待安排任务/到期复习/实际链接；`ActivityListPanel.vue:20-25,72-99` 只有 edit/status/delete，无 Start。 | 不能回答“待安排什么、从哪里开始、是否已有真实学习”。已有日程列表不能误报为完全无日程。 |
| T-02 | P1 | **非核心建议失败会阻断目标与日程。** `PlansView.vue:57-73` 将 goal/activities/suggestions 放进一个 `Promise.all`，任一失败都不赋新值；组件又会把空数组/null 显示为真空态。 | 局部服务问题被放大成主流程失败，并混淆错误与空数据。 |
| T-03 | P2 | **已安排分钟与冲突信息只在部分路径可见。** `PlansView.vue:138-160` 仅 over_budget 时展示 scheduled_minutes；`ActivityFormDialog.vue:280-283` 只有“允许冲突”，提交后才依赖后端报错。 | 用户无法事前比较目标/负荷或定位冲突对象。 |
| T-04 | P2 | **时区转换与窄屏 date-bar 不一致。** `ActivityFormDialog.vue:80-84` 用浏览器本地时区回显，`schedule-rules.ts:85-90` 提交却固定 `+08:00`；`PlansView.vue:228-248` date-bar 不换行且无 media query。 | 非 UTC+8 环境可能偏移；手机溢出待实测。 |

### 4.8 项目执行 / 项目日程

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| E-01 | P1 | **不能从计划/任务/内容直接 Start，项目内也无计时器与完整保存后流程。** 计划行只 CRUD/status（`ProjectExecutionView.vue:291-301`）；SessionForm 仅收 projectId（`:386-392`）；SessionTimerPanel、EvidencePanel、三个关联编辑器只在全局 `SessionsView.vue:84-107`。 | 不会自动带 ScheduledActivity、Task、ProjectContent、活动类型/计划分钟；保存后也不能直接补证据或链接当前计划。 |
| E-02 | P1 | **共享 SessionList/store 没有固定项目作用域。** `SessionListPanel.vue:69-79` 项目筛选始终可改；项目页直接复用（`ProjectExecutionView.vue:362-365`）；全局 `SessionsView.vue:59-66` 无 projectId 时只 load，不清 projectFilter/selected。 | 项目 A 页可显示 B，回全局后也可能仍只看 A；不是两套数据，而是同一 store 的范围泄漏。 |
| E-03 | P2 | **每条计划额外请求链接，候选又只有最近 30 条。** `ProjectExecutionView.vue:98-128` 对每项调用 fetchActivitySessions；`:130-149` 固定 page_size=30，无搜索/更多。 | N+1 延长整体 plansLoading；较旧真实记录无法关联。 |
| E-04 | P1 | **软删 Session 仍可能在计划链接区显示为普通记录。** `backend/src/modules/schedule/link_service.rs:22-34` 列表不过滤 `deleted_at`，DTO 也无 deleted 状态；项目页 `ProjectExecutionView.vue:239-250,313-331` 仍按普通标题/时长展示。 | 保留历史链接符合 ADR-010，但 UI 未说明“已删除历史链接”，容易误认为有效学习事实。 |

### 4.9 全局学习记录与计时器

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| S-01 | P1 | **“记录这次”在真正保存前就 reset，未明确“尚未保存”。** `SessionTimerPanel.vue:38-48` 先 emit 再 reset；`SessionsView.vue:36-41` 只是打开表单；`SessionFormDialog.vue:104-114` 无计时草稿未保存提示。 | 取消或保存失败后无法继续原计时，用户可能误以为已形成 LearningSession。 |
| S-02 | P1 | **无刷新恢复、离页提醒、多标签协调或离线草稿。** `stores/sessions.ts:85-91,388-429` 全是 ref；`SessionTimerPanel.vue:93-95` 明示刷新丢失；前端检索无 beforeunload/onBeforeRouteLeave/sessionStorage 计时恢复。 | 硬刷新丢失；SPA 离开 store 可保留但后台继续计时；多标签彼此独立，跨设备无同步。 |
| S-03 | P1 | **计时载荷同时存在短计时矛盾和来源失真。** `stores/sessions.ts:417-429` 用 `Math.max(1,floor(...))`；表单 `session-forms.ts:100-127` 又禁止上报大于区间，故不足一分钟会被拒绝。`api/sessions.ts:88-104` 支持 created_source，但 `session-forms.ts:130-188` 从不提交，后端缺省为 user。 | 不是“成功伪造 1 分钟”，而是自己的校验会拒绝；计时器记录还会显示为手动来源。 |
| S-04 | P1 | **SessionForm 无 submitting/in-flight guard，网络错误不在 Dialog 内。** `SessionFormDialog.vue:69-101,208-218` 无提交 disabled；store 错误在页面外层（`SessionsView.vue:82`），Dialog 只显示 localError。 | 连续点击可发多个 POST；响应未知时没有“已保存/未保存/结果未知”分态。是否产生重复行需运行时验证。 |
| S-05 | P1 | **0 分钟和筛选空态没有准确语义。** `SessionListPanel.vue:97-121` 只原样显示 `0 分钟`，任何空数组都称“还没有学习活动”；`stores/sessions.ts:360-366` 能显示“未归属项目”是已有正确点。 | 相同起止/真实零时长不被解释为错误数据，但也不给“无有效时长/可补充”的含义；筛选为空被误述为从未记录。 |
| S-06 | P1 | **结束日期筛选漏掉最后一秒内的时间戳。** store 注释称 `[from,to)`，却构造 `T23:59:59`（`stores/sessions.ts:65-68,95-103`）；Backend 实际 `started_at < to`（`learning_session/service.rs:41-53`）。 | 应使用次日本地日 00:00 的半开边界；具体命中记录需数据验证。 |
| S-07 | P2 | **证据物理删除无确认，保存也缺 pending。** `EvidencePanel.vue:29-47,119-121,150` 直接 delete/add；ADR-010 `:80-92` 明确证据物理删除。 | 与 Session 软删不同，误操作不可通过现有恢复语义找回。 |

### 4.10 项目掌握与个人总体掌握

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| M-01 | P1 | **直达项目 B 会先加载第一个 active 项目，且无路由 watch。** `MasteryView.vue:37-43` 先 loadProjects 再 selectProject；store `mastery.ts:59-66` 会自动选 data.items[0] 并等待其 rows。 | 违背 ADR-032“不默认第一个项目”；慢网错项目可见时长与 A→B 表现待验。 |
| M-02 | P1 | **同页同时提供系统评价按钮和“系统评价尚未启用”。** `MasteryView.vue:259-278` 可生成系统/AI 建议；`:283-287` 却写尚未启用；`api/mastery.ts:104-123` 已接真实端点。 | 明显的理解错误和过期文案，不是系统评价未实现。 |
| M-03 | P2 | **项目无内容空态不可执行，证据选项也不按项目过滤。** `MasteryView.vue:189-192` 只显示“先到学习内容页”的纯文本，没有路由链接；`stores/mastery.ts:156-164` 拉全部最近证据。 | 用户要自行寻找项目内容入口；还可选择语义上不属于当前项目的证据。 |
| M-04 | P2 | **当前认定投影只取前 100 条评价。** `stores/mastery.ts:90-120` 固定拉取并在前端分组，无后续页。 | 某内容只有较早评价时可能显示“暂无认定”；这是展示完整性问题，不是前端重写掌握算法。 |
| OM-01 | P1 | **总体掌握详情无代际/清空，失败或快速切换可保留旧内容详情。** `OverallMasteryView.vue:35-45,93-95` 直接覆盖，无 loading generation；模板 `:167-214` 继续渲染旧 detail。初始 loadAll 与 watch 还会重复请求（`:62-65,93-95`）。 | 下拉已是 B 时右侧可能仍是 A；实际乱序覆盖需慢网验证。 |
| OM-02 | P2 | **空态无真实跳转，列表/选择器只有首 100。** `OverallMasteryView.vue:53-65,115-144` 固定 page_size=100，无分页；可对所有内容发起评估，包括无项目认定者。 | 新账号下一步不够可执行；可能把可预知的无依据评估推迟为请求失败。 |

### 4.11 复习中心与项目复习

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| P0-04 | P0 | **前端/DTO 接收 project_id 和 content_type，Backend 查询完全未消费。** `ReviewView.vue:24-25,41-44`、`stores/review.ts:55-65` 发送 project_id；`backend/src/modules/review/dto.rs:127-137` 接收；但 `review/service.rs:42-96` 的 list/count 仅构造 owner/due/status 条件。 | 项目复习会混入全部项目；`ProjectOverviewMetrics.vue:33-47,69-73` 的复习指标也复用该错误结果。需两项目数据测试，不是单项目可验出的口径。 |
| P0-05 | P0 | **项目复习页的“新建复习项”实际创建个人级复习。** `ReviewView.vue:152-156` 未传项目；`ReviewToolsPanel.vue:154-166,247-261` 只提交 content_id；Backend `review/service.rs:127-152` 明确仅 content_id 会走 PersonalContent。 | 写入的事实作用域与当前项目页面不符；项目创建应走当前 ProjectContent 的 project_content_id。 |
| R-01 | P1 | **空态承诺不真实的自动创建，且缺未来/项目维度与下一步。** `ReviewView.vue:187-190` 称“完成学习后自动创建”，全 Backend 仅 `review/service.rs:185` 有显式 INSERT；页面只有 all/today/overdue（`:39,162-177`），API 虽有 upcoming；列表无项目名/项目筛选/项目内容链接。 | 不是没有“选择复习项”占位（`:364-365` 有），而是空态原因、真实产生方式和行动入口不完整。 |
| R-02 | P1 | **复习策略显示保存成功，但实际调度不读取它。** `ReviewToolsPanel.vue:177-188,284-321` 可保存 enabled/algorithm_type；Backend 创建固定 `scheduler::initial_state/ALGORITHM_VERSION`，提交固定 `scheduler::next`（`review/service.rs:181-200,252-280`）。 | 形成“看似生效的配置”；应改为只读真实规则或由 Backend 消费，不能前端重写算法。 |
| R-03 | P1 | **复习“今天”混用 UTC 与浏览器本地日。** Backend `review/service.rs:39-59` 用 `Utc::now().date_naive()`；前端 `views/review/review-rules.ts:29-39` 用浏览器本地日；报表则固定 Asia/Shanghai（`report/queries.rs:299-317`）。 | 跨日窗口的服务端过滤和前端标签可不一致；具体场景需非 UTC 环境验证。 |
| R-04 | P2 | **固定前 100 项且无分页，部分管理按钮未统一 pending。** `stores/review.ts:55-67` 固定 page_size=100；`ReviewView.vue:181-190` 显示数组长度；`:253-300` 暂停/恢复/归档/延期未统一 disabled，归档无确认。 | 超阈值数据不可达，慢网重复操作反馈不清楚。 |

### 4.12 题库

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| Q-01 | P1 | **“练习人次/正确率”把预置未作答题也计入。** `backend/src/modules/question/service.rs:114-120,719-726` 对 completed session 的 `practice_answers` 直接 COUNT(*)，无 answered_at/approved 过滤；`practice/service.rs:146-158` 开始时就为全部题插入空 answer 行。前端在 `QuestionDetailPanel.vue:194-205` 展示为练习人次/答对/正确率。 | 读数会高估尝试次数并稀释正确率；与 ADR-013 的 approved 统计口径不一致。M06 另有 approved 过滤，不能推断掌握度也已被污染。 |
| Q-02 | P2 | **固定首 50 且无分页；空题库、筛选空与导入路径未区分。** `QuestionsView.vue:49-67` 固定 page_size=50；`QuestionListPanel.vue:25-38` 同一空文案；页面有新建/AI，但无导入入口。 | 超阈值不可达；新账号和筛选无结果的下一步不同。AI 可用性也未在生成前展示。 |
| Q-03 | P3 | **页面仍称只维护“客观题”。** `QuestionsView.vue:140-144`、`QuestionListPanel.vue:35-38`；`QuestionFormDialog.vue:185-200` 已支持九类题型。 | 过期文案，不代表九类题型未实现。 |

### 4.13 题组

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| QS-01 | P1 | **项目题组、编辑/重排和从题组 Start 未接入 UI。** `QuestionSetsView.vue:32-81,129-188` 只读取全部、创建通用题组、查看、删除；`api/question.ts:253-305` 已有 project_id/update/replaceItems。 | 当前 API 能力没有完整产品路径；项目练习只能另处选择题组。 |
| QS-02 | P1 | **未审核题可经题组/限时进入非 custom 练习。** 题组选择器 `QuestionSetsView.vue:37-40,146-157` 不显示/过滤审核态；`practice/selector.rs:196-217` 的 pick_set 只排除归档；`:128-145` question_set 与基于题组的 timed 均走该路径。 | UX 指令称未审核 AI 题不能进入“正式练习”；需明确题组/限时是否均属正式。M06 仍只认 approved，不能扩大为掌握统计污染。 |
| QS-03 | P2 | **固定首 100，空态无链接，删除无行级 pending。** `QuestionSetsView.vue:32-47` 固定两列表；`:141-167` “请先到题库”只是文本；`:91-105` 删除时没有 deleting 状态。 | 超阈值不可达，空态和慢网反馈不完整。 |

### 4.14 练习与错题

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| P0-06 | P0 | **项目内错题读取全部项目，并可从当前项目页修改其他项目状态。** `PracticeView.vue:24-26,142` 只传 refreshKey；`WrongQuestionPanel.vue:21-42` 不传 project_id，且可标记 mastered/ignored/active；列表 `:71-110` 不显示项目名。Backend/API 已支持项目过滤。 | 同一 owner 下可写错项目错题状态；不是跨用户越权。 |
| PR-01 | P1 | **项目练习只“预设”而不锁定项目，历史/错题/内容/题组保持全局。** `PracticeSetup.vue:38-43,57-91,177-198` 可清空/改选项目并加载全部选项；`PracticeView.vue:38-45` 历史不传项目。 | 可在项目 A 启动无项目或 B 的练习；其他项目题组最终由 Backend 422 拒绝，不能称为静默错写题组。 |
| PR-02 | P1 | **进行中练习无恢复入口，切题还会丢未提交答案。** `PracticeView.vue:28-45,69-80` 初始总为 setup，历史统一打开 result；`PracticeRunner.vue:123-146,238-242` 只有成功提交才保存草稿，goTo 不保存当前草稿。 | Backend in_progress 事实仍在，但前端无法 resume；用户已输入内容可丢失。 |
| PR-03 | P1 | **限时自动交卷把任意异常都转入放弃，典型超时 fallback 又必然冲突。** `PracticeRunner.vue:87-108` catch 不分类；Backend `practice/service.rs:369-379` 超时先置 abandoned 再 409，而 abandon 仅接受 in_progress（`:792-814`）。 | 网络/验证异常可能触发不应有的放弃；典型超时会再次 409 并卡在运行页。最终路径需故障注入/真实限时复核。 |
| PR-04 | P1 | **主观题被显示为“未作答”，正确率分母混入主观题和未作答题。** `PracticeResult.vue:14-18` 用 correct_count/total_questions；`:63-70` 将所有 is_correct=null 称未作答。ADR-023 `:22-34` 明确主观题即使自评也 is_correct=NULL 且不增加 correct_count。 | 混合试卷的反馈和“正确率”含义错误；应区分客观正确率、主观自评和真实 answered_at。 |
| PR-05 | P2 | **空题库时默认练习仍允许提交，缺前置引导。** `PracticeSetup.vue:144-228` 只有 custom 模式显示空题库提示；random 等仍有“开始练习”，无新建/AI/题库链接。 | 通常要等 Backend“没有可练习题目”后才知道下一步。 |
| PR-06 | P3 | **限时模式文案称支持自选题，但 UI 强制题组。** `views/practice/practice-rules.ts:9-10`；`PracticeSetup.vue:116-123,214-221`；Backend `practice/service.rs:51-65` 实际支持 question_ids。 | 前端能力未接通，不是后端契约缺失。 |

### 4.15 成果与项目成果

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| A-01 | P1 | **项目新建不带当前项目，“重置”还会清掉隐藏过滤。** `ArtifactsView.vue:199-204` 未给 Dialog preset；`ArtifactFormDialog.vue:58-66` 新建固定 projectId=""。`ArtifactsView.vue:133-138` clearFilters 清 projectFilter，而项目 select 在 `:156-162` 被隐藏。 | 可在项目 A 误建到 B，保存后又因 A 过滤“消失”；重置后页面显示全部项目。 |
| A-02 | P2 | **技能点关系已有，任务直接关系仍是领域缺口；列表也缺项目名。** `api/artifact.ts:41-50,78-84` 无 task 字段；`ArtifactContentsDialog.vue:76-95` 已实现技能点；`ArtifactListPanel.vue:33-49` 不展示项目名。 | 不应笼统说“成果无技能关系”，也不应未经 ADR 直接加 task 字段；全局列表难识别归属。 |
| A-03 | P3 | **附件已实现的页面仍写“将在存储层就绪后开放”。** 文案在 `ArtifactsView.vue:146-150`、`ArtifactFormDialog.vue:138-142`；真实上传/下载/删除在 `ArtifactAttachments.vue:40-115,118-153`。 | 过期文案误导能力判断，不是附件未实现。 |

### 4.16 项目分析与全局报告

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| REP-01 | P1 | **项目分析混入全局总览、全体复习/计划和个人生活，且可改选其他项目。** `ReportsView.vue:52-61,226-247` 无条件加载/渲染全部 panel；`ProjectPanel.vue:41-50` 与 `ContentPanel.vue:39-48` 可清空或选别的项目且不更新 URL。 | 项目 A 头部可与项目 B 数据同屏；生活数据不应进入项目分析。全局报告需要这些 panel，项目路由不需要。 |
| REP-02 | P1 | **同一路由 A→B 不刷新，区间刷新还漏 ContentPanel。** `ReportsView.vue:33-36` 将 routeProjectId 固定为 setup 常量，无 route watch；`applyRange()` `:142-147` 只 reloadProject，不 reloadContent。内容接口本身是最新快照，无区间参数，但范围切换后的状态应明示。 | 头部与数据可分属不同项目；区间与快照的语义不清。 |
| REP-03 | P1 | **加载失败被渲染成“未选择项目”，共享 error 相互覆盖。** `ReportsView.vue:101-123` 失败把 projectData/contentData=null；两个 panel 分别显示“选择项目查看…”（`ProjectPanel.vue:53-55`、`ContentPanel.vue:51-53`）；所有 loader 共写一个 error。 | 未选择、空数据、网络/权限错误混淆；无法定位失败面板或局部重试。 |
| REP-04 | P1 | **计划负偏差被格式化为 0，无计划完成率也显示 0%。** `PlanAnalysisPanel.vue:45-59` 调用 `formatMinutes`；`report-rules.ts:11-24` 将所有 minutes<=0 归为 0。Backend `report/service.rs:303-307` 在 planned_count=0 时返回 0.0（ADR-018 允许），前端未分态。 | 直接掩盖“实际少于计划”；0% 与“暂无计划”不可区分。 |
| REP-05 | P2 | **空数据仍绘制固定高度图，粒度/长区间标签不适配。** `DashboardPanel.vue:51-65,149-185`、`ProjectPanel.vue:78-92,228-264`、`ReviewLoadPanel.vue:67-81,176-212` 无数据充分性判断；周/月下标题仍写“每日”，`formatShortDate` 永远 M/D。365 天标签无抽稀/横滚。 | 数据不足时形成空图；实际拥挤/空白观感需视口实测。PlanAnalysisPanel `:76` 是已有空图判断范例。 |
| REP-06 | P2 | **指标不可下钻，任务/阶段当前快照与区间数据混排。** `DashboardPanel.vue:67-76` 活跃项目不可点击；ProjectPanel 任务/阶段无项目链接；Backend `report/queries.rs:385-415` 的 task/stage 查询不带时间区间。 | 用户不能从指标回项目页面，也可能误认任务/阶段也按区间过滤。 |

### 4.17 生活记录

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| L-01 | P2 | **固定首 50 条无分页，空态无可执行入口。** `LifeView.vue:43-60` 固定 page_size=50；`LifeRecordList.vue:29,34-37,98-107` 显示 total 但只内滚当前 items；空态新建/导入按钮在其他区域。 | 旧记录不可达；空态没有就地行动。 |
| L-02 | P2 | **录入/回显用浏览器时区，统计用 Asia/Shanghai。** `life-rules.ts:225-264` 用 Date/toLocaleString/浏览器本地日期；Backend 报表按 ADR-015 固定上海时区。 | 非 UTC+8 环境可能差一天；具体记录归属需跨时区验证。生活记录独立、可选且不影响学习的主文案是正确的（`LifeView.vue:101-107`）。 |

### 4.18 AI 分析

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| AI-01 | P1 | **环境变量名通过状态和错误两条路径进入 UI。** `AiAnalysisView.vue:46-60` 原样显示 status.reason；Backend `ai_task/service.rs:107-136` 的 reason 包含 `LLM_BASE_URL/LLM_API_KEY/LLM_MODEL`。分析错误也经 `stores/ai.ts:129-132` 原样展示，上游 `ai-service/app/llm/client.py:59` 含同名字符串。 | 违反产品化表达要求。暴露的是变量名，不是密钥值，因此不列 P0 安全泄露。 |
| AI-02 | P1 | **项目 AI 上下文入口与设置去向均未闭环。** `AiAnalysisView.vue` 不读取 route query；`stores/ai.ts:60` 默认全局；router legacyRedirect 不处理 `/ai?project=`；不可用 banner 无链接。`SettingsView.vue:167-270` 只有资料/密码/导出/注销。 | 与 IA 的 `/ai?project=ID` 不一致。但“让用户在前端配置密钥”与安全约束冲突，应先裁决为部署指引或真实服务端配置能力。 |
| AI-03 | P1 | **旧结果不随分析范围变化失效，结果区也不显示项目名称。** `stores/ai.ts:100-110` 的 setter 不清 result，period/project/focus 直接 v-model；`AnalysisResultPanel.vue:20-28,43-62` 只显示 period/type，未展示项目身份。 | 用户可能把旧结论误认成新筛选范围；运行期间旧结果也没有“正在更新”标识。 |
| AI-04 | P2 | **结果无适用时转 Proposal 的入口，失败类型也不分。** `AnalysisResultPanel.vue:106-138` 只引导手动复制到学习活动；`stores/ai.ts:68-83,112-137` 主要依赖 available+reason+统一 error。 | 分析与 Proposal 流程断开；未配置/离线/超时/输出校验失败的恢复策略不清楚。并非所有分析都天然可转 Proposal，应按类型提供。 |
| AI-05 | P2 | **空结果使用固定 320px 大卡，重复分析仍原样显示旧结果。** `AiAnalysisView.vue:135-151,434-473`；store 仅成功时替换 result（`stores/ai.ts:121-135`）。 | 是明确的大空白代码证据；新账号仍有引导文案，不能称为完全空页面。 |

### 4.19 提案中心

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| PP-01 | P1 | **卡片缺项目名、AI Task 来源和可理解影响范围，直接暴露 UUID。** `ProposalsView.vue:42-49` 已加载项目却未映射到卡片；`proposal-rules.ts:57-75` 输出活动/项目 ID；`api/proposals.ts:34-46` 也无项目名/AI Task 展示字段。 | 用户无法判断建议属于哪里、修改什么。全局项目筛选已经存在（`ProposalsView.vue:145-165`），不能误报为“没有项目过滤”。 |
| PP-02 | P1 | **状态筛选缺 accepted/expired，冲突/目标变化无卡片级状态或重验。** `proposal-rules.ts:16-28` 只有 pending/applied/rejected；`ProposalsView.vue:188-212` 只有接受/拒绝，错误统一在顶部。 | 待处理会混入已过期项；指令的“已接受”与当前 applied 持久态需要统一语义，不能只加 option 伪装。 |
| PP-03 | P2 | **生成建议忽略当前项目筛选。** `ProposalsView.vue:70-86` 只传 period_days；`api/proposals.ts:60-63` 的 ProposeRequest 已支持 project_id。 | 在某项目筛选下点击仍生成全局建议，范围易误解。 |
| PP-04 | P2 | **空态不区分筛选，固定首 50 且无分页。** `ProposalsView.vue:51-68,167-170` 失败/筛选空均可能显示“暂无提案”；page_size=50。 | 从未有提案与当前筛选无结果被混为一谈，旧提案不可达。 |
| PP-05 | P3 | **接受/拒绝使用 window.confirm，其他卡片可并发操作。** `ProposalsView.vue:88-116,195-211`；busyId 只禁用当前卡。 | 与 ModalDialog 体系不一致；并发最终状态由 Backend 冲突规则兜底，前端反馈待验。 |

### 4.20 全局设置

| ID | 级别 | 问题与具体证据 | 用户/IA 影响 |
|---|---|---|---|
| SET-01 | P2 | **资料加载失败无重试，资料/密码/导出错误主要共享页面顶部。** `SettingsView.vue:46-58,162-164` 只挂载时加载，失败后 profile=null 使功能区消失；`:60-108,111-137` 共用 error，成功提示却在各区。 | 错误可能不在当前视口，也没有局部恢复路径。 |
| SET-02 | P3 | **导出在 click 后立即 revokeObjectURL，浏览器兼容性未验证。** `SettingsView.vue:121-132`。 | 可能影响部分浏览器下载；必须实测后才能认定失败。注销的密码+完整邮箱确认和导出 pending 是已有正确实现。 |

---

## 5. P0 / P1 / P2 / P3 清单与计数

> 本节按等级汇总第 4 节全部 ID；标题与证据不重复复制。Shell 问题 G-01～G-07 也计入总数。计数口径是“问题条目”，不是文件数或页面数。

### 5.1 P0（6）

1. **P0-01**：项目规划主体被错误空态阻断。
2. **P0-02**：项目内容默认写入目标 L0。
3. **P0-03**：同型项目路由切换可混用读写作用域。
4. **P0-04**：复习 project_id/content_type 查询未生效。
5. **P0-05**：项目内创建复习实际写成个人复习。
6. **P0-06**：项目内错题跨项目读取并可修改状态。

### 5.2 P1（54）

- Shell：G-01、G-02、G-06。
- Dashboard：D-01～D-06。
- 项目列表：PL-01。
- 概览/设置：O-01～O-04。
- 规划：PLN-01。
- 项目内容：PC-01～PC-03。
- 知识库：KB-01、KB-02。
- 今日计划：T-01、T-02。
- 项目执行：E-01、E-02、E-04。
- 学习记录：S-01～S-06。
- 掌握：M-01、M-02、OM-01。
- 复习：R-01～R-03。
- 题库/题组：Q-01、QS-01、QS-02。
- 练习：PR-01～PR-04。
- 成果：A-01。
- 报告：REP-01～REP-04。
- AI：AI-01～AI-03。
- 提案：PP-01、PP-02。

### 5.3 P2（30）

- Shell：G-03～G-05、G-07。
- 项目列表：PL-02。
- 概览/设置：O-05。
- 规划：PLN-02。
- 项目内容：PC-04。
- 知识库：KB-03。
- 今日计划：T-03、T-04。
- 项目执行：E-03。
- 学习记录：S-07。
- 掌握：M-03、M-04、OM-02。
- 复习：R-04。
- 题库/题组：Q-02、QS-03。
- 练习：PR-05。
- 成果：A-02。
- 报告：REP-05、REP-06。
- 生活：L-01、L-02。
- AI：AI-04、AI-05。
- 提案：PP-03、PP-04。
- 设置：SET-01。

### 5.4 P3（5）

- 题库：Q-03。
- 练习：PR-06。
- 成果：A-03。
- 提案：PP-05。
- 设置：SET-02。

粉色悬浮按钮真实 DOM 来源、截图账户中 0 分钟/未归属记录的真实字段属于待核对事实，不是产品缺陷，不计入上述数量。

### 5.5 合计

| 级别 | 数量 |
|---|---:|
| P0 | 6 |
| P1 | 54 |
| P2 | 30 |
| P3 | 5 |
| **合计** | **95** |

> 计数已按第 2～4 节问题表逐行复核；待核对事实和 Not Run 项不计入缺陷数量。

---

## 6. 组件、store 与逻辑复用清单

| 现有资产 | 当前复用/重复证据 | 建议动作 |
|---|---|---|
| `ModalDialog`、`StatusPill`、`LevelBadge` | Modal 已有 Teleport/Esc/滚动锁；Status/Level 职责清晰。 | **保留并补强** Modal 的 focus trap、焦点恢复、dirty/submitting close guard；LevelBadge 不泛化成所有状态。 |
| `forms.css` 的 `pf-*` | 已有表单、输入、主/次/危险按钮、spinner、disabled；Settings/AI/ProjectDetail 仍各写按钮。 | **优先复用扩展**，不引入新 UI 框架；把 focus/disabled/error 作为统一基元。 |
| PageContainer/PageHeader/Empty/Error | 各页 max-width 从 880 到 1280 不等，page-header、panel-state、error-banner 大量复制。 | UX-01 再定义按内容类型分档的 PageContainer、PageHeader、AsyncState、EmptyState；不要机械拉满或全卡片化。 |
| `useProjectContext` | 已有路由响应与请求 generation（`useProjectContext.ts:21-67`），但多数子页未消费，RouterView 也无 key。 | **作为唯一项目上下文基础**；补子页路由 watch/受控重挂载、旧请求失效和固定 scope，不再新建项目 store。 |
| Project Overview/Settings 组件 | `ProjectOverviewCard/LifecycleCard/DangerCard/SchedulingPanel/EventTimeline` 已存在，但同页堆叠。 | 设置继续复用管理组件；概览重新组合摘要、真实指标、当前阶段、下一任务、今日计划、近期 Session，不复制 CRUD。 |
| `ProjectOverviewMetrics` | 已复用 M11、ProjectContent、Session、Review、Artifact API，但有 cancelled/UTC/未知值 0 等偏差。 | **修正并复用现有只读 API**，不新增前端综合完成率，不重复写 SQL。 |
| `ProjectCard` 与 Dashboard 项目行 | Dashboard 另写 PROJECT_ICON_PATHS（`DashboardView.vue:300-305`），项目域已有 project-rules 映射。 | 提取共享展示模型/icon 映射；项目列表和首页都使用真实最近学习/投入，不共享伪进度公式。 |
| `ContentPicker/FormDialog/DetailPanel` | 知识库已有完整资产能力；项目内容页另写简化创建/关联和标题搜索跳转。 | 项目页复用 picker、只读详情和全局表单；编辑共享正文时展示实际引用项目。 |
| `ProjectLinkPanel` 与 ProjectContentsView | 前者已有 null 目标、achieved disabled、autoReview；后者漂移为 L0、不可清目标。 | 抽取 ProjectContent 字段控件/规则；项目页不必整个嵌全局 Panel，但必须共享同一语义。 |
| Planning panels + `TaskContentsDialog` | Goal/Roadmap/Stage/Task/Dependency/TaskContent 均已存在。 | **保留领域组件**，补统一任务详情、安排今日、Start、未安排过滤；不合并 Task/ScheduledActivity/Session。 |
| `ActivityListPanel/FormDialog` | Plans 与 ProjectExecution 共用同一组件和 `/scheduled-activities`。 | 增加 Start、preset、fixedProjectId、实际学习摘要、按单日/范围变化的 empty；选项按项目过滤。 |
| ScheduledActivity 操作逻辑 | Plans 与 ProjectExecution 各自维护 items/status/delete/dialog。 | 可提取以 query scope 为参数的 `useScheduledActivities`；不必建立第二套全局单例事实。 |
| `SessionFormDialog` | 全局/项目共用，但 preset 只有时间，没 submitting，无 created_source。 | 扩展 typed preset：project/task/content/activityType/plannedMinutes/activityId/source；统一保存中、Dialog 内错误和草稿清理。 |
| `SessionTimerPanel` + sessions store | 计时在 Pinia 内存，展示组件只负责 ticker；finish 立即 reset。 | 保留客户端计时；提取可恢复 `SessionDraft`，结束计时与保存记录分阶段，POST 明确成功后才清草稿。 |
| `SessionListPanel/DetailPanel` + 关联编辑器 + EvidencePanel | 全局功能完整，项目页只复用 List/Detail/Form，且项目筛选未锁定。 | 增加 fixedProjectId/showProjectFilter，项目/全局复用相同详情、关联与证据能力；路由切换清 selected。 |
| Review/Mastery | 各自 store 与 Backend 算法独立；项目“掌握与复习”却只是两个分裂路由。 | 同页 tab 组合并保留深链，继续复用各自 API；不要合并算法或 store 事实。 |
| `WrongQuestionPanel` | 全局/项目共用但 props 只有 refreshKey。 | 增加 projectId/fixed scope、归属展示与动作 pending；从项目内容进入练习时携带上下文。 |
| `PracticeSetup/Runner/Result` | 六模式、作答、自评、结果均已实现；恢复与范围缺失。 | 保留组件，补 resume、答案草稿、正确错误分类、项目锁定与客观/主观分口径。 |
| Artifact components | List/Detail/Form/Contents/Attachments 已完整存在。 | 复用 presetProjectId 模式；项目重置不清 scope；附件旧文案清理；任务关系先走领域设计。 |
| Report panels | 六个 panel 已有真实 M11 数据；summary-grid、bars、panel-state 等 CSS 和 max 计算重复。 | 按全局/项目路由选择组合；抽 ReportPanel/SummaryMetricGrid/BarSeries 与统一“数据充分性”判断，不新写统计 SQL。 |
| `stores/refresh.ts` | 已有领域版本机制，但 reports/sessions 等 invalidate 没有相应订阅。 | 核对订阅或采用路由重载，避免保留空转信号；不在 UX 阶段扩成新事件框架。 |
| 时间/分钟格式化 | schedule/session/report/ProjectOverviewMetrics 各自实现 formatMinutes；report 版把负数归零。 | 合并基础格式化但保留业务差异：0、未知、未配置、负偏差必须可分别表达；日期边界统一时区。 |

---

## 7. 指标口径问题与真实 SQL 对照

| 指标 | 当前真实口径与证据 | 审计判断/需要的 UI 表达 |
|---|---|---|
| 今日学习分钟 | Dashboard 从 30 天 daily_series 中找浏览器本地 today（`DashboardView.vue:31-42,66-75`）；SQL 按 Asia/Shanghai 的 started_at 汇总（`report/queries.rs:41-88`）。 | 时长来自真实 Session，但“今天”可能跨时区错日；需统一。 |
| 今日目标 | 缺目标与显式 target=0 都变 todayGoal=0；ratio 封顶 100。 | 分“未设置/显式 0/正常目标”；超额完成不应被隐藏。 |
| Dashboard 本周活跃天数 | 最近 7 个 series 点中 minutes>0 的数量。 | 与报表“有记录日期”不同；若保留应叫“有效时长活跃天数”，否则统一。 |
| Dashboard 项目达成率 | completed / 非 archived，最多前 100 项目。 | 只能称“项目完成占比”；不能表达项目学习目标或掌握。 |
| Dashboard 项目投入 % | 项目分钟 / Top5 中最大分钟，封顶 100。 | 相对条形不是百分比进度；建议显示真实分钟，删除 `%`。 |
| Dashboard 总体掌握 % | 前 100 个 overall snapshots 的 current_level 平均 /4。 | 前端自定义均值，不应冒充正式 MasteryAssessment 指标；不足时明确“尚未形成”。 |
| 全局报告活动次数 | `COUNT(*)`，包含 0 分钟与无项目 Session，排除软删（`report/queries.rs:23-31`）。 | 数值可正确，但 UI 必须说明包含零时长记录。 |
| 全局报告活跃天数 | started_at 的上海自然日 DISTINCT，同日多次计 1，0 分钟也计入。 | 当前更像“有学习记录天数”；ADR-010 `:150-156` 的“有效学习日”算法仍是后续事项。 |
| 活跃项目数 | DISTINCT 非空 primary_project_id，按区间有未删记录，不看项目生命周期。 | 不是“进行中项目数”；0 分钟但有主要项目也计入。 |
| 活跃项目列表 | 主要项目有记录的 Top5，按分钟降序（`queries.rs:90-107`）。 | 与全量 count 数量可不同，UI 应写“仅显示前 5”。 |
| 项目时间投入 | 仅 primary_project_id=当前项目（`queries.rs:132-155`）。 | 符合只有主要项目计时、关联项目不重复累计的规则，应继续复用。 |
| 概览规划完成率 | completed / 全部未删任务，包括 cancelled。 | 与 IA 的排除 cancelled 不一致；无任务也不能把 0% 当未知。 |
| 概览待复习 | active reviews 中 next_review_at <= 当前时刻+24h。 | 不是“今日到期”或“已逾期”；且当前受 P0-04 项目过滤失效影响。 |
| 内容已评估/薄弱 | 每个 ProjectContent 取最新评价；薄弱为最新 recognized L0–L1，未评价不算薄弱（`queries.rs:417-440`、ADR-015 D-73）。 | 与“学习次数/总体快照”不同；ContentPanel 的“最新评价”说明是正确方向。 |
| 计划完成率 | completed / scheduled+completed+skipped，排除 cancelled/proposed；无计划返回 0（`queries.rs:165-175`、`service.rs:303-307`）。 | UI 必须标“计划完成率”，说明 skipped 规则；planned_count=0 时显示“暂无计划”而非 0%。 |
| 计划实际时长 | 仅 primary_project_id 非空的 Session（`queries.rs:185-204,258-265`；ADR-018 D-89）。 | 与全局总时长包含无项目记录不同是既定规则，但同页必须解释；不是直接改 SQL 的审计结论。 |
| 计划偏差 | actual-planned，可为负；前端 formatMinutes 将负数显示为 0。 | 这是确定的展示错误，需支持 `-N 分钟`。 |
| 复习负荷 | active 且 auto_review=true、next_review_at 非空；今天起 7 天，上海日界（`queries.rs:299-383`）。 | 与 ReviewView 的 UTC/浏览器日界不同；应共享“今天”规则。 |
| 题库练习人次/正确率 | completed session 下所有预置 answer 行 COUNT(*)，无 answered_at/approved 条件。 | 会包含未作答和未审核题；先修 Backend 查询与测试，不靠改文案掩盖。 |
| 练习结果正确率 | correct_count / total_questions。 | 混合主观题/未作答时口径误导；需客观正确率、主观评分、未作答分别展示。 |
| 任务/阶段统计 | 当前快照，不带报告区间；阶段只取 active roadmap。 | UI 标明“当前快照”，不要与区间投入混称同一时间段。 |
| 生活统计 | 记录为空时 API 给 0；LifePanel 同时显示空提示和 0 卡。 | 无数据与真实 0 需分态；生活数据只进个人全局分析，不进项目。 |

### 7.1 “活动 1 次、总时长 0 分钟、活跃项目 0 个”的专项结论

若唯一记录满足 `duration_minutes=0` 且 `primary_project_id=NULL`，当前 SQL 会得到：

- `session_count=1`：包含零时长、无项目记录；
- `total_minutes=0`：零时长贡献 0；
- `active_days=1`：有记录日期即计入；
- `active_project_count=0`：未归属项目不计项目数。

因此这组数字**可以是当前既定口径下的正确结果，不能仅凭截图判定统计 Bug**。真正确定的问题是 UI 没有解释 0 分钟和未归属的影响。截图账户的真实字段查询为 **Not Run**；不得为让数字好看而删除零时长历史或伪造项目归属。

### 7.2 0 分钟与缺失起止的边界

- 当前正式 DTO 的 `started_at/ended_at/duration_minutes` 都是非空类型（`api/sessions.ts:13-23`），所以“缺失起止”的合法正式记录不在当前契约中，不能假设已经存在。
- 前端只拒绝 ended<started（`session-forms.ts:77-98`），Backend 也允许相同起止并产生 0 分钟；这类记录不应被武断标成损坏数据。
- 建议展示“0 分钟 · 无有效学习时长”并允许编辑补充；是否计入活动数/活跃日必须在报表处说明，不删除历史。

---

## 8. 核心闭环、ADR-010 与全局/项目数据专项

### 8.1 计时器与 ADR-010

ADR-010 `:41-58` 采纳“客户端本地计时 + 结束后一次提交”，明确不建 active_timers 表、不提供 start/pause/resume/stop 服务端端点。当前实现符合这一服务端边界，但体验保护不足：

| 场景 | 当前实现 | 审计建议 |
|---|---|---|
| 硬刷新 | Pinia 重建，计时和表单草稿丢失。 | 可用 sessionStorage/localStorage 保存**客户端草稿**，不违反 ADR；恢复必须由用户确认，不自动 POST。 |
| SPA 离开 | store 可保留，计时会在后台继续；无提醒。 | 增加路由离开提示/显式暂停选择；文案应写“当前标签页应用内存”，不是“本页内存”。 |
| 多标签 | 每个标签独立内存，无同步。 | 首版可按 userId+tabId+draftId 独立草稿，用 storage/BroadcastChannel 只提示冲突；不需要服务端 timer。 |
| 跨设备 | 无同步；ADR-010 `:150-156` 也列为后续。 | 明示“草稿仅保存在此浏览器”，不要承诺跨设备。 |
| 网络失败/响应未知 | 表单可保留，但错误在 Dialog 外；无草稿持久化和结果未知状态。 | 明确“未提交/提交中/已保存/结果未知”；只有确认 POST 成功后清草稿，未知时保留并先查重。 |
| 结束计时 | “记录这次”打开表单后立即 reset。 | 分为“结束计时形成草稿”和“保存 LearningSession”；取消/失败不清计时草稿。 |
| 来源 | TimerSnapshot 不含 created_source，创建 payload 不写 timer。 | 提交 `created_source:"timer"`，保留 ADR 所说的客户端自报语义，不当安全边界。 |

本地草稿只需保存起止、累计暂停、表单字段、项目/任务/内容/计划引用、createdSource、draftId/schemaVersion/updatedAt；可在 start/pause/finish、表单防抖变更、pagehide 时写，不必每秒写。若未来要求服务端恢复或跨设备同步，才需要另提 ADR 修订，不在 UX 整改中直接改架构。

### 8.2 计划与真实学习是否混写

**未发现计划完成伪造 LearningSession。** Plans 仅调用 `updateScheduledActivity(id,{status})`（`PlansView.vue:76-83`）；计划—学习链接是独立 API（`api/schedule.ts:147-188`），`link_service.rs:1-4,37-89` 明确链接不表示完成。需要修的是从计划 Start、保存后链接和用户显式确认计划状态的流程，而不是合并实体。

### 8.3 全局/项目是否共享同一数据

| 领域 | 结论 |
|---|---|
| ScheduledActivity | **是。** 全局 Plans 与项目 Execution 都调用 `fetchScheduledActivities`，项目仅追加 project_id（`PlansView.vue:61-68`、`ProjectExecutionView.vue:98-104`）。问题是全局页没复用链接能力，表单选项也未按项目过滤。 |
| LearningSession | **是。** 同一 `/learning-sessions` 与同一 Pinia store；问题是 fixed scope、selected/filter 清理和项目页功能深度不一致。 |
| LearningContent/ProjectContent | **是。** 全局知识与项目内容分别操作资产/上下文；项目页简化实现已产生 L0 等语义漂移。 |
| ReviewItem | **是同一 API，但项目过滤在 Backend 失效，项目创建也走错分支。** 不能因“有同一 API”就认定视图一致。 |
| Practice/WrongQuestion | **是同一 API。** 项目 preset/history/wrong 过滤未贯穿，导致同页范围不一致。 |
| Artifact | **是同一 API。** 初次项目过滤正确，但 preset/reset 破坏范围。 |
| Reports | **复用同一 M11 API，不是第二套统计 SQL。** 问题是项目路由组合了全局/生活 panel，并可选择其他项目。 |
| AI/Proposal | API 支持 project_id；AI 页面不消费 query，Proposal 生成忽略当前项目筛选。 |

### 8.4 当前核心链路断点

```text
项目 → 规划（P0-01 阻断）
任务/内容 → 安排今日（缺直接动作）
计划 → 开始学习（缺 Start 与上下文 preset）
计时 → 表单（立即 reset、来源缺失、短计时矛盾）
表单 → LearningSession（无提交中/结果未知/草稿恢复）
Session → 计划链接（只能事后从最近 30 条手工关联）
Session → 证据/掌握/复习（项目执行缺编辑器；复习创建/过滤有 P0）
```

---

## 9. 修复建议顺序与最值得先修的 10 项

> 这里只给顺序，不执行修复。先修事实正确性和核心阻断，再修闭环、IA，最后进入视觉系统；不要用样式或假数据掩盖问题。

### 9.1 Top 10

| 顺序 | 对应问题 | 建议与验收重点 |
|---:|---|---|
| 1 | P0-01 | 修正 RoadmapsView 项目路由的空态门禁；用真实 active 项目直达、刷新、前进/后退验证目标/路线/任务均可见。 |
| 2 | P0-02、PC-03 | 取消默认 L0，null 才表示未设目标；复用 ProjectLinkPanel 的 achieved/null 规则；另做既有数据审计，不静默批量改历史。 |
| 3 | P0-04 | 让 `/reviews` 的 list 和 total 同时消费 project_id/content_type；至少用 A/B 两项目验证项目页、全局页和概览计数。 |
| 4 | P0-05、P0-06 | 项目复习创建改走当前 project_content_id；WrongQuestionPanel 传固定 projectId 并显示归属，验证不能在 A 页面误改 B。 |
| 5 | P0-03、E-02、REP-02、M-01、OM-01 | 统一 route projectId 驱动子页，补 watch/受控重挂载、generation、fixed scope、selected 清理；覆盖 A→B、项目→全局和慢网旧响应。 |
| 6 | S-01～S-04、E-01 | 统一 SessionDraft：结束计时≠保存、submitting/disabled、Dialog 内错误、timer 来源、真实 0 分钟、网络结果未知与本地恢复；不改 ADR-010 服务端模型。 |
| 7 | PLN-01、T-01、E-01、E-03 | 打通 Task/Content → Schedule → Start → Save → Link；复用现有链接 API，计划完成和任务/掌握状态仍由用户/领域规则决定。 |
| 8 | O-01～O-04 | 拆分概览与设置；概览补当前阶段、下一任务、今日计划、近期 Session 和真实下一步；修正 cancelled、UTC、未知值 0 与复习窗口。 |
| 9 | D-01～D-06、REP-01～REP-06 | 先明确指标再改 UI：去掉伪达成率/投入%、区分 0/未知/未配置、修负偏差和空图；项目分析只保留当前项目域。 |
| 10 | AI-01～AI-03、PP-01～PP-02 | AI 改为产品化不可用文案并绑定结果范围；Proposal 显示项目/来源/diff/冲突。AI 设置入口先裁决安全与部署责任，禁止新增前端密钥回显。 |

### 9.2 后续批次

1. **状态与数据可达性**：将 Empty/Error/Loading/Disabled 分态，补列表分页/加载更多、详情请求 generation、行级 pending；覆盖首 50/100 截断。
2. **掌握/复习/练习正确性**：修复习策略真实生效表达、时区、题库 answered/approved 统计、主观题结果、练习 resume 与超时异常分类。未审核题的“正式练习”定义先确认。
3. **导航与 IA**：补全局练习/错题可发现入口，题库/题组/成果归知识库，个人总体掌握归分析，AI 提案归 AI；reviews/artifacts 做 tab 深链且 active 正确。保留现有全局路由。
4. **视觉与响应式**：在 UX-01 冻结 tokens 和容器分档后，再处理弱文字、重复卡片、空图、单项目 grid、超宽屏、手机导航和 Dialog 可访问性。不要把所有页机械拉满。
5. **运行时专项**：检查粉色按钮真实 DOM、截图账户记录字段、非 UTC+8 时区、网络中断/重复点击、多标签计时和 320/760/1024/1440/1920/2048 视口。

---

## 10. 不应误报为“未实现”的能力

- TaskContent 已有 `TaskContentsDialog` 与 `api/taskContents.ts`。
- ScheduledActivity 已有 project_id，计划—Session 多对多链接也已有 API/UI。
- 项目随机抽题已按 approved 和项目内容过滤（`practice/selector.rs:28-34,76-97`）；不能沿用 Phase 0 的“Random 忽略 project_id”。
- 复习反馈由 Backend `scheduler::next` 计算，前端没有自行实现 SM-2；当前问题是策略保存未被消费。
- AI 题以 pending_review 入库并有审核操作，M06 只统计 approved；题组/限时路径另列风险，不能推断 M06 已被污染。
- 成果附件上传/下载/删除已经存在；问题是页面旧文案。
- Settings 的导出、永久注销、密码字段和 pending 都是真实实现；未发现 API Key 值回显或前端 console 密钥日志。
- AI 页面明确核心功能不受影响，结果包含模型、生成时间和数据截断提示；问题是变量名、范围与 Proposal 连接。
- 多个主页面已有 loading/error/empty/disabled；本审计指出的是分态和位置不完整，不是“所有状态完全缺失”。

---

## 11. 未运行检查（Not Run）与审计限制

| 检查 | 状态 | 原因/后续需要 |
|---|---|---|
| 启动 Frontend/Backend/AI、浏览器逐页点击 | **Not Run** | UX-00 限定只读审计，未启动服务或写入测试数据。 |
| 构建、lint、typecheck、单元/集成/E2E 测试 | **Not Run** | 本任务不修改代码，且明确要求未运行项不得写成通过。 |
| 截图/视口实测（320、760、1024、1440、1920、2048） | **Not Run** | 所有响应式结论来自 CSS；结构可确定，实际溢出/对比度/留白高度仍需截图。 |
| 截图账户真实数据与 SQL 结果 | **Not Run** | 未访问数据库；“1 次/0 分钟/0 项目”只给出条件性解释。 |
| 粉色悬浮按钮真实 DOM/浏览器扩展来源 | **Not Run** | 仅确认 frontend/src 未找到实现，未做运行时节点检查。 |
| 硬刷新、SPA 离开、多标签、跨设备、断网与响应丢失 | **Not Run** | 代码路径已分析，实际恢复/重复提交/后台计时需故障注入。 |
| A→B 项目、项目→全局、慢网乱序响应 | **Not Run** | 静态缺 watch/generation 已确认，具体可见时长和最终写路径需 E2E。 |
| 限时练习超时、后台挂起、网络失败 | **Not Run** | submit/abandon 状态机已静态对照，未执行真实限时测试。 |
| 非 UTC+8 浏览器与 Asia/Shanghai 跨日 | **Not Run** | 时区混用代码已确认，具体记录样例需实测。 |
| 设置导出在 Safari/Firefox 的下载可靠性 | **Not Run** | revoke 时机只是兼容风险，未宣称下载失败。 |
| 密钥值泄露扫描结论 | **Not Run（专项安全工具）** | 静态阅读只确认 AI 页展示变量名而非密钥值，不把此表述扩大为全仓安全审计通过。 |

### 最终限制

本文只冻结当前代码可证明的现状，不把 IA 目标当成已经实现，也不把静态风险当成运行时复现。后续任何涉及领域关系、统计 SQL、复习算法、计时服务端状态或 AI 配置的改动，都需按对应 ADR/契约流程另行评审。
---

## 12. 2026-12-03 截图复核修订（UX-00-R2）

> 复核日期：2026-12-03  
> 复核对象：`main @ 6c3a1d6`（Docker 构建后、UX-03～UX-11 已落地）  
> 复核方式：根据项目负责人转述的 14 张截图现象，逐项回到当前源码核对；不修改业务代码、CSS、数据库或接口。  
> 口径：只有当前源码可证明的才写“仍存在”；截图可能早于修复的，标“截图版本已过时”；不能由静态阅读确定的，标“待运行时验证”。

### 12.1 与上一轮审计的关系

上一轮 UX-00 的 6 个 P0（规划空态阻断、ProjectContent 默认 L0、同型项目路由混作用域、复习项目过滤失效、项目内创建个人复习、项目内错题跨项目读写）已在 UX-03～UX-08 修复；AI 环境变量名、项目分析混入生活数据、空图表无数据仍绘制等问题也已在 UX-09～UX-10 修复。

但本轮复核确认项目负责人的核心判断成立：**上一轮主要完成了页面框架、作用域修正和空态文案，没有完成“从计划/任务直接开始学习并带着上下文落库”的核心交互链路，也没有真正按页面数据形态重做布局与视觉层级。**

因此本轮不能表述为“上一轮什么都没做”，也不能表述为“UX-11 已验收完成”。准确结论是：

- 框架层：已统一；
- 业务作用域：P0 已修；
- 核心执行链路：仍有 1 个 P0 断点；
- 页面职责、信息密度、空态结构、视觉规范：仍不达标。

### 12.2 已修复或截图版本已过时（不再列为本轮整改项）

| 截图现象 | 当前代码事实 | 状态 |
|---|---|---|
| 项目概览下方堆叠“调度配置、临时标记、投入保障、项目事件” | `ProjectDetailView.vue:127-161` 只剩概览卡、四项指标和“继续推进”；调度/生命周期/危险操作已迁到 `ProjectSettingsView.vue:107-116` | 已修复 |
| 学习记录提示“计时状态只保存在本页面内存里，刷新会丢失” | `SessionTimerPanel.vue:93-95` 已写“未提交的计时只保存在本机草稿里，刷新可恢复”；`stores/timer-draft.ts` 与 `stores/sessions.ts:87-90,390-443` 已实现 localStorage 草稿 | 已修复 |
| AI 未配置时显示 `LLM_BASE_URL / LLM_API_KEY / LLM_MODEL` | `backend/src/modules/ai_task/service.rs` 已改为用户文案；`frontend/src` 已无 `LLM_`/`API_KEY` 文案 | 已修复 |
| 项目分析混入生活记录和全局复习/计划 | `ReportsView.vue:236-252` 项目路由下隐藏 Dashboard/Review/Plan/Life，仅保留项目与内容 | 已修复 |
| 数据分析在无数据时仍画空图 | `DashboardPanel.vue`、`ProjectPanel.vue`、`ReviewLoadPanel.vue`、`ContentPanel.vue` 已加数据充分性判断 | 已修复 |
| 页面标题与导航名称不一致 | 全局 H1 已对齐 App 导航（UX-11） | 已修复 |
| 复习列表 `project_id`/`content_type` 过滤不生效 | 后端已消费过滤；Docker 运行验证 `due=today/overdue/upcoming` 与 `content_type=knowledge_point` 均返回 200 | 已修复 |
| 粉色悬浮快捷按钮 | `frontend/src` 全量搜索无 `pink/floating/fab/悬浮/快捷` 实现；`position: fixed` 亦未发现对应元素 | 源码不可复现；可能来自截图环境/浏览器扩展，需运行时确认，不计为已确认缺陷 |

### 12.3 仍然存在的核心问题

| ID | 级别 | 页面 | 证据 | 问题表现 | 原因分析 | 修改建议 |
|---|---|---|---|---|---|---|
| R2-P0-01 | P0 | 今日计划 / 首页 / 学习记录 | `PlansView.vue:136-140` 跳 `/sessions?create=1&project_id=...`；`SessionsView.vue:59-66` 只处理 `projectId`，未读 `route.query.create`；`SessionFormDialog.vue:15-20,39-41` 支持 `projectId`，但 `SessionsView.vue:111-116` 未传 | 点击“开始学习”只进入学习记录页，不打开记录表单；计划项目上下文也不会带入表单 | 查询参数没有消费方；表单 preset 只支持起止时间，不支持项目/任务/内容；首页 `activityAction` 只跳 `/sessions` | 在 SessionsView 消费 `create=1` 并打开表单；把 `project_id/task_id/content_id/scheduled_activity_id` 加入 typed preset；保存成功后按用户确认回写计划状态/链接；不要自动伪造完成 |
| R2-P1-01 | P1 | 项目概览 | `ProjectDetailView.vue:27-59` 的“继续推进”四项中，“学习活动”和“学习计划”都指向 `/execution`；`:133-161` 再渲染一遍项目导航已有的模块入口 | 概览仍不是“当前怎么样、下一步做什么”，而是重复导航；没有当前阶段、下一任务、预计时长、开始学习 | 概览只重组了旧入口卡，没有按 IA 五项指标补“当前阶段/下一任务/今日计划/近期活动/下一步” | 删除重复模块入口；概览只保留项目状态、当前阶段、下一任务（含关联内容/预计时长）、到期复习、近期记录和单一主行动“开始学习”；其余进入对应页 |
| R2-P1-02 | P1 | 项目各子页 | `ProjectWorkspaceLayout.vue:30-35` 先渲染 `ProjectWorkspaceHeader` + `ProjectNavigation`，子页再渲染自己的 H1：`MasteryView.vue:173`、`ReviewView.vue:149`、`PracticeView.vue:100`、`ReportsView.vue:200` | 进入项目功能后出现“项目名 + 项目导航 + 功能页大标题 + 功能页说明”的双头部，仍像独立后台页 | 项目子页直接复用全局视图，没有项目态页面头规范 | 项目子页隐藏全局 H1/说明，改为项目工作空间内的区块标题；全局路由保留 H1。或在 `PageHeader` 增加 `embedded` 变体，统一二级页头 |
| R2-P1-03 | P1 | 首页 | `DashboardView.vue:480-566` 四张指标卡在行动区之前；`:95-108` 总体掌握度仍是前 100 条 overall snapshot 的 `current_level/4`；`:135-143` 项目完成占比仍是 completed / 非 archived | 首页仍先给数字后给行动；掌握度是前端自定义均值；进行中项目显示 0% 容易被理解为“项目没有进展” | 指标定义与行动排序未按“今天学什么”重排；掌握度没有使用正式 Backend 指标 | 首屏改为“今天做什么”行动卡（下一任务/到期复习/开始学习），指标下沉为辅助；总体掌握度改用正式快照或明确标注“前端估算”；项目卡显示真实投入/下一任务，不再用完成占比表达进展 |
| R2-P1-04 | P1 | 项目概览指标 | `ProjectOverviewMetrics.vue:56-63` 任务分母含 `cancelled`；`:26-30` 用 UTC `toISOString` 生成日期；`:69-74` “待复习”是 `next_review_at <= now+24h` | 任务完成率口径与 IA 不一致；跨时区可能取错日期；“待复习”不是今日到期/已逾期 | 复用了旧指标实现，未按 O-03/O-04 修正 | 任务完成率排除 cancelled；日期边界统一 Asia/Shanghai；把“待复习”改名为“24 小时内到期”或改用今日到期口径 |
| R2-P1-05 | P1 | 项目执行 | `ProjectExecutionView.vue:264-267` 只说明“左侧计划、右侧记录”；全文件未发现 `/sessions?create=1` 入口 | 项目执行页能看到计划和记录，但不能从计划直接开始学习 | Phase 4 只做了列表+关联，没有接 Start | 在计划行增加“开始学习”，携带 project/task/content/scheduled_activity；完成后由用户确认计划状态与链接 |
| R2-P1-06 | P1 | 知识库 / 复习中心 / AI / 提案 | `ContentsView.vue:77-91` 始终双栏，`ContentDetailPanel.vue:55-57` 空态只写“从左侧选择”；`ReviewView.vue:378-381` 右栏只写“左侧选择”；`AiAnalysisView.vue:142-158` AI 不可用时仍渲染“还没有分析结果/点击开始分析”；`ProposalsView.vue:188-190` 空态合并“缺少数据/尚未生成” | 空态仍保留无意义双栏或无效操作提示；用户不知道下一步点哪里 | 空态只换了文案，没有按“为什么没有/先做什么/点哪里/完成后产生什么”重构布局 | 列表为空时折叠为单栏空态卡：知识库给“新建内容/从题库导入”入口；复习给“新建复习项/去项目内容加入复习”；AI 不可用时用状态卡替换结果区并给“前往设置”；提案区分“没有可建议的计划”与“尚未生成” |
| R2-P1-07 | P1 | 我的项目 | `ProjectCard.vue:69-86` 只有重要程度/截止；没有目标、当前阶段、真实投入、下一任务 | 项目卡信息少，无法回答“这个项目现在怎么样、下一步做什么” | 卡片仍按项目元数据设计，未接项目概览/分析 API | 卡片增加目标摘要、当前阶段、下一任务/到期复习、近 30 天真实投入；保持一个主入口“进入工作空间”，更多操作收进菜单 |
| R2-P1-08 | P1 | 全站视觉 | `tokens.css:19` `--ink-4:#7d8899`，对白底对比度 3.59:1、对 `--surface-muted` 3.40:1；全站使用 141 处；页面容器出现 880/1000/1100/1120/1180/1200/1240 七档；硬编码 `#bf3a40` 56 次、`#f7dada` 28 次 | 辅助文字过淡；页面宽度不统一；错误/提示色绕过 Token；卡片层级单一 | Design Token 已定义但未强制落地；页面仍各自维护容器与状态色 | 把 `--ink-4` 提升到至少 4.5:1 或仅用于非正文装饰；容器统一到 S/M/L 三档；状态色全部改用语义 Token；按列表/详情/时间/分析/空态五类布局抽组件，不再全页白卡 |
| R2-P2-01 | P2 | 今日计划 | `PlansView.vue:233-238` 只有摘要；`ActivityListPanel.vue:69` 只显示起止时间文本 | 没有时间轴，无法直观看出一天的时间占用与冲突 | 计划页仍是列表+表单，不是时间型布局 | 增加按小时的时间轴/甘特视图，列表作为辅助；冲突在时间轴上直接标出 |
| R2-P2-02 | P2 | 学习记录计时 | `timer-draft.ts:16-41` 恢复 `runStartedAt`；`stores/sessions.ts:424-443` 直接按当前时间减 `runStartedAt` | 刷新/关闭标签页后自动恢复计时，会把离开期间的时间继续算入；用户没有确认机会 | 本地草稿只做了“恢复”，没有“恢复确认/离线时长处理” | 恢复时弹出“继续计时 / 结束并核对时长 / 丢弃草稿”；跨会话恢复给出实际经过时间，让用户确认，不静默累加 |
| R2-P2-03 | P2 | 项目导航 | `ProjectNavigation.vue:18-35` 把掌握/复习、练习/成果各合并为一个 tab；`isActive` 仅做精确路径匹配 | 进入 reviews/artifacts 深链时 tab 高亮，但页内没有二级切换，用户不知道还有另一个子页 | 合并 tab 未配二级导航 | 在“掌握与复习”“练习与成果”页内增加二级 tab（掌握/复习、练习/成果），保留深链 |
| R2-P2-04 | P2 | 个人总体掌握 | `OverallMasteryView.vue:143` 空态只写“先在项目掌握度页完成评价”，无链接 | 空态不可执行 | 空态未接路由 | 增加“去项目掌握度”链接，指向当前/最近项目 |
| R2-P2-05 | P2 | 学习记录 / 数据分析 | `backend/src/modules/learning_session/rules.rs:41-48` 允许上报 0；`frontend/src/views/sessions/session-forms.ts:114` 只拒绝负数；报表 SQL 将 0 分钟与未归属记录计入活动次数/活跃天数 | 出现“1 次活动、0 分钟、活跃项目 0”时，用户无法判断是补录、误录还是异常 | 0 分钟是契约允许值；“活动次数/活跃天数”定义未在页面显式解释 | 不删除历史；表单在 0 分钟时给确认/提示；报表在数字旁显示“含 0 分钟/未归属项目记录”的口径说明；是否将 0 分钟计为活跃日需产品裁决 |
| R2-P2-06 | P2 | 规划推进 | `RoadmapsView.vue:256-282` 通过 `TaskContentsDialog` 维护任务内容；`TaskPanel.vue:200` 只在弹窗内出现“关联内容” | 任务与内容的关系存在，但主视图不可见，仍像两个独立列表 | 关系藏在 Dialog，没有路线/任务/内容联动视图 | 在任务行展示内容标签与覆盖状态；增加“任务→内容→计划”的轻量关系视图，不合并领域实体 |
| R2-P2-07 | P3 | 全站 | `frontend/src` 未发现粉色悬浮按钮实现 | 截图中的按钮无法在源码定位 | 可能来自截图环境/扩展/旧构建 | 需项目负责人确认截图环境；确认前不改造不存在的组件 |

### 12.4 对六项截图判断的逐项核对

1. **“项目工作空间只增加导航，没有改变操作逻辑”**：部分成立。概览/设置已拆分，调度/生命周期/危险区已移出概览；但“继续推进”重复项目导航，概览没有当前阶段/下一任务/开始学习，子页仍是全局功能页直接嵌入并出现双标题（R2-P1-01、R2-P1-02）。
2. **“空白区域太多，信息密度失衡”**：成立。知识库、复习、学习记录在无选择/无数据时仍保留双栏；页面容器宽度有 7 档；项目卡在少量数据时仍占大卡片（R2-P1-06、R2-P1-07、R2-P1-08）。
3. **“首页数字多，但没有下一步”**：成立。指标卡在行动区之前；掌握度是前端自定义均值；首页任务按钮只跳页面，不打开记录表单（R2-P1-03、R2-P0-01）。
4. **“计划、记录、复习是三个孤立工具”**：成立且比截图更具体。计划页“开始学习”跳转参数未被消费，项目/任务上下文未带入；项目执行页没有 Start；计时草稿恢复会静默累计离开时间（R2-P0-01、R2-P1-05、R2-P2-02）。
5. **“空状态没有帮助下一步”**：部分成立。知识库/复习/AI 的右侧空态仍无有效动作；提案空态没有区分“缺少数据”和“尚未生成”；但报表空图已在 UX-09 修复（R2-P1-06）。
6. **“视觉过度依赖浅色卡片，缺少层次”**：成立。`--ink-4` 对比度 3.59:1 且使用 141 处；容器宽度 7 档；错误/提示色硬编码；空态与数据态使用同一套卡片骨架（R2-P1-08）。

### 12.5 数据专项复核

- **“1 次活动、总时长 0 分钟、活跃项目 0 个”**：按当前 SQL 仍可能是正确结果，不是统计 Bug。`session_count` 包含 0 分钟与未归属项目记录；`active_project_count` 只统计非空 `primary_project_id`。需要修的是 UI 口径说明与 0 分钟录入提示，不是删数据（沿用 §7.1）。
- **“进行中的项目显示 0%”**：当前首页已把标签改为“已完成项目占比”，分母是非 archived 项目；它不是项目进展/目标完成率。语义仍容易被误读，应改为展示真实投入与下一任务，或在标签旁明确“完成项目数占比”（R2-P1-03）。
- **“掌握度显示横杠”**：`OverallMasteryView` 无快照时显示空态是正确行为；但空态没有跳转入口（R2-P2-04）。不得用前端均值伪装正式掌握度。
- **“今日学习 0 / 0 分钟”**：当前 `dashboard-rules.ts` 已区分“未设置目标/目标为零”，无目标时显示“尚未设置今日目标”；截图可能早于该修复。若仍出现 0/0，需要核对目标数据是否显式 0，而不是只改文案。
- **0 分钟历史记录**：ADR-010 只禁止负数、不设下界；前端也允许 0。不能直接删除。需产品决定“0 分钟是否算一次学习活动/活跃日”，并在表单与报表统一表达。

### 12.6 视觉规范复核

- **Token 已存在但未强制**：`tokens.css` 已有 ink/brand/space/radius/页面宽度 Token，但页面仍大量使用 `#fff`、`#bf3a40`、`#f7dada` 等硬编码；错误/成功提示色重复 56/28/14 次。
- **对比度**：`--ink-4` 对白底 3.59:1、对浅灰 3.40:1，低于 WCAG AA 正文 4.5:1；它被用于 10.5–12.5px 的说明、时间、元信息，属于“辅助文字过淡”的直接证据。
- **布局分档**：`-s/-m/-l` 已定义 880/1120/1240，但实际页面使用 880/1000/1100/1120/1180/1200/1240 七档，导致同类页面宽度不一致。
- **布局原型缺失**：列表型（项目/知识库）、详情型（内容/复习/记录）、时间型（今日计划）、分析型（报告）、空态型没有各自的骨架；多数页面共用“白卡 + 双栏 + 12px 圆角”的同一外观。
- **卡片层级**：主操作、次操作、危险操作仍混在相同按钮样式与位置；“继续推进”与项目导航、卡片内“更多/进入”与顶部按钮的权重不清晰。

### 12.7 本轮建议范围（只审计，不实施）

按项目负责人要求，本轮只交付审计，不直接改代码。建议下一轮按以下顺序拆成独立小批，每批单独验收：

1. **R2-P0-01 核心链路**：计划/首页/项目执行 → 打开记录表单，带入项目/任务/内容/计划引用；保存后由用户确认计划状态与链接；不伪造完成，不改 ADR-010。
2. **R2-P1-01/02/05 项目工作空间职责**：概览只留状态/阶段/下一任务/开始学习；删除重复模块入口；项目子页统一二级页头。
3. **R2-P1-06 空态与布局原型**：知识库/复习/AI/提案按“原因 + 前置条件 + 下一步 + 结果”重做；无数据时折叠双栏。
4. **R2-P1-03/04/07 指标与项目卡**：首页行动优先、掌握度口径、概览 cancelled/UTC/待复习、项目卡下一任务。
5. **R2-P1-08 视觉规范落地**：ink-4 对比度、容器三档、语义状态色、卡片/按钮层级；先改 Token 与共享组件，再逐页替换。
6. **R2-P2 细节**：时间轴、计时恢复确认、项目二级 tab、总体掌握空态链接、0 分钟说明。

### 12.8 复核限制（Not Run）

- 未读取项目负责人提供的截图文件本身；本文以截图现象转述 + 当前源码为准，截图中的旧文案可能与当前 main 不一致。
- 未启动浏览器逐页点击“开始学习”验证运行时表现；R2-P0-01 由代码路径确定，但仍建议在修复后用 E2E 覆盖。
- 未查询截图账户的真实数据库字段；“1 次/0 分钟/0 项目”的判断沿用 §7.1 的条件性结论。
- 未实测 320/760/1024/1440/1920 视口；布局结论来自 CSS 结构，实际留白与溢出仍需截图复核。
- 粉色悬浮按钮未在源码定位，需确认是否来自浏览器扩展、旧构建或其他应用。
- 审计阶段未修改任何业务代码、CSS、数据库或接口；后续整改执行见 12.9。

### 12.9 整改执行结果（2026-12-03）

本轮按 R2 清单完成可执行项，共 7 个提交：

| 问题 | 提交 | 结果 |
|---|---|---|
| R2-P0-01 开始学习链路 | `6b298ea` | `/sessions?create=1` 打开表单，项目/任务/内容/计划引用随创建写入，保存后关联计划活动 |
| R2-P1-01/02/05 项目概览与子页职责 | `8b4db89` | 概览改为“下一步→指标→项目信息”，删除重复模块入口；项目执行页可直接开始学习；项目子页标题降为区块级 |
| R2-P1-06 / P2-01 / P2-03 / P2-04 空态与布局 | `460f683` | 知识库/复习/AI/提案空态可执行；今日计划增加时间轴；掌握/复习、练习/成果增加二级 tab；总体掌握空态补链接 |
| R2-P1-03/04/07 首页、概览指标、项目卡 | `cf1f289` | 首页增加“今天先做这件事”；掌握度标注参考均值；概览排除 cancelled、本地日期、今日到期；项目卡显示任务推进与下一步 |
| R2-P1-08 视觉规范 | `10e2b3a` | `--ink-4` 提升至 AA 对比度；语义色与白卡背景收敛到 Token；容器宽度统一为 S/M/L 三档 |
| R2-P2-02/05 计时与 0 分钟 | `8f02f7d` | 计时草稿显示恢复确认横幅；0 分钟保存二次确认并在列表标注 |
| R2-P2-06 任务-内容关系 | `b5c4424` | 任务卡显示“关联内容（N）”，当前页任务各取一次计数 |
| R2-P2-07 粉色悬浮按钮 | — | 源码仍不可复现，需确认截图环境/扩展，未凭空改造 |

本地验收：`vue-tsc` 0 error、`eslint src` 0 问题、`vitest` 44 文件 / 285 用例通过、`vite build` 通过。CI 结果以最终推送 run 为准。
## 13. 2026-12-03 前端专项审核修复（F-01/F-02 及 P2）

| 问题 | 提交 | 结果 |
|---|---|---|
| F-01 项目练习历史未过滤 | `c97ada0` | 项目上下文传入 `project_id`，全局练习保持全部；新增组件测试覆盖 |
| F-02 项目列表逐项目请求/错误伪装为空 | `c97ada0` | 新增批量摘要接口与单次查询；加载中/失败/无任务三态分开；OpenAPI 2.14.0 |
| P2 项目执行 N+1 | `28161c9` | 关联记录改为展开时按需加载，候选记录扩大到最近 100 条 |
| P2 页面级测试不足 | `75c80b7` | 新增 ProjectCard / PracticeView / SessionsView 组件测试；47 文件 / 292 用例 |
| P2 时间与统计口径 | `8f875bc` | 统一 `lib/business-date`（+08）；首页活跃天数改用 `session_count > 0` |
| P2 全局练习入口 | `ea6d7f2` | 侧栏知识资产新增“练习中心” |
| P2 Dashboard 过大 | `0ffa977` | 拆出 `TodayActionCard` 与 `DashboardMetricGrid`；Dashboard 从 2257 行降至约 1875 行 |
| 剩余 P2 | — | 共享 `EmptyState/ConfirmDialog/PageSection` 等基础组件；Dashboard 进一步拆分趋势/掌握/项目面板；局部样式继续迁移 Token |

本地验收：`vue-tsc` 0 error、`eslint src tests` 0 问题、`vitest` 48 文件 / 295 用例通过、`vite build` 通过；后端 `task_flow` 8 tests 通过。CI 结果以推送 run 为准。
## 14. 2026-12-03 项目工作台重构

| 项 | 提交 | 结果 |
|---|---|---|
| 工作空间外壳一致 | `c44a0e8` | 所有项目子页统一 Header → Navigation → 工作区；概览不再自绘标题/返回；设置入口移到 Header |
| 项目概览六区域 | `c44a0e8` | 进展、当前阶段、下一步行动、今日任务、复习提醒、近期活动；旧指标/下一步组件删除 |
| 数据编排 | `c44a0e8` | 新增 `useProjectOverview`，复用分析/内容/复习/记录/日程/路线/任务 API，按 projectId 一次编排 |
| 导航职责 | `c44a0e8` | 导航收敛为概览/规划/内容/执行/反馈/练习成果/分析；设置退出主导航 |
| 多内容下一步 | `c44a0e8` | 任务关联多内容时提供“本次涉及内容”选择；新增组件测试 |
| 设置页 | `c44a0e8` | 只读管理元数据移入设置，概览不再展示创建/归档/优先级覆盖等元数据 |

本地验收：`vue-tsc` 0 error、`eslint src tests` 0 问题、`vitest` 49 文件 / 297 用例通过、`vite build` 通过。

未做/下一轮：概览“设为当前重点”需要任务优先级的显式接口；近期活动暂未展示关联内容标题；共享 EmptyState/ConfirmDialog/PageSection 与 Dashboard 进一步拆分仍在待办；运行时 320/760/1024/1440 视口回归需浏览器验证。
## 15. 2026-12-03 我的项目双视图

| 项 | 提交 | 结果 |
|---|---|---|
| 卡片默认 + 列表切换 | `44a420e` | 视图切换写入 localStorage；搜索/筛选/归档开关共享 |
| 状态统计 | `44a420e` | 页头显示进行中/草稿/已完成全局计数；失败显示 `—` |
| 状态分组与排序 | `44a420e` | 进行中→草稿→暂停→完成→归档；组内按重要程度/截止/名称 |
| 卡片精简 | `44a420e` | 移除更新时间、重复入口、描述占位；统一“尚未建立任务/统计暂不可用” |
| 列表视图 | `44a420e` | 新增 ProjectListRow，显示任务推进、下一步、重要程度/截止 |
| 响应式 | `44a420e` | 卡片/列表均一行一个；卡片≥900px 横向分区，窄屏回落纵向 |

本地验收：`vue-tsc` 0 error、`eslint src tests` 0 问题、`vitest` 52 文件 / 305 用例通过、`vite build` 通过。

未做/下一轮：无独立置顶字段（当前用重要程度替代）；项目类型专属行动摘要尚未按 type 单独生成；分页下的分组计数为“本页 N 个”，全局分组计数需后端聚合或取消分页；运行时视口回归需浏览器验证。
## 16. 2026-12-03 全量遗留闭环与运行时截图验收

| 项 | 结果 |
|---|---|
| 共享基础组件 | 新增 `EmptyState` / `PageSection` / `ConfirmDialog` / `GlobalConfirmHost` / `LoadMoreBar`；`ModalDialog` 增加焦点锁定、初始焦点/焦点恢复与关闭保护；全站 `window.confirm` 全部迁移到统一确认对话框 |
| 通知去重 | `NotificationBell` 按“今日截至（含逾期）”口径修正，徽标不再把逾期复习重复相加 |
| 项目工作台 | 概览“设为当前重点”通过任务优先级 PATCH 落地（P5）；近期学习活动显示关联内容标题；活动内容标题按项目内容一次性映射 |
| 我的项目 | 下一步按项目类型生成行动摘要；分组计数改为全局状态计数；卡片桌面两列、窄屏一列，列表压缩高度；新增重要程度/最近活跃/截止日期排序 |
| 项目执行 | 修复计划卡被操作按钮挤压成竖排文字；窄屏操作区换行；计划编辑增加业务时区回显与时间冲突预检 |
| 主从页面 | 知识库、题库、成果、复习中心自动选中首项并同步 URL/筛选；掌握页修复“有薄弱内容时看不到完整内容列表”；无数据时折叠右栏 |
| 列表可达性 | 题库、题组、生活记录、提案、个人总体掌握、复习队列、项目内容、成果档案增加“加载更多”，不再以固定 100/50 条为终点 |
| 空态与引导 | 练习中心题库为空/无题组时可执行引导；AI 结果提供去学习记录与去提案中心入口；设置资料加载失败可重试；空态统一使用共享组件 |
| 时区与统计 | 日程表单与生活记录统一 Asia/Shanghai 业务时区；日程日期栏支持换行；生活统计保持 +08 口径 |
| 报表下钻 | 报表活跃项目与项目分析标题可进入项目工作台；无趋势/无项目数据不绘制空图 |
| Dashboard 拆分 | 拆出 `DashboardTrendPanel`（趋势+掌握分布）、`DashboardProjectsPanel`、`DashboardActivityPanel`，DashboardView 保留数据编排与首屏行动 |

运行时截图验收（本地 `127.0.0.1:5173` + `127.0.0.1:8081`）：
- 桌面端 1440×1000：26 个页面全部通过，控制台错误 0，横向溢出 0。
- 移动端 390×844：26 个页面全部通过，控制台错误 0；项目设置曾溢出 5px，已修复调度卡片表单网格后复验 0；项目执行计划卡空白过高已修复。
- 空数据账号：Dashboard、项目、知识库、今日计划、学习记录、复习、题库、题组、练习、成果、生活、AI、提案、报告、设置、总体掌握共 16 页空态通过；登录页通过。
- 截图产物：`.codeartsdoer/uitest/shots`（桌面）、`shots-mobile`（移动）、`shots-empty`（空态）。

本地验收：`vue-tsc` 0 error、`eslint src tests` 0 问题、`vitest` 52 文件 / 305 用例通过、`vite build` 通过。
## 17. 2026-12-03 项目工作空间产品评审重构

依据产品评审与 `docs/design/PROJECT_WORKSPACE_LOW_FIDELITY_PROTOTYPE.md`，完成核心页面重构：

| 页面 | 结果 |
|---|---|
| 我的项目 | 卡片视图桌面两列、窄屏一列；列表压缩单行高度；新增重要程度/最近活跃/截止日期排序并持久化；卡片保留名称/类型/状态、目标摘要、规划推进、下一步、重要程度/截止五块 |
| 项目概览 | 指标收敛为 4 个；当前阶段去掉重复的下一阶段；今日任务增加“添加到今日计划/查看未安排任务”；下一步支持多选本次涉及内容；新增近期成果区域 |
| 学习执行 | 计划卡改为状态驱动主操作（开始学习/查看记录/重新安排/恢复计划）与“更多”低频菜单；计划卡常显执行次数、实际时长、计划/实际对比；保留计划与学习记录独立性 |
| 项目学习内容 | 改为知识体系 / 内容列表 / 内容详情三栏工作区；全部/已掌握/待学习统计；添加已有内容与新建内容拆分为两个弹窗入口；支持状态/目标/优先级调整与正文预览 |
| 规划与阶段 | 阶段卡直接显示该阶段任务与完成数；里程碑为空时不再渲染大段空说明 |
| 项目设置 | 拆为基本信息、项目生命周期、高级调度配置、危险操作四组；高级调度默认折叠 |
| 全局与移动端 | 顶栏展示 AI 在线/离线；移动端增加底部导航（工作台/我的项目/复习中心/AI/设置）；复习反馈中文标签，评价历史默认折叠 |

运行时截图验收（本地 `127.0.0.1:5173` + `127.0.0.1:8081`）：
- 桌面端 1440×1000：26 个页面全部通过，控制台错误 0，横向溢出 0。
- 移动端 390×844：26 个页面全部通过，控制台错误 0，横向溢出 0。
- 截图产物：`.codeartsdoer/uitest/shots`（桌面）、`shots-mobile`（移动）。

本地验收：`vue-tsc` 0 error、`eslint src tests` 0 问题、`vitest` 52 文件 / 307 用例通过、`vite build` 通过。
