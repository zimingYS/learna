# Learna 项目创建与初始化向导前端交互规格

> 版本：v1.0（冻结候选）
> 日期：2026-12-04
> 状态：待评审冻结；本文档只定义前端交互与接口契约，不包含代码实现
> 适用范围：PC Web（1440/1024），响应式兼容 390px 移动端
> 依据：`docs/product/PRODUCT_BASELINE_V2.md`、`docs/product/PROJECT_WORKSPACE_DESIGN.md`、2026-12-04 项目创建流程设计指令
> 现有代码基线：`frontend/src/rebuild/`、OpenAPI 2.20.0、Migration 0029

---

## 0. 冻结结论

产品结构冻结为：

**1 个简单创建弹窗 + 5 步渐进式初始化 + 1 个完成页 + 完整项目工作空间。**

```
新建项目弹窗（只要求名称）
  ↓ 创建成功，服务端立即产生 Project（draft）
初始化 5 步（可随时退出、逐步保存）
  S1 项目最终成果      step=outcome
  S2 阶段规划          step=planning（内部 substep=mode|review）
  S3 当前阶段目标      step=stage-goals
  S4 任务拆解          step=tasks
  S5 第一次学习        step=first-schedule
  ↓
完成页                  step=completed
  ↓
项目概览 /projects/:projectId
```

核心设计决定：

| 编号 | 决定 |
|---|---|
| D-01 | 创建项目只强制项目名称；类型、日期、优先级等后置到项目设置。 |
| D-02 | 项目先创建成功，后续规划逐步保存；任何步骤都可以跳过或退出。 |
| D-03 | AI 只生成**草案**，用户确认后阶段规划才生效；AI 不得直接写正式目标、任务或学习记录。 |
| D-04 | 关联学习内容不是一级步骤，收敛在目标/任务的上下文抽屉中。 |
| D-05 | 初始化是引导不是准入门槛；只填名称的项目也能进入概览、创建任务、开始学习。 |
| D-06 | 已确认数据立即写正式业务接口；未提交草稿与当前步骤位置存前端本地。 |
| D-07 | 项目级最终成果独立于阶段目标；支持多个最终成果（需后端前置改造，见 §5）。 |
| D-08 | 任务默认只要求名称，自动继承阶段/目标/里程碑上下文；初始状态统一 `todo`。 |
| D-09 | 学习内容是独立资源，可被多个项目、目标、任务引用；解除关联不删除内容本体。 |
| D-10 | 模型 Provider / Base URL / API Key / 模型名只在「设置 → AI 服务」维护，初始化向导不出现密钥字段。 |

---

## 1. 术语与数据层级

| 概念 | 定义 | 本项目落点 |
|---|---|---|
| 学习项目 Project | 一个长期学习目标的空间 | `learning_projects`，创建后 `status=draft` |
| 项目最终成果 ProjectOutcome | 项目级、跨阶段的最终方向，可多个 | 目标态 `project_outcomes` 表；当前 `learning_projects.outcome_*` 仅单值 |
| 阶段 Stage | 项目规划组织单位，按顺序推进 | `stages`（隶属 `roadmaps`） |
| 阶段目标 StageGoal | 当前阶段要取得的具体成果，**必须且仅属于一个阶段** | `project_goals.stage_id` |
| 里程碑 Milestone | 阶段或目标内的关键检查点，按需创建 | `milestones.stage_id`；目标级关联待扩展 |
| 学习任务 LearningTask | 项目级执行动作，可关联阶段/目标/里程碑 | `tasks.stage_id / milestone_id`；`goal_id` 待扩展 |
| 学习内容 Content | 可复用的知识点/技能点/语言项 | `learning_contents` + `project_contents` |
| 计划活动 ScheduledActivity | 安排到具体日期的执行计划，不代表已发生 | `scheduled_activities` |
| 学习记录 LearningSession | 真实发生的学习行为 | `learning_sessions`，本向导不直接创建 |

**不可混淆的边界**

- 阶段目标 ≠ 里程碑 ≠ 学习任务。
- 计划活动 ≠ 学习记录；S5 只创建 `ScheduledActivity`。
- 初始化完成 ≠ 项目完成；用户自行决定何时进入日常使用。
- AI 草案 ≠ 已确认数据。

---

## 2. 所有步骤共用的页面框架

### 2.1 布局

初始化页不脱离 Learna 主界面，复用 `RebuildLayout` 的全局侧边栏与顶部搜索：

```
┌──────────────┬──────────────────────────────────────────────┐
│ Learna 侧栏   │ 顶部栏：全局搜索 / AI 状态 / 通知 / 头像        │
│ 工作台        ├──────────────────────────────────────────────┤
│ 我的项目      │ 面包屑：我的项目 / 28考研     [初始化中] [暂时退出] │
│ 学习中心      │                                              │
│ 数据分析      │ 项目初始化                                    │
│ AI 助手       │ ①──②──③──④──⑤        步骤 2 / 5           │
│ 提案中心      │ ┌──────────────────────────────────────────┐ │
│ 设置          │ │            当前步骤主区域                  │ │
│              │ │   表单 / 规划卡片 / 任务三栏 / 安排表单      │ │
│              │ └──────────────────────────────────────────┘ │
│              │ 已自动保存 · 14:32                           │
│              │ [上一步]      [跳过此步]      [保存并继续 →]   │
└──────────────┴──────────────────────────────────────────────┘
```

- 初始化内容区最大宽度 `1080px`，水平居中；步骤内容卡使用现有 `LrCard`。
- 底部操作条 `position: sticky; bottom: 0`，与内容同宽，白底 + 上边框 + 轻阴影。
- 侧边栏保持可见，当前全局导航仍高亮「我的项目」。

### 2.2 顶部项目上下文

| 元素 | 规则 |
|---|---|
| 面包屑 | `我的项目 / {项目名称}`，点击「我的项目」返回 `/projects` |
| 状态徽章 | 初始化未完成：`初始化中`；已完成：`规划完成` |
| 暂时退出 | 点击后若有未提交表单，弹出三选一：`保存草稿并退出` / `直接退出` / `继续编辑`；退出目标 `/projects/:projectId` |
| 项目名 | 过长省略，不换行挤压操作区 |

### 2.3 步骤指示器 `ProjectSetupStepper`

5 个主步骤：

| 序号 | step id | 标题 |
|---|---|---|
| 1 | `outcome` | 项目最终成果 |
| 2 | `planning` | 阶段规划 |
| 3 | `stage-goals` | 当前阶段目标 |
| 4 | `tasks` | 任务拆解 |
| 5 | `first-schedule` | 第一次学习 |

状态与交互：

- 已完成：绿色实心序号 + 勾；当前：品牌绿描边 + 加粗；未开始：灰色。
- 已访问/已完成的步骤可点击回退；未访问步骤不可点击跳过（避免越过未确认数据）。
- 步骤切换不丢失已保存数据；有未保存改动时先触发保存或确认弹窗。
- 移动端（<900px）：步骤条横向滚动，只显示 `当前/总数 + 标题`，不压缩文字。

### 2.4 底部操作条规则

| 按钮 | 出现条件 | 行为 |
|---|---|---|
| 上一步 | 非第一步 | 回退到上一步；已保存数据保留 |
| 跳过此步 | 步骤允许跳过时（S1/S3/S4/S5） | 标记 skipped，进入下一步；允许以后补做 |
| 保存并继续 | 始终显示为主按钮 | 校验 → 保存当前步骤 → 标记 completed → 下一步 |
| 稍后安排 / 完成 | S5 专用 | 结束向导进入完成页 |
| 进入项目工作空间 | 完成页 | 激活项目并进入 `/projects/:projectId` |

操作条左侧显示自动保存状态：`已自动保存 14:32`、`保存中…`、`有未保存修改`、`保存失败，点击重试`。

### 2.5 可访问性

- 所有步骤标题层级：页面 `h1` 唯一（当前步骤标题），区块 `h2`，卡片内 `h3`。
- 步骤条使用 `nav aria-label="项目初始化步骤"` + `aria-current="step"`。
- 所有输入有可见 `label`，错误文案绑定 `aria-describedby`，错误在字段下方就近展示。
- 焦点顺序从顶部上下文 → 主区域 → 底部操作条；弹窗/抽屉打开时焦点锁定并返回原触发点。
- 尊重 `prefers-reduced-motion`（现有全局规则已处理）。

---

## 3. 路由与导航

### 3.1 路由定义

| 路由 | 页面 | 说明 |
|---|---|---|
| `/projects` | 项目列表 | 已有；创建入口在此 |
| `/projects/:projectId/initialize` | 项目初始化页 | 默认重定向到 `?step=outcome`（或恢复步骤） |
| `/projects/:projectId/initialize?step=outcome` | 成果步骤 | |
| `/projects/:projectId/initialize?step=planning&substep=mode` | 规划方式选择 | |
| `/projects/:projectId/initialize?step=planning&substep=review` | 阶段草案审阅/编辑 | |
| `/projects/:projectId/initialize?step=stage-goals` | 当前阶段目标 | |
| `/projects/:projectId/initialize?step=tasks` | 任务拆解 | |
| `/projects/:projectId/initialize?step=first-schedule` | 第一次学习 | |
| `/projects/:projectId/initialize?step=completed` | 完成确认页 | |
| `/projects/:projectId` | 项目概览 | 已有 |
| `/projects/:projectId/settings` | 项目设置 | 已有 |

### 3.2 进入与恢复规则

1. 创建项目成功后 `router.push('/projects/{id}/initialize?step=outcome')`。
2. 打开 `/initialize` 无 `step` 时：
   - 读取 `localStorage['learna:project-setup:{projectId}']`；
   - 若不存在，按服务端数据推断已完成步骤（见 §4.3）；
   - 跳到第一个未完成且未跳过的步骤；全部完成则 `step=completed`。
3. `step` 非法或超前于允许进度：重定向到推算出的合法步骤，并提示「已回到当前可继续的步骤」。
4. 项目不存在/不属于当前用户：显示 `LrErrorState`，提供「返回我的项目」，不显示空白页。
5. 项目已完成初始化后再次访问 `/initialize`：允许只读查看并跳到完成页，显示「重新查看初始化结果」；不重置数据。

### 3.3 退出与继续初始化

- 初始化中随时点击「暂时退出」→ `/projects/:projectId`；项目保持 `draft`。
- 项目概览顶部若检测到初始化未完成，显示提示条：`初始化尚未完成 · 继续初始化 →`，链接回 `/initialize`。
- 项目列表卡片在 `draft` 状态显示「继续初始化」快捷操作。
- 初始化完成时调用 `POST /projects/{id}/activate`（若当前 `status=draft`），成功后清空本地进度并进入概览。

---

## 4. 状态模型与持久化

### 4.1 前端流程状态

```ts
export type ProjectSetupStep =
  | "outcome"
  | "planning"
  | "stage-goals"
  | "tasks"
  | "first-schedule";

export type ProjectSetupStage = ProjectSetupStep | "completed";

export interface ProjectSetupProgress {
  projectId: string;
  currentStep: ProjectSetupStage;
  completedSteps: ProjectSetupStep[];
  skippedSteps: ProjectSetupStep[];
  draftUpdatedAt: string;
}
```

存储键：`learna:project-setup:{projectId}`（`localStorage`）。

约束：

- **只存流程位置和未提交草稿**；已确认数据全部通过正式业务接口保存。
- 不把 API Key、AI 原始响应、完整表单隐私内容写入 localStorage。
- 多标签页监听 `storage` 事件；同一项目在两个标签页打开时，后写者覆盖前写者前先提示。
- 提供「重置初始化进度」仅在项目设置 → 数据与审计中作为危险操作提供；普通用户界面不显示。

### 4.2 自动保存策略

| 数据类型 | 保存时机 | 失败处理 |
|---|---|---|
| 项目名称/描述 | 创建弹窗提交时 | 弹窗内错误，保留输入 |
| 最终成果 | 点击「保存并继续」或成果卡失焦时 | 保留表单，显示重试；不前进 |
| 阶段草案 | 每次阶段编辑/新增/排序/删除后立即调用接口 | 回滚该次本地修改并提示 |
| 阶段确认 | 点击「确认阶段规划」 | 保持草案状态，错误提示 |
| 阶段目标 | 抽屉保存时 | 抽屉不关闭，错误显示在抽屉内 |
| 任务 | 快速创建行提交时 / 更多设置保存时 | 行内错误，不清空输入 |
| 首次安排 | 点击「创建学习安排」 | 保留表单，显示错误 |

**不允许**把 5 步全部攒到完成页一次性提交。

### 4.3 服务端数据推断完成状态

无本地进度时，按以下规则推断：

| 步骤 | 判定为已完成 |
|---|---|
| outcome | 项目存在至少一个有效成果（`project_outcomes` 或兼容字段 `outcome_title` 非空） |
| planning | 项目存在 `active` 路线且至少一个阶段；存在 `draft` 路线时视为「进行中」而非完成 |
| stage-goals | 当前阶段存在至少一个 active 阶段目标；若用户曾跳过，则本地标记 skipped |
| tasks | 项目存在至少一个任务；或本地标记 skipped |
| first-schedule | 存在至少一个由初始化创建的 `ScheduledActivity`；或本地标记 skipped |

本地 `completedSteps/skippedSteps` 优先级高于推断；两者冲突时以「更完整」为准并提示。

---

## 5. 后端能力现状与前置改造

> 本节是规格落地前提。前端不得在接口缺失时伪造字段或按钮。

### 5.1 现有可用接口（已实现）

| 能力 | 接口 | 备注 |
|---|---|---|
| 创建项目 | `POST /api/v1/projects` | 支持 name/description/outcome_title 等；创建后 `draft` |
| 更新项目 | `PATCH /api/v1/projects/{id}` | 三态更新 |
| 项目激活 | `POST /api/v1/projects/{id}/activate` | 完成页进入工作空间时调用 |
| AI 可用性 | `GET /api/v1/ai/status` | `available/reason` |
| AI 配置状态 | `GET /api/v1/ai/config` | 只返回脱敏信息；引导去 `/settings/ai` |
| AI 生成路线草案 | `POST /api/v1/ai/roadmaps/generate` | 请求 `{project_id, goal_description}`；写 `roadmaps(draft, source=ai)` + `stages(pending)`，不自动确认 |
| 手动创建路线 | `POST /api/v1/projects/{pid}/roadmaps` | `source=user`，draft |
| 路线确认 | `POST /api/v1/projects/{pid}/roadmaps/{rid}/confirm` | draft → active，旧 active 置 superseded |
| 阶段 CRUD | `GET/POST /projects/{pid}/roadmaps/{rid}/stages`、`PATCH/DELETE .../stages/{sid}` | |
| 阶段动作 | `POST .../stages/{sid}/start|complete|skip|reactivate` | |
| 目标 CRUD | `GET/POST /projects/{pid}/goals`、`PATCH/DELETE .../goals/{gid}` | `stage_id` 已支持 |
| 里程碑 CRUD | `GET/POST /projects/{pid}/milestones`、`PATCH/DELETE .../{mid}` | 仅 `stage_id` |
| 任务 CRUD | `GET/POST /projects/{pid}/tasks`、`PATCH/DELETE .../{tid}` | `stage_id/milestone_id`，无 `goal_id` |
| 任务内容关联 | `GET/POST/DELETE /projects/{pid}/tasks/{tid}/contents` | 关联 `project_content_id` |
| 学习内容搜索/新建 | `GET/POST /api/v1/learning-contents` | |
| 项目内容关联 | `GET/POST/DELETE /api/v1/project-contents` | |
| 计划活动 | `GET/POST /api/v1/scheduled-activities` | 创建 `ScheduledActivity`，不产生 LearningSession |
| 每日目标 | `GET/PUT /api/v1/daily-goals/{date}` | 未配置不阻塞 |

### 5.2 必须补齐的后端能力（按优先级）

| 编号 | 缺口 | 建议改造 | 优先级 |
|---|---|---|---|
| B-01 | 多最终成果 | 新建 `project_outcomes`（id, project_id, title, description, target_at, outcome_type, metadata JSONB, sort_order, status, timestamps）；提供 CRUD；迁移现有 `learning_projects.outcome_*` 为第一条成果并保持列表/概览兼容 | P0 |
| B-02 | 目标完成条件/预期成果 | 在 `ProjectGoal` DTO 暴露并校验 `target_definition` JSONB：`expected_result: string`、`completion_criteria: string[]`、`evidence_required: boolean`；无需新列 | P0 |
| B-03 | 任务→目标关联 | `tasks` 增加 `goal_id UUID NULL` + FK + 索引；创建/更新校验目标属于当前项目且与阶段一致；列表支持 `goal_id` 过滤 | P0 |
| B-04 | 阶段计划时间与完成条件草案 | `stages` 增加 `planned_start_at/planned_end_at/planned_duration_minutes`（可空）；Stage DTO 暴露 `completion_rule` JSONB 作为阶段完成条件草案（仅展示，不参与自动判定） | P1 |
| B-05 | 目标→学习内容关联 | 新建 `goal_contents`（goal_id, content_id, relation_type, sort_order）；或明确 v1 只通过任务关联，目标卡不展示内容 | P1 |
| B-06 | 里程碑→目标关联 | `milestones.goal_id UUID NULL`（可选）；不填时按阶段展示 | P1 |
| B-07 | 初始化进度持久化 | 可选新增 `project_setup_progress`（project_id, current_step, completed_steps, skipped_steps, updated_at）；若不做，v1 用 localStorage（本规格默认） | P2 |
| B-08 | AI 路线生成结构化补充信息 | 当前请求仅 `goal_description`（≤2000）；v1 前端拼接文本；后续可扩展 `learner_level/known_scope/constraints` | P2 |

**实施铁律**：B-01～B-03 未落地前，S1 只能实现单成果、S3 不能展示「预期成果/完成条件」输入、S4 不能按目标过滤任务。不得用假数据或禁用按钮伪装能力。

---

## 6. 逐页交互规格

### 6.0 P0 新建项目弹窗

**入口**：我的项目 → 右上角「新建项目」。

**布局**：沿用现有 `LrDialog`，标题「新建项目」，描述「创建一个新的学习项目，之后可以逐步完善。」

| 字段 | 类型 | 必填 | 规则 |
|---|---|---|---|
| 项目名称 | `LrInput` | 是 | trim 后 1–100 字；空值/全空格报错「请输入项目名称」 |
| 项目描述 | textarea | 否 | ≤2000 字；可留空 |
| 更多设置（折叠） | — | 否 | 默认收起；包含项目类型、项目优先级、截止日期；**开始日期后端暂无字段，v1 不展示** |

- 项目类型：study / skill_development / challenge / deliverable。
- 项目优先级：I1–I5，默认 I3。
- 截止日期：截止类型 none/soft/fixed + 日期；选择 fixed 时日期必填。
- 创建按钮：`创建项目`，loading 时禁用重复提交。
- 成功后：关闭弹窗 → `router.push('/projects/{id}/initialize?step=outcome')`。
- 失败：弹窗内错误，不清空已填字段。
- **不创建**阶段、目标、任务、学习内容。

**验收**

- [ ] 只填名称可成功创建项目，项目 `status=draft`。
- [ ] 创建后自动进入初始化成果步骤，URL 正确。
- [ ] 创建失败可重试且输入不丢失。
- [ ] 未填写名称时提交有可见错误，不发起请求。

---

### 6.1 S1 项目最终成果 `step=outcome`

**步骤标题**：项目最终成果
**主标题**：你希望通过这个项目达成什么？
**说明**：先确定最终方向，具体学习过程可以稍后规划。

**布局**

```
步骤 1 / 5
[成果卡 1]  [删除]
  成果名称（必填）
  成果类型 [升学/考试分数/技能/证书/自定义]
  目标日期
  说明
  ┌ 考研扩展（类型=升学时显示） ┐
  │ 考研年份  [2028]           │
  │ 目标院校  [可空·未确定]      │
  │ 目标专业  [可空·未确定]      │
  │ 报考类型  ○学硕 ●专硕 ○未确定 │
  │ 考试科目  [+ 添加科目]       │
  └────────────────────────────┘
[+ 添加最终成果]
```

**字段表**

| 字段 | 必填 | 规则 | 未确定处理 |
|---|---|---|---|
| 成果名称 | 是 | ≤300 字 | — |
| 成果类型 | 是 | 默认 `custom`；枚举见下 | — |
| 目标日期 | 否 | 日期 ≥ 今天或用户明确选择过去日期时二次确认 | 留空 |
| 成果说明 | 否 | ≤2000 字 | 留空 |
| 考研年份 | 类型=升学时 | 1900–2100 | 允许「未确定」 |
| 目标院校 | 否 | ≤200 字 | 显示 `未确定` 徽章，不补全 |
| 目标专业 | 否 | ≤200 字 | 显示 `未确定` 徽章 |
| 报考类型 | 否 | 学硕/专硕/未确定；默认未确定 | 保留未确定 |
| 考试科目 | 否 | 动态列表，每项名称 ≤100；可增删 | 允许空 |

成果类型枚举：`admission`（升学）、`score`（考试分数）、`skill`（技能）、`certificate`（证书）、`custom`（自定义）。

**交互状态**

| 状态 | 表现 |
|---|---|
| 初始 | 若已保存成果则回填；否则显示一张空成果卡 |
| 空成果 | 用户可直接填写第一张卡；删除最后一张后显示「至少添加一个成果，或选择暂时跳过」 |
| 保存中 | 主按钮 loading，禁止重复提交 |
| 保存失败 | 卡片下方错误 + 重试；不离开本页 |
| 跳过 | 「暂时跳过」文字按钮；二次确认「项目最终成果可以以后再补，确定跳过？」 |
| 离开 | 有未保存字段时提示保存草稿/直接退出/继续编辑 |

**接口**

- 目标态：`GET/POST /api/v1/projects/{pid}/outcomes`、`PATCH/DELETE /api/v1/projects/{pid}/outcomes/{oid}`（B-01）。
- 兼容现状：第一张成果映射 `PATCH /projects/{id}` 的 `outcome_title/outcome_description/outcome_target_at`；超过一张时若 B-01 未交付，显示「多成果能力未就绪」而不是静默丢弃。
- 保存成功：标记 `outcome` completed；跳 `?step=planning&substep=mode`。

**验收**

- [ ] 名称必填、长度限制、错误就近显示。
- [ ] 未确定院校/专业不被 AI 或前端补全；保存后重新读取仍为 `null`。
- [ ] 多成果可添加、编辑、删除，刷新后顺序与内容不变。
- [ ] 跳过可进入下一步，且项目概览显示「未设置最终成果」而不是伪造成果。
- [ ] 移动端单列展示，无横向滚动。

---

### 6.2 S2 阶段规划 `step=planning`

本主步骤包含三个内部状态：`substep=mode` 选择规划方式 → `substep=review` 审阅/编辑阶段 → 确认。步骤指示器仍显示「第 2 / 5 步」。

#### 6.2.1 `substep=mode` 如何制定项目规划

**主标题**：接下来，如何规划这个项目？
**说明**：你可以让 AI 帮助你搭建学习路线，也可以完全自主规划。

两个大卡片：

| 卡片 | 内容 | 行为 |
|---|---|---|
| AI 辅助生成规划（推荐徽章） | 「根据最终成果、目标时间和个人基础，生成阶段规划建议。」列出生成内容：学习阶段、阶段重点、时间建议、阶段完成条件草案 | 点击选中并展开补充信息；AI 不可用时禁用并提示 |
| 手动创建规划 | 「从空白规划开始，自行添加阶段、目标和里程碑。」 | 选中后直接进入 review 空列表 |

**AI 可用性**

- 页面加载调用 `GET /api/v1/ai/status`。
- `available=true`：卡片可点击，显示「AI 已就绪」。
- `available=false`：卡片置灰不可选，显示 `reason`；提供「去设置 AI 服务 →」，跳转 `/settings/ai?return=/projects/{id}/initialize?step=planning`。
- 配置检查中：卡片显示骨架，不允许提交。
- **不在本页填写 API Key / Base URL / 模型名。**

**补充信息（仅 AI 模式，默认收起）**

| 字段 | 类型 | 说明 |
|---|---|---|
| 当前基础 | 单选 | 零基础 / 有一定基础 / 已经学过 / 不确定（默认不确定） |
| 已开始学习的内容 | textarea | 可选，≤500 字 |
| 已知考试科目或学习范围 | textarea | 可选，≤1000 字 |
| 其他特殊约束 | textarea | 可选，≤500 字 |

不重复询问年份/院校/专业/报考类型/考试科目（已由 S1 收集）。

**动作**

- `上一步`：回 S1，已填成果保留。
- `保存并继续`（AI）：校验至少一个成果；调用 AI 生成；进入 loading 状态。
- `保存并继续`（手动）：若项目无 draft 路线，调用 `POST /projects/{pid}/roadmaps` 创建 `source=user` 的空 draft；跳 review。
- 生成中：当前页显示 `LrCard` 加载态，文案「AI 正在生成阶段规划，通常需要 10–60 秒」；提供「取消」按钮（前端 AbortController，不保证服务端已停止）。
- 生成失败：错误卡显示原因 + 「重试」+「切换手动规划」；已填补充信息保留。
- 生成成功：跳 `?step=planning&substep=review`。

**接口**

- `GET /api/v1/ai/status`
- `POST /api/v1/ai/roadmaps/generate`，请求：
  ```json
  {"project_id": "uuid", "goal_description": "拼接后的成果与补充信息文本（≤2000字）"}
  ```
- `POST /api/v1/projects/{pid}/roadmaps`（手动）

**验收**

- [ ] AI 未配置时，AI 卡禁用并给出可点击的全局设置入口。
- [ ] AI 生成失败不丢失补充信息，可重试或切换手动。
- [ ] 手动模式不依赖 AI，能创建空 draft 路线并进入阶段编辑。
- [ ] AI 生成返回的 draft 路线/阶段不自动 confirm；用户确认前项目执行仍以原状态为准。

#### 6.2.2 `substep=review` 阶段草案审阅/编辑

**主标题**：`{项目名} · 学习阶段规划`
**徽章**：`AI 生成草案` / `手动规划`
**说明**：检查名称、顺序和时间；确认后阶段规划才生效。

**规划依据（仅 AI）**：折叠区展示「目标年份、已提供的院校专业信息、用户基础及可用时间；未提供的信息不会被当作已知事实」；列出被推断/待确认项（黄色提示），不把推测写为事实。

**阶段时间轴列表**

每张阶段卡：

| 区块 | 内容 |
|---|---|
| 序号 | 01 / 02 …（按 sequence_no） |
| 名称 | 可编辑；≤100 字 |
| 描述 | 可编辑；≤500 字 |
| 阶段时间 | 计划开始/结束日期（B-04 未落地前仅显示「时间待确认」）；预计时长（可选） |
| 当前阶段 | 单选项「设为当前阶段」；同一时刻只有一个 |
| 操作 | 编辑 / 上移 / 下移 / 删除（确认） |

- 列表底部「+ 添加阶段」：在末尾追加空阶段，自动进入编辑。
- 「重新生成」（仅 AI）：二次确认「会生成一份新草案，当前修改会保留为旧草案用于对比」；展示差异视图（新增/删除/改名/顺序变化/时间变化）；用户选择「采用新草案」或「保留当前」。
- 重新生成不得静默覆盖已确认阶段；若路线已确认（active），仅允许走「修改规划」流程（见 §8 特殊场景），不直接重生成。

**阶段编辑抽屉**

| 字段 | 必填 | 规则 |
|---|---|---|
| 阶段名称 | 是 | 1–100 字 |
| 阶段描述 | 否 | ≤500 字 |
| 计划开始日期 | 否 | 日期；需 B-04 |
| 计划结束日期 | 否 | ≥开始日期；需 B-04 |
| 预计时长 | 否 | 正整数 + 单位（天/周）；可后补 |
| 阶段完成条件草案 | 否 | 文本列表；仅草案，不参与判定 |

保存策略：字段修改即调用 `PATCH /projects/{pid}/roadmaps/{rid}/stages/{sid}`；新增调用 `POST`；删除调用 `DELETE`（二次确认）。

**确认阶段规划**

- 校验：
  1. 至少一个阶段；
  2. 阶段名称均非空；
  3. 顺序连续（前端自动重排）；
  4. 已选择「当前阶段」（默认选中第一个未完成阶段，但用户可改）。
- 调用 `POST /projects/{pid}/roadmaps/{rid}/confirm`。
- 若选中的当前阶段为 `pending`，调用 `POST .../stages/{sid}/start` 使其变为 `active`；若项目已有 `active` 阶段且无法直接切换，提示「当前已有进行中的阶段，请先完成或跳过它，再设置新的当前阶段」，不强制修改历史阶段。
- 成功后标记 `planning` completed；跳 `?step=stage-goals`。
- 失败：保留草案，错误提示，不前进。

**验收**

- [ ] AI 草案中阶段名称/描述可改、顺序可调、可增删。
- [ ] 当前阶段唯一且必选；确认后路线为 `active`，当前阶段为 `active`。
- [ ] 确认前关闭页面再回来，草案仍在（draft 已即时保存）。
- [ ] 重新生成有差异对比，不静默覆盖。
- [ ] 后端未支持阶段日期时，界面显示「时间待确认」，不显示假日期。

---

### 6.3 S3 当前阶段目标 `step=stage-goals`

**步骤标题**：当前阶段目标
**主标题**：先完善当前阶段
**说明**：选择阶段，为它设定具体的学习目标。其他阶段可以稍后完善。

**布局**

```
┌── 项目阶段 ──┬──────── 当前阶段目标 ────────┐
│ 前期准备     │ 基础学习阶段        [编辑中]     │
│ 基础学习 ●当前│ 本阶段需要取得哪些学习成果？      │
│ 强化学习     │ ┌ 目标一 ─────────────────┐ │
│ 冲刺复习     │ │ 名称 / 描述               │ │
│              │ │ 预期成果                  │ │
│              │ │ 完成条件（3 条）           │ │
│              │ │ 关联内容（2） [编辑]       │ │
│              │ └─────────────────────────┘ │
│              │ [+ 添加阶段目标]             │
│              │ [稍后完善其他阶段]           │
└──────────────┴─────────────────────────────┘
```

- 左栏宽度约 220px，阶段按顺序排列；当前阶段品牌绿高亮；已完成阶段显示完成徽章；未开始阶段灰色。
- 切换阶段只切换右栏，不丢失已保存目标。
- 右栏目标卡支持编辑、删除（确认）。

**目标编辑抽屉 `LrDrawer`**

| 字段 | 必填 | 规则 | 现状 |
|---|---|---|---|
| 目标名称 | 是 | 1–200 字 | 支持 |
| 目标描述 | 否 | ≤1000 字 | 支持 |
| 预期成果 | 否 | ≤1000 字 | 需 B-02 |
| 完成条件 | 建议必填 | 动态列表，每条 ≤300 字；至少 1 条才允许「保存并继续」；保存草稿可空 | 需 B-02 |
| 关联学习内容 | 否 | 打开 `ContentLinkDrawer`；显示已关联数量 | 需 B-05 |
| 目标日期 | 否 | 日期 | 支持 `target_at` |

- 目标类型固定为阶段目标（`performance`），不显示「成果型/完成型」下拉，避免与项目最终成果混淆。
- 完成条件说明文案：「完成条件用于判断目标是否达成，不强制使用百分比。」
- 保存：`POST /goals` 或 `PATCH /goals/{gid}`，请求包含 `stage_id`；成功后刷新目标列表，抽屉关闭。
- 失败：抽屉保持打开，字段下方错误，不丢失输入。

**完成条件的数据结构（B-02 目标态）**

```json
{
  "expected_result": "系统掌握高等数学基础",
  "completion_criteria": [
    "完成指定知识范围的学习",
    "完成相应练习",
    "通过阶段测试"
  ],
  "evidence_required": true
}
```

存放在 `project_goals.target_definition`，由后端校验类型与长度。

**动作**

- `保存并继续`：至少当前阶段保存一个目标，或选择「跳过此步」。
- `稍后完善其他阶段`：不结束步骤，仅切换/提示；允许以后从规划页补目标。
- `跳过此步`：标记 skipped，跳 S4；项目概览显示「当前阶段暂无目标」。

**验收**

- [ ] 目标必须归属阶段；切换阶段后新增目标自动带当前 `stage_id`。
- [ ] 目标抽屉保存失败不关闭、不丢输入。
- [ ] 完成条件可增删排序，界面不强迫百分比。
- [ ] 跳过目标步骤后仍可在规划页创建目标。
- [ ] B-02 未落地时，不展示「预期成果/完成条件」假输入项（只显示名称/描述/日期）。

---

### 6.4 S4 任务拆解与执行准备 `step=tasks`

**步骤标题**：任务拆解
**主标题**：把阶段目标拆解为行动
**说明**：任务应该直接服务于目标，而不是为了填满项目而大量创建。

**布局：三栏**

```
┌ 阶段目标 ─┬ 里程碑 ────────┬ 学习任务 ─────────────┐
│ 高数基础  │ 函数与极限完成   │ [输入任务名称…] [添加]   │
│ ●已选择   │ 导数与微分完成   │ 学习极限基本概念  待开始 │
│ 英语词汇  │ [+ 添加里程碑]   │ 练习极限计算      待开始 │
└──────────┴────────────────┴────────────────────────┘
```

- 左栏：当前阶段全部 active 目标；点击筛选右侧任务与中间里程碑。
- 中栏：当前阶段/所选目标的里程碑。里程碑是可选能力；空态提供「添加里程碑」与「跳过里程碑」。
- 右栏：任务列表 + 快速创建行。
- 移动端：三栏折叠为“目标选择 → 里程碑 → 任务”的纵向分段。

**快速创建任务**

- 默认仅一个名称输入 + 「添加」。
- 自动继承：`stage_id = 当前阶段`、`goal_id = 选中目标`（B-03）、`milestone_id = 当前选中里程碑（可空）`。
- 初始状态：`todo`（待开始），前端不显示状态下拉。
- 创建成功：清空输入，任务追加到列表，聚焦回输入框。
- 名称必填 1–200 字；失败行内错误。

**更多设置（展开）**

| 字段 | 说明 |
|---|---|
| 描述 | ≤1000 字 |
| 所属阶段 | 默认当前阶段；只读或可选择当前阶段内 |
| 关联目标 | 默认选中目标；可切换当前阶段目标 |
| 里程碑 | 可选，当前阶段/目标下 |
| 优先级 | I1–I5，默认 I3 |
| 预计时长 | 分钟，>0，可选 |
| 截止日期 | 可选 |
| 学习内容 | 打开 `ContentLinkDrawer` |

**里程碑添加**

- 字段：标题（必填 ≤200）、描述（可选 ≤1000）、所属阶段（当前阶段）、关联目标（可选，需 B-06）。
- 保存调用 `POST /projects/{pid}/milestones`；成功后刷新中栏。

**学习内容关联抽屉 `ContentLinkDrawer`**

- 打开场景：目标编辑、任务更多设置、任务列表行内「关联内容」。
- 内容：
  - 搜索框：搜索全局学习内容（`GET /learning-contents?q=`），防抖 300ms。
  - 已有内容列表：显示标题、类型、是否已在当前项目。
  - 选择后：若未加入项目，先 `POST /project-contents`（`project_id, content_id`）；再加入任务 `POST /projects/{pid}/tasks/{tid}/contents`（`project_content_id`）。
  - 目标关联：若 B-05 已交付，调用目标内容关联接口；未交付时目标抽屉不显示此入口。
  - 「创建新的学习内容」：弹出简易创建（标题/类型/描述），`POST /learning-contents` 成功后自动选中并加入项目；避免重复创建时展示相似提示。
  - 解除关联：任务只需 `DELETE task contents/{project_content_id}`；项目内容是否移除需单独确认「仅解除本任务 / 同时从项目移除」；**永不删除全局学习内容**。
- 空态：未搜索到内容时显示「创建新的学习内容」按钮。
- 确认关联：抽屉底部「确认关联」批量提交本次选择；已选项显示勾选。

**动作**

- `保存并继续`：至少创建一个任务，或跳过。
- `跳过此步`：标记 skipped，跳 S5；完成页显示「未创建任务」。
- 任务未创建时不允许直接进入 S5？允许跳过并直接完成页（S5 无任务则只能稍后安排）。

**验收**

- [ ] 快速创建只填名称即可成功，自动带 stage_id/goal_id（B-03 后）。
- [ ] 任务初始状态为 `todo`。
- [ ] 里程碑可选；不创建里程碑不影响任务创建。
- [ ] 内容关联复用全局内容，解除关联不删除全局内容。
- [ ] 三栏在 1024px 不挤压，390px 纵向排列。

---

### 6.5 S5 第一次学习 `step=first-schedule`

**步骤标题**：第一次学习
**主标题**：准备开始学习了吗？
**说明**：从刚创建的学习任务中选择一项，安排第一次学习。

**布局**

```
选择学习任务
  ○ 学习函数极限基本概念   基础学习 / 高等数学基础
  ○ 练习极限计算           基础学习 / 高等数学基础

安排时间
  学习日期 [2026-12-04]
  预计学习时长 [60] 分钟
  具体开始时间 [可选]
  ☐ 暂不指定，放入今日待安排列表

每日可学习时间预算是用户级设置，可以按日期调整；本安排不会修改其他日期的预算。
```

**字段**

| 字段 | 必填 | 默认 | 规则 |
|---|---|---|---|
| 学习任务 | 是 | 第一个未开始任务 | 仅显示 S4 创建且 status=todo 的任务；显示阶段/目标路径 |
| 学习日期 | 是 | 今天（Asia/Shanghai） | 日期；允许过去日期时二次确认 |
| 预计时长 | 是 | 60 | 15–480 分钟，步进 15 |
| 具体开始时间 | 否 | 空 | time；填写后结束时间 = 开始 + 时长（只读展示） |
| 放入今日待安排列表 | 否 | 未勾选 | 勾选后 `starts_at=null`，仍创建活动 |

**动作**

- `创建学习安排`：
  - 调用 `POST /api/v1/scheduled-activities`：
    ```json
    {
      "scheduled_date": "2026-12-04",
      "planned_minutes": 60,
      "activity_type": "task",
      "task_id": "uuid",
      "project_id": "uuid",
      "starts_at": "2026-12-04T19:00:00+08:00"
    }
    ```
  - `starts_at` 为空时省略或 null；不传 `ends_at`，由后端根据计划时长/时间推导（若后端支持）。
  - 成功后跳 `?step=completed`；toast「已安排第一次学习」。
- `稍后安排`：不创建活动，标记 `first-schedule` skipped，跳完成页；完成页显示「尚未安排第一次学习」。
- 没有任务：显示空态「还没有可安排的学习任务」+「返回任务拆解」；允许「稍后安排」结束向导。
- 失败：保留表单，错误提示；不创建 LearningSession。

**验收**

- [ ] 创建成功生成 `ScheduledActivity(status=scheduled)`，不生成 `LearningSession`。
- [ ] 未配置每日学习预算不阻塞创建。
- [ ] 勾选「今日待安排」时 `starts_at` 为空且活动仍出现在今日计划。
- [ ] 跳过不产生脏数据。

---

### 6.6 完成页 `step=completed`

**主标题**：项目准备完成
**说明**：你的项目已经建立了基本学习规划，接下来可以开始执行。

**汇总卡（全部取真实查询）**

| 区块 | 内容 |
|---|---|
| 项目最终成果 | 主成果标题 + 年份/院校/专业（未确定字段显示「未确定」） |
| 项目阶段 | 阶段列表，标注「当前阶段」与「已建立」 |
| 当前阶段配置 | 目标数 / 里程碑数 / 任务数 |
| 第一次学习安排 | 任务标题、日期、时长、状态；未安排显示「尚未安排」 |
| 尚未完成的设置 | 其他阶段目标、更多学习内容关联、每周投入保障等 |

- 数字来自 `GET /projects/{pid}/goals`、`/milestones`、`/tasks`、`/scheduled-activities` 汇总；为 0 时显示 0，不伪造进度。
- 主按钮：`进入项目工作空间`。
  - 若项目 `status=draft`，调用 `POST /projects/{id}/activate`；
  - 成功后清除 `localStorage` 初始化进度；
  - `router.push('/projects/{id}')`。
- 次按钮：`继续完善` → 返回 `?step=stage-goals`（或项目设置）。
- 进入后项目概览立即显示已有内容，不出现空白仪表盘。

**验收**

- [ ] 汇总数字与后端真实数据一致（可重复查询验证）。
- [ ] 进入后项目状态为 `active`，概览显示当前阶段、目标、任务与首次安排。
- [ ] 未完成步骤有明确提示但不禁用进入按钮。

---

### 6.7 项目概览落地要求（`/projects/:projectId`）

初始化完成后改造现有 `RebuildProjectDetailPage.vue`，至少包含：

1. 项目头部：面包屑、项目名、状态、项目设置入口。
2. 项目最终成果摘要（主成果 + 年份）。
3. 统计条：当前阶段、待完成任务、累计学习、待复习——全部真实数据；无学习记录时显示 `0h`。
4. 当前阶段卡：阶段名、状态、阶段目标列表、「进入阶段详情 →」（跳 `/projects/:id/goals`）。
5. 近期学习任务：最多 5 条，显示任务名、阶段/目标、状态；「开始学习」为醒目的品牌绿主按钮，跳 `/projects/:id/execute?task_id={taskId}`（现有执行页已支持 `task_id`）。
6. AI 助手卡：说明可分析项目/调整规划/拆解任务；跳 `/assistant?project_id={projectId}`。
7. 初始化未完成时顶部提示条「初始化尚未完成 · 继续初始化 →」。
8. 空态：无任务时「创建第一个任务」；无目标时「去规划」；不显示假的进度、复习或学习记录。

---

## 7. 组件与代码组织（按现有 `rebuild` 结构）

> 现有前端没有 `modules/project` 目录，全部页面位于 `frontend/src/rebuild/`。本规格遵循现有结构，不混用用户示例中的 `modules/` 目录，除非后续统一迁移。

```
frontend/src/rebuild/
├── pages/
│   └── RebuildProjectSetupPage.vue          # 初始化壳：读取路由/进度，渲染布局与当前 step 组件
├── components/
│   ├── setup/
│   │   ├── ProjectSetupLayout.vue           # 顶部上下文 + stepper + 内容 slot + 底部操作条
│   │   ├── ProjectSetupStepper.vue          # 5 步指示器
│   │   ├── ProjectSetupFooter.vue           # 上一步/跳过/保存并继续/自动保存状态
│   │   ├── ProjectBasicForm.vue             # 创建弹窗内容（可复用现有弹窗）
│   │   ├── OutcomeStep.vue                  # S1 成果
│   │   ├── PlanningModeStep.vue             # S2.1 方式选择 + 补充信息
│   │   ├── StagePlanReviewStep.vue          # S2.2 时间轴 + 编辑抽屉 + 重新生成 Diff
│   │   ├── StageGoalEditorStep.vue          # S3 左阶段右目标
│   │   ├── GoalEditDrawer.vue               # 目标编辑抽屉
│   │   ├── TaskBreakdownStep.vue            # S4 三栏
│   │   ├── MilestoneEditDrawer.vue          # 里程碑编辑
│   │   ├── ContentLinkDrawer.vue            # 内容搜索/复用/创建/关联
│   │   ├── FirstScheduleStep.vue            # S5 安排
│   │   └── ProjectSetupSummary.vue          # 完成页
│   └── （复用）LrCard/LrButton/LrInput/LrSelect/LrDrawer/LrDialog/LrBadge/LrEmptyState/LrErrorState
├── composables/
│   ├── useProjectSetup.ts                   # 进度、步骤跳转、localStorage、完成判定
│   └── useProjectSetupData.ts               # 各步骤数据加载/保存封装（可选拆分）
├── types/
│   └── project-setup.ts                     # ProjectSetupStep/Progress/OutcomeDraft/StageDraft 等
└── router/index.ts                          # 新增 /projects/:projectId/initialize 路由
```

职责边界：

- `RebuildProjectSetupPage.vue` 只负责路由解析、项目加载、步骤渲染；不直接堆表单逻辑。
- 每个 Step 组件拥有自己的表单状态与保存动作，通过 `useProjectSetup` 推进步骤。
- `ContentLinkDrawer` 是共享能力，S3/S4 共用；不重复实现搜索/创建逻辑。
- 所有 API 调用放 `frontend/src/api/*.ts`（新增 `projectOutcomes.ts` 或在 `projects.ts` 扩展；`goalContents.ts`；`projectSetup.ts` 如需）。

---

## 8. 特殊交互矩阵

| 场景 | 前端处理 |
|---|---|
| 用户不知道最终院校 | 院校/专业留空显示「未确定」；不阻断保存；AI 输入中标记未知，不让 AI 补全为事实 |
| 没有配置 AI 模型 | AI 卡禁用 + 「去设置 AI 服务」；手动规划始终可用 |
| AI 生成失败/超时 | 保留补充信息；显示重试 + 切换手动；不创建半成品阶段 |
| 用户不想规划全部阶段 | 允许只创建当前阶段；其他阶段以后从规划页添加 |
| 用户暂时不想创建目标 | S3「跳过此步」；完成页提示「当前阶段暂无目标」 |
| 用户只想快速开始 | 创建项目后直接跳过 S1–S4，或在 S5 直接创建一条任务并安排（允许“先创建一条任务”快捷路径） |
| 用户中途离开 | 已确认数据已落库；当前步骤与未提交草稿 localStorage；重新进入恢复 |
| 用户重新生成规划 | 生成新 draft；展示与当前草案差异；用户选择采用/保留，不静默覆盖 |
| 用户调整已经开始阶段 | 只更新后续计划；不修改/删除历史 LearningSession；界面提示「历史学习记录不会改变」 |
| 网络失败/409 | 保留表单、显示错误和重试；不重置已保存数据 |
| 多标签页编辑 | storage 事件提示冲突；以后端最新数据为准，避免互相覆盖 |
| 项目已 active 后再次进入初始化 | 只读查看完成页/进度，不重复创建；提供「修改规划」入口 |
| 权限/项目不存在 | 错误页 + 返回项目列表；不泄露其他用户项目信息 |
| AI 返回空/结构异常 | 后端已 502 不落库；前端提示重试/手动；不展示半截数据 |

---

## 9. 接口清单（前端调用视角）

### 9.1 初始化必需

| # | 方法 | 路径 | 用途 | 请求关键字段 | 成功 |
|---|---|---|---|---|---|
| 1 | POST | `/api/v1/projects` | 创建项目 | name, description?, project_type?, importance_level?, deadline_type?, deadline_at? | ProjectItem（draft） |
| 2 | PATCH | `/api/v1/projects/{id}` | 更新项目/单成果兼容 | outcome_title?, outcome_description?, outcome_target_at?, ... | ProjectItem |
| 3 | GET | `/api/v1/projects/{id}` | 读取项目上下文 | — | ProjectItem |
| 4 | POST | `/api/v1/projects/{id}/activate` | 完成页激活 | — | ProjectItem |
| 5 | GET | `/api/v1/ai/status` | AI 可用性 | — | `{available, model, reason}` |
| 6 | GET | `/api/v1/ai/config` | 判断是否配置 | — | AiConfig（脱敏） |
| 7 | POST | `/api/v1/ai/roadmaps/generate` | AI 生成草案 | project_id, goal_description | `{roadmap, stages, model, generated_at}` |
| 8 | GET | `/api/v1/projects/{pid}/roadmaps` | 读取已有路线 | — | RoadmapListData |
| 9 | POST | `/api/v1/projects/{pid}/roadmaps` | 手动创建空 draft | source=user, change_summary? | RoadmapItem |
| 10 | POST | `/api/v1/projects/{pid}/roadmaps/{rid}/confirm` | 确认阶段规划 | — | RoadmapItem（active） |
| 11 | GET/POST | `/api/v1/projects/{pid}/roadmaps/{rid}/stages` | 阶段列表/新增 | name, description?, sequence_no? | StageItem |
| 12 | PATCH/DELETE | `.../stages/{sid}` | 修改/删除阶段 | name?, description?, sequence_no? | StageItem |
| 13 | POST | `.../stages/{sid}/start` | 设当前阶段 | — | StageItem |
| 14 | GET/POST | `/api/v1/projects/{pid}/goals` | 目标列表/创建 | title, description?, stage_id, target_definition? | GoalItem |
| 15 | PATCH/DELETE | `/api/v1/projects/{pid}/goals/{gid}` | 目标修改/删除 | title?, description?, stage_id?, target_definition? | GoalItem |
| 16 | GET/POST | `/api/v1/projects/{pid}/milestones` | 里程碑列表/创建 | stage_id, title, description? | MilestoneItem |
| 17 | PATCH/DELETE | `/api/v1/projects/{pid}/milestones/{mid}` | 里程碑修改/删除 | title?, description?, status? | MilestoneItem |
| 18 | GET/POST | `/api/v1/projects/{pid}/tasks` | 任务列表/创建 | title, description?, stage_id?, milestone_id?, goal_id?（B-03） | TaskItem |
| 19 | PATCH/DELETE | `/api/v1/projects/{pid}/tasks/{tid}` | 任务修改/删除 | title?, description?, stage_id?, goal_id?, priority?, estimated_minutes?, due_at? | TaskItem |
| 20 | GET | `/api/v1/learning-contents` | 搜索全局内容 | q, content_type? | ContentListData |
| 21 | POST | `/api/v1/learning-contents` | 创建新内容 | title, content_type, description? | ContentCreateData |
| 22 | GET/POST | `/api/v1/project-contents` | 项目内容列表/加入 | project_id, content_id | ProjectContentItem |
| 23 | GET/POST/DELETE | `/api/v1/projects/{pid}/tasks/{tid}/contents` | 任务内容关联 | project_content_id, relation_type? | TaskContentItem |
| 24 | POST | `/api/v1/scheduled-activities` | 创建首次安排 | scheduled_date, planned_minutes, activity_type=task, task_id, project_id, starts_at? | ScheduledActivity |
| 25 | GET | `/api/v1/scheduled-activities` | 完成页汇总 | project_id, from, to | ScheduledActivityListData |
| 26 | GET/PUT | `/api/v1/daily-goals/{date}` | 读取/写入每日预算（可选展示） | target_minutes | DailyGoal |

### 9.2 需新增（B-01～B-05）

| 方法 | 路径 | 用途 |
|---|---|---|
| GET/POST | `/api/v1/projects/{pid}/outcomes` | 多成果列表/创建 |
| PATCH/DELETE | `/api/v1/projects/{pid}/outcomes/{oid}` | 成果修改/删除 |
| GET/POST/DELETE | `/api/v1/projects/{pid}/goals/{gid}/contents` | 目标内容关联（B-05） |

---

## 10. 实施顺序与验收

### 10.1 实施批次

| 批次 | 内容 | 前置 |
|---|---|---|
| P0-0 | 后端 B-01/B-02/B-03：`project_outcomes`、目标 `target_definition` 暴露、任务 `goal_id`；同步 OpenAPI/Migration/测试 | 无 |
| P0-1 | 创建弹窗改造 + `RebuildProjectSetupPage` 壳 + 路由 + `useProjectSetup` + S1 成果 | P0-0 |
| P0-2 | S2 手动阶段规划完整闭环（创建 draft、阶段 CRUD、确认、当前阶段） | P0-0 |
| P0-3 | S3 当前阶段目标（含完成条件/抽屉） + S4 任务拆解（含 `goal_id`） | P0-0 |
| P1-1 | S2 AI 规划（status 检查、生成、失败重试、重新生成 Diff） | P0-2 |
| P1-2 | 内容关联抽屉（任务/目标） + 里程碑 | B-05/B-06 |
| P1-3 | S5 第一次学习 + 完成页汇总 + 项目概览改造 | P0-1～P0-3 |
| P2 | 初始化进度后端持久化、跨设备恢复、移动端打磨 | 全部 |

### 10.2 端到端验收剧本「28考研」

1. 我的项目 → 新建项目，只填「28考研」→ 创建成功，进入 `/initialize?step=outcome`。
2. S1 添加成果「考取目标院校计算机相关专业硕士」，年份 2028，院校/专业留空 → 保存；刷新后数据仍在，未确定字段仍为空。
3. S2 选择「手动创建规划」（或 AI 可用时选 AI）→ 创建 4 个阶段：前期准备、基础学习、强化学习、冲刺复习 → 调整顺序、选「基础学习」为当前阶段 → 确认。
4. 断言：路线 `active`，当前阶段 `active`，其余 `pending`；刷新恢复 `step=stage-goals`。
5. S3 为「基础学习」创建 2 个目标，各含 3 条完成条件 → 保存；切换阶段再切回，数据不丢。
6. S4 为每个目标快速创建 2–3 个任务（仅名称）→ 任务状态均为 `todo`，`stage_id` 正确；可选创建 1 个里程碑。
7. S5 选择一个任务，日期今天，时长 60 分钟 → 创建安排。
8. 完成页显示：成果 1、阶段 4、当前阶段、目标 2、任务 4–6、首次安排 1；数字与 API 查询一致。
9. 点击「进入项目工作空间」→ 项目 `active`；概览显示当前阶段、目标、任务与首次安排；点击「开始学习」→ `/execute?task_id=...` 且执行页带入任务。
10. 清理验收数据；不产生 `LearningSession`。

### 10.3 非功能验收

- [ ] 桌面 1440×1000、1024×768、移动 390×844：0 横向溢出、0 控制台错误、0 4xx/5xx。
- [ ] 全流程键盘可操作；焦点可见；抽屉/弹窗焦点锁定。
- [ ] 所有保存失败均有就地错误与重试，不清空输入。
- [ ] 刷新/关闭/重新进入：已确认数据不丢，当前步骤恢复。
- [ ] `vue-tsc`、`eslint src tests`、`vitest`、`vite build` 全通过。
- [ ] 新增组件测试覆盖：步骤推进、localStorage 恢复、成果必填、目标阶段归属、任务默认状态。
- [ ] 不产生假数据：无学习记录时概览显示 0/空态；AI 未配置时禁用 AI 选项。

---

## 11. 开放决策（需产品确认后才能进入实施）

1. **多最终成果是否作为 v1.0 强制项**：本文档按“支持多个”冻结；若不改后端，只能实现单成果，需明确降级范围。
2. **目标「预期成果/完成条件」是否强制**：本文档建议至少 1 条完成条件才能保存并继续；若产品希望完全可选，可放宽为提示。
3. **目标与学习内容关联是否首版必须**：已落地 `goal_contents`（迁移 0031），S3 目标卡支持关联/解除全局学习内容。
4. **初始化进度是否跨设备恢复**：已落地 `project_setup_progress`（迁移 0032），后端为正式进度来源，localStorage 仅作离线缓存。
5. **阶段计划日期字段**：已落地 `planned_start_at/planned_end_at/planned_duration_minutes/completion_rule`（迁移 0031）。
6. **项目开始日期**：当前 `learning_projects` 无 start_at；创建弹窗更多设置首版不显示该字段。

---

## 12. 交付物边界

- 本文档只冻结交互与接口规格；不修改前端/后端代码。
- 实施阶段必须按 §10.1 的顺序推进，每一步完成后同步更新 `docs/接口契约/openapi.yaml`、对应模块设计与本规格的「实现状态」。
- 任何与本文档冲突的实现变更，先更新本文档并记录决策，再进入编码。
---

## 13. 实施状态（2026-12-05）

### 已完成

- 后端 B-01：`project_outcomes` 多成果表 + CRUD API（迁移 0030），第一条 active 成果同步 `learning_projects.outcome_*` 兼容字段。
- 后端 B-02：`project_goals.target_definition` JSONB 已暴露到 Goal DTO 与创建/更新 API，并校验 `expected_result`、`completion_criteria[]`、`evidence_required`。
- 后端 B-03：`learning_tasks.goal_id`（迁移 0030）+ 创建/更新/列表过滤；目标阶段一致性校验，缺省阶段时继承目标阶段。
- 后端 B-04：`stages` 计划开始/结束、预计时长、`completion_rule` 草案已进 API（迁移 0031）；S2 阶段卡可编辑时间与完成条件草案。
- 后端 B-05：`goal_contents` 关联表与目标内容 API（迁移 0031）；目标卡支持关联/解除全局学习内容。
- 后端 B-06：`milestones.goal_id`（迁移 0031）+ 创建/更新校验目标阶段一致；S4 里程碑自动关联当前阶段目标。
- 后端 B-07：`project_setup_progress`（迁移 0032）+ GET/PUT API；初始化步骤与完成/跳过状态以服务端为正式来源，localStorage 仅作缓存。
- 前端：创建弹窗简化为名称 + 描述，创建后进入 `/projects/:projectId/initialize?step=outcome`。
- 前端：初始化壳、5 步 stepper、固定底部操作条、localStorage 步骤恢复。
- 前端 S1：多最终成果编辑（含考研年份/院校/专业/报考类型/考试科目的未确定语义）；未提交表单草稿可跨会话恢复。
- 前端 S2：AI/手动规划方式选择、AI 状态检查与配置引导、阶段草案增删改/排序/当前阶段、确认后激活；支持重新生成并展示新增/删除差异。
- 前端 S3：当前阶段目标左阶段右目标布局、目标编辑抽屉、预期成果与完成条件。
- 前端 S4：目标/里程碑/任务三栏；任务只填名称即可创建并继承 `goal_id/stage_id`；任务内容关联抽屉；AI 批量拆解任务草案（确认后才创建）。
- 前端 S5：选择任务、日期/时长/具体时间或今日待安排，创建 `ScheduledActivity`。
- 完成页：真实汇总 + 激活项目 + 清空进度 + 进入工作空间。
- 项目概览与项目列表：未完成初始化提示/继续初始化入口；概览开始学习携带 `task_id`。
- 项目分析：项目级计划 / 实际投入对比（计划时长、实际时长、差异、完成率）。
- 项目设置：AI 优先级建议（只读建议，用户确认后才填入重要程度）。
- 验收：后端集成测试 `project_setup_flow` 6/6；前端 `vue-tsc`/ESLint/Vitest 通过；「28考研」桌面与移动端端到端断言全 PASS；AI 任务拆解、项目级计划分析、错误中文化、草稿恢复、AI 优先级建议均完成真实链路验证。

### 未完成 / 下一批

| 项 | 说明 |
|---|---|
| 无 | 初始化向导范围内的前端可落地项与所需后端 / AI 契约均已完成 |