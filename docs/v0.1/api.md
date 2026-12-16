# V0.1 REST API 契约（草案）

> 状态：实施设计草案（2026-12-16）  
> 依据：[V0.1 MVP 冻结范围](../mvp.md)、[数据模型](data-model.md)、[系统设计文档](../design.md)  
> 基础路径：`/api/v1`。本文档描述 V0.1 PoC 要实现的接口；PostgreSQL 约束与派生口径以[数据模型](data-model.md)为准。

## 1. 通用约定

- 请求/响应体为 `application/json; charset=utf-8`；AI 对话接口的响应为 `text/event-stream`。
- JSON 字段使用 `camelCase`；枚举值为小写蛇形（如 `task_count`）。
- ID 为 UUID 字符串；时间戳为 RFC3339 UTC 字符串；业务日期为 `YYYY-MM-DD`（学习日，按账户时区 + 04:00 分界）。
- V0.1 不做分页；列表接口直接返回完整 `items` 数组。
- V0.1 不做 ETag/乐观锁；编辑冲突按最后写入生效（单用户 PoC 范围）。
- 不提供删除项目、目标、任务、记录接口；知识库文档可删，空文件夹可删；计划项可取消。
- 所有资源访问都按当前会话归属校验。访问他人资源返回 `404 not_found`；请求体/参数不合法返回 `400 validation_error`。

### 1.1 认证与 CSRF

- 注册或登录成功后，服务端设置 Cookie：
  - 名称：`learna_session`
  - 属性：`HttpOnly; SameSite=Lax; Path=/; Max-Age=2592000`（30 天）；生产环境必须带 `Secure`，本地 HTTP 开发可通过配置关闭 `Secure`。
  - Cookie 值为随机 token；数据库仅存其 SHA-256。
- 除 `POST /auth/register`、`POST /auth/login` 外，所有非 `GET/HEAD/OPTIONS` 请求必须带请求头 `X-CSRF-Token`，其值为当前会话的 `csrfToken`（登录/注册/`GET /auth/me` 的响应体返回）。
- `GET /auth/me` 返回当前用户、CSRF token 与当前学习日。前端用它在页面刷新后恢复会话。
- 未登录或会话过期返回 `401 unauthorized`，前端清除本地会话并跳转登录页。
- CORS：V0.1 只支持同源部署或 Vite 开发代理，不开放跨域 Cookie。

### 1.2 错误格式

```json
{
  "error": {
    "code": "validation_error",
    "message": "请求参数不合法",
    "details": [
      { "field": "entries[0].minutes", "message": "必须大于 0" }
    ],
    "requestId": "req_..."
  }
}
```

| HTTP | code | 用途 |
|---|---|---|
| 400 | `validation_error` | 字段缺失、类型/范围错误、非法日期/时区 |
| 401 | `unauthorized` | 未登录或会话过期 |
| 401 | `invalid_credentials` | 登录邮箱或密码错误（不区分具体原因） |
| 403 | `csrf_failed` | CSRF token 缺失或不匹配 |
| 403 | `forbidden` | 已登录但操作不允许 |
| 404 | `not_found` | 资源不存在，或不属于当前用户 |
| 409 | `email_taken` | 注册邮箱已存在 |
| 409 | `task_already_planned` | 任务已有未取消/未完成的计划项 |
| 409 | `task_completed` | 任务已完成，不能再计划 |
| 409 | `plan_item_not_editable` | 计划项不是 `planned` 状态 |
| 409 | `folder_not_empty` | 文件夹仍有子文件夹或文档 |
| 409 | `folder_name_taken` | 同一父文件夹下重名 |
| 409 | `ai_excluded` | 项目已开启“不参与 AI”，禁止 AI 请求 |
| 502 | `ai_provider_error` | AI 服务调用失败 |
| 502 | `ai_parse_failed` | AI 解析结果校验失败 |
| 503 | `ai_not_configured` | 未配置 AI provider |

## 2. 资源类型

以下为响应体形状（TS 风格）。请求体字段在 3.x 各接口中单独列出。

```ts
type UUID = string;
type ISODateTime = string; // RFC3339 UTC
type LearningDate = string; // YYYY-MM-DD

interface User {
  id: UUID;
  email: string;
  displayName: string;
  timezone: string; // IANA
  createdAt: ISODateTime;
  updatedAt: ISODateTime;
}

interface SessionResponse {
  user: User;
  csrfToken: string;
  currentLearningDate: LearningDate;
}

interface AccountResponse {
  user: User;
  currentLearningDate: LearningDate;
}

type ProjectStatus = 'active' | 'paused' | 'completed' | 'archived';

interface Project {
  id: UUID;
  name: string;
  description: string;
  status: ProjectStatus;
  aiExcluded: boolean;
  createdAt: ISODateTime;
  updatedAt: ISODateTime;
}

interface GoalProgress {
  percent: number;          // 0..100
  done: number | null;      // 仅 task_count
  total: number | null;     // 仅 task_count
}

interface Goal {
  id: UUID;
  projectId: UUID;
  title: string;
  description: string;
  progressMode: 'task_count' | 'manual_percent';
  manualPercent: number | null;
  progress: GoalProgress;
  createdAt: ISODateTime;
  updatedAt: ISODateTime;
}

interface Task {
  id: UUID;
  projectId: UUID;
  goalId: UUID | null;
  title: string;
  notes: string;
  completedAt: ISODateTime | null;
  createdAt: ISODateTime;
  updatedAt: ISODateTime;
}

interface ProjectDetail {
  project: Project;
  goals: Goal[];
  tasks: Task[];
}

interface ProjectRef {
  id: UUID;
  name: string;
}

interface PlanItem {
  id: UUID;
  plannedFor: LearningDate;
  status: 'planned' | 'done' | 'cancelled';
  completedAt: ISODateTime | null;
  task: Task;
  project: ProjectRef;
  createdAt: ISODateTime;
  updatedAt: ISODateTime;
}

interface PlanResponse {
  date: LearningDate;
  items: PlanItem[];
}

interface RecordEntry {
  id: UUID;
  projectId: UUID;
  projectName: string;
  content: string;
  minutes: number;
  aiExcluded: boolean;
}

interface Record {
  id: UUID;
  learnedOn: LearningDate;
  occurredAt: ISODateTime;
  totalMinutes: number;
  createdVia: 'manual' | 'ai_assisted';
  entries: RecordEntry[];
  createdAt: ISODateTime;
  updatedAt: ISODateTime;
}

interface ArchiveEntry {
  id: UUID;
  recordId: UUID;
  content: string;
  minutes: number;
  aiExcluded: boolean;
  occurredAt: ISODateTime;
}

interface ArchiveSection {
  project: ProjectRef;
  totalMinutes: number;
  entries: ArchiveEntry[];
}

interface Archive {
  date: LearningDate;
  totalMinutes: number;
  sections: ArchiveSection[];
}

interface PlanCompletion {
  done: number;
  planned: number;        // 含 done，排除 cancelled
  percent: number | null; // planned=0 时为 null
}

interface ProjectMinutes {
  projectId: UUID;
  projectName: string;
  minutes: number;
}

interface PeriodStats {
  from: LearningDate;
  to: LearningDate;
  totalMinutes: number;
  byProject: ProjectMinutes[];
  planCompletion: PlanCompletion;
}

interface OverviewStats {
  timezone: string;
  generatedAt: ISODateTime;
  week: PeriodStats;
  last30Days: PeriodStats;
  activeDays7: number;
  goals: Array<{
    projectId: UUID;
    projectName: string;
    goalId: UUID;
    title: string;
    progress: GoalProgress;
  }>;
}

interface ProjectPeriodStats {
  from: LearningDate;
  to: LearningDate;
  totalMinutes: number;
  planCompletion: PlanCompletion;
}

interface ProjectStats {
  projectId: UUID;
  timezone: string;
  generatedAt: ISODateTime;
  week: ProjectPeriodStats;
  last30Days: ProjectPeriodStats;
  activeDays7: number;
}

interface KbFolder {
  id: UUID;
  projectId: UUID;
  parentId: UUID | null;
  name: string;
  createdAt: ISODateTime;
  updatedAt: ISODateTime;
}

interface KbDocumentSummary {
  id: UUID;
  projectId: UUID;
  folderId: UUID | null;
  title: string;
  aiExcluded: boolean;
  createdAt: ISODateTime;
  updatedAt: ISODateTime;
}

interface KbDocument extends KbDocumentSummary {
  contentMd: string;
}

interface KbSearchItem {
  id: UUID;
  folderId: UUID | null;
  title: string;
  snippet: string;
  updatedAt: ISODateTime;
}

interface ChatSession {
  id: UUID;
  projectId: UUID;
  title: string;
  createdAt: ISODateTime;
  updatedAt: ISODateTime;
}

interface Citation {
  index: number; // 从 1 开始，与回答中的 [n] 对应
  type: 'project' | 'goal' | 'task' | 'plan_item' | 'record_entry' | 'kb_document';
  id: UUID;
  label: string;
  href: string; // 前端可跳转的站内路径
}

interface ChatMessage {
  id: UUID;
  role: 'user' | 'assistant';
  content: string;       // 可能含 [1]、[2] 等引用标记
  citations: Citation[];
  model: string | null;  // assistant 消息记录模型名
  createdAt: ISODateTime;
}

interface ChatSessionDetail {
  session: ChatSession;
  messages: ChatMessage[];
}
```

## 3. 接口

### 3.1 认证与账户

| 方法与路径 | 鉴权 | 说明 |
|---|---|---|
| `POST /api/v1/auth/register` | 无 | 注册并自动登录；成功返回 `201 SessionResponse` 并设置 Cookie |
| `POST /api/v1/auth/login` | 无 | 登录；成功返回 `200 SessionResponse` 并设置 Cookie |
| `POST /api/v1/auth/logout` | 会话 + CSRF | 删除当前会话并清除 Cookie；`204` |
| `GET /api/v1/auth/me` | 会话 | 返回 `SessionResponse` |
| `PATCH /api/v1/account` | 会话 + CSRF | 修改当前账户的显示名/时区；返回 `AccountResponse` |

**`POST /auth/register`**

```json
{
  "email": "alice@example.com",
  "password": "correct horse battery staple",
  "displayName": "Alice",
  "timezone": "Asia/Shanghai"
}
```

- `email`：必填，格式合法，服务端转小写后去重；重复返回 `409 email_taken`。V0.1 不做邮箱验证。
- `password`：必填，8–128 个字符；使用 Argon2id 哈希。
- `displayName`：可空；默认取邮箱 `@` 前部分，长度 1–80。
- `timezone`：必填 IANA 时区名（如 `Asia/Shanghai`、`Europe/Berlin`）。

**`POST /auth/login`**

```json
{ "email": "alice@example.com", "password": "correct horse battery staple" }
```

- 无论邮箱不存在还是密码错误，都返回 `401 invalid_credentials`，不泄露账号是否存在。
- 登录成功后返回 `SessionResponse`，Cookie 设置规则见 1.1。

**`PATCH /account`**

```json
{ "displayName": "Alice Chen", "timezone": "Asia/Shanghai" }
```

- 只允许修改 `displayName`、`timezone`。时区变更影响之后的学习日归属与 `currentLearningDate`；不重算历史 `archive_date`、不影响未到期计划项的 `plannedFor`。

### 3.2 项目

| 方法与路径 | 鉴权 | 说明 |
|---|---|---|
| `GET /api/v1/projects?status=active` | 会话 | 项目列表；`status` 可选，省略返回全部状态 |
| `POST /api/v1/projects` | 会话 + CSRF | 创建项目；`201 Project` |
| `GET /api/v1/projects/{projectId}` | 会话 | 项目详情：`ProjectDetail` |
| `PATCH /api/v1/projects/{projectId}` | 会话 + CSRF | 修改名称、描述、状态、AI 排除开关；返回 `Project` |

- `GET /projects` 按 `updatedAt DESC, id ASC` 排序；返回 `{ "items": Project[] }`。
- `POST /projects` 请求体：`{ "name": string, "description"?: string }`；`name` 1–120 字。`description` 可为空。
- `PATCH /projects/{projectId}` 请求体字段均可选：`name`、`description`、`status`、`aiExcluded`。
- **状态语义（V0.1）**：`status` 仅作为展示/筛选标签；归档只读、取消归档、回收站与完成快照等行为属于后续版本，本版不因 status 拦截写入。
- `aiExcluded = true` 后：该项目的 AI 对话请求与 AI 解析中该项目均不可用（`409 ai_excluded`）；已有对话仍可查看和删除，旧项目记录仍可正常使用。
- 不提供项目删除接口；V0.1 不开放阶段、子项目字段。

### 3.3 目标

| 方法与路径 | 鉴权 | 说明 |
|---|---|---|
| `POST /api/v1/projects/{projectId}/goals` | 会话 + CSRF | 创建目标；`201 Goal` |
| `PATCH /api/v1/goals/{goalId}` | 会话 + CSRF | 修改目标；返回 `Goal` |

**创建请求体**

```json
{
  "title": "掌握线性代数基础",
  "description": "可选",
  "progressMode": "task_count",
  "manualPercent": null
}
```

- `title` 1–200 字符；`description` 可空；`progressMode` 默认 `task_count`，可选 `manual_percent`。
- `manual_percent` 模式必须提供 0–100 的整数 `manualPercent`；`task_count` 模式必须不提供或传 `null`，否则 `400 validation_error`。
- `PATCH` 字段均可选：`title`、`description`、`progressMode`、`manualPercent`。从 `task_count` 切换到 `manual_percent` 时必须同时提供 `manualPercent`；切回 `task_count` 时 `manualPercent` 会被置空。
- 进度计算：见[数据模型 3.2](data-model.md#32-项目阶段目标任务)；`progress` 随响应实时计算，不接受客户端直接提交 `progress`。
- 不提供目标删除与目标完成接口；子目标字段不开放。

### 3.4 任务

| 方法与路径 | 鉴权 | 说明 |
|---|---|---|
| `POST /api/v1/projects/{projectId}/tasks` | 会话 + CSRF | 创建任务；`201 Task` |
| `PATCH /api/v1/tasks/{taskId}` | 会话 + CSRF | 修改标题、备注、所属目标；返回 `Task` |

- 创建请求：`{ "title": string, "notes"?: string, "goalId"?: UUID | null }`。`title` 1–200 字。
- `goalId` 必须属于同一项目且属于当前用户；传 `null` 表示不关联目标。
- `PATCH` 只接受 `title`、`notes`、`goalId`；**不能**通过该接口设置或撤销完成状态。任务完成状态只由计划项完成（3.5）产生。
- 不提供任务删除接口。目标任务改成未完成没有 V0.1 接口（与“无删除/无重开”的范围一致）。

### 3.5 计划（PlanItem / Todo）

| 方法与路径 | 鉴权 | 说明 |
|---|---|---|
| `GET /api/v1/plan?date=YYYY-MM-DD&projectId=...` | 会话 | 某学习日的计划项列表；`date` 省略为当前学习日；`projectId` 可选过滤 |
| `POST /api/v1/plan-items` | 会话 + CSRF | 把任务安排到某学习日；`201 PlanItem` |
| `PATCH /api/v1/plan-items/{planItemId}` | 会话 + CSRF | 修改计划日（顺延）；返回 `PlanItem` |
| `POST /api/v1/plan-items/{planItemId}/complete` | 会话 + CSRF | 完成计划项并同步完成关联任务；返回 `PlanItem` |
| `DELETE /api/v1/plan-items/{planItemId}` | 会话 + CSRF | 取消计划项（任务保留）；`204` |

- `GET /plan`：`PlanResponse`。只返回 `planned` 和 `done` 项；排序为 `planned` 在前、`done` 在后，同组按 `createdAt ASC`。`date` 非法返回 `400 validation_error`。
- `POST /plan-items` 请求：`{ "taskId": UUID, "plannedFor": "YYYY-MM-DD" }`。
  - 任务不存在/不属于当前用户 → `404 not_found`。
  - 任务已有 `planned` 计划项 → `409 task_already_planned`；任务已完成 → `409 task_completed`。
  - 返回 `PlanItem`，其中 `project` 为任务所属项目摘要。
- `PATCH /plan-items/{planItemId}` 请求：`{ "plannedFor": "YYYY-MM-DD" }`；只允许 `status = planned` 的计划项，否则 `409 plan_item_not_editable`。仅修改当前计划日，不保存顺延历史。
- `POST /plan-items/{planItemId}/complete`：
  - 仅 `planned` 状态可完成，否则 `409 plan_item_not_editable`。
  - 事务内把计划项置为 `done` 并设置 `completedAt`，若任务 `completedAt` 为空则设置为同一时刻；二者任一步失败则全部回滚。
  - 成功后目标的任务完成数进度随项目详情刷新；返回更新后的 `PlanItem`。
- `DELETE /plan-items/{planItemId}`：
  - 仅 `planned` 状态可取消，否则 `409 plan_item_not_editable`；状态置为 `cancelled`，任务保留，可之后重新安排。
  - 已完成计划项的撤销不在 V0.1 范围。

### 3.6 多项目记录与每日档案

| 方法与路径 | 鉴权 | 说明 |
|---|---|---|
| `POST /api/v1/records` | 会话 + CSRF | 新建一次多项目记录；`201 Record` |
| `GET /api/v1/records/{recordId}` | 会话 | 读取一条记录的当前内容 |
| `PUT /api/v1/records/{recordId}` | 会话 + CSRF | 整体替换一条记录；返回更新后的 `Record` |
| `GET /api/v1/archives/{date}` | 会话 | 某学习日的每日档案（按项目分区）；日期无记录时返回空档案 |

**创建请求**

```json
{
  "totalMinutes": 90,
  "createdVia": "manual",
  "entries": [
    { "projectId": "uuid-a", "content": "学习第二章并完成例题", "minutes": 40, "aiExcluded": false },
    { "projectId": "uuid-b", "content": "背单词 50 个", "minutes": 30, "aiExcluded": false }
  ]
}
```

- `totalMinutes`：整数，> 0，代表这一次记录的实际总学习时长（以墙钟时长为准）。
- `entries`：至少 1 条；每条 `projectId` 必填且属于当前用户；`content` 必填（trim 后非空）；`minutes` 整数 > 0；同一记录内 `projectId` 不得重复；`aiExcluded` 可省略，默认 `false`。
- 约束：`sum(entries[].minutes) <= totalMinutes`；超出返回 `400 validation_error`。
- `createdVia` 可省略，默认 `manual`；使用 AI 解析候选后保存时可传 `ai_assisted`。该字段用于试验期采集 AI 候选记录采纳情况，不影响业务规则。
- 服务端以请求到达时的账户时区与 04:00 分界计算 `learnedOn`，并幂等地取得/创建当日 `daily_archives` 行、写入 `record_sessions`、`record_entries` 与 `record_revisions`（`revision_no = 1`）。请求体中的 `learnedOn`、`occurredAt` 字段不存在，服务端不接受客户端指定日期（V0.1 不支持补记/修改日期）。
- `record_sessions.total_minutes` 与条目时长之和可以不等；统计口径见数据模型。

**`PUT /records/{recordId}` 请求**

```json
{
  "totalMinutes": 95,
  "entries": [
    { "projectId": "uuid-a", "content": "学习第二章并完成例题", "minutes": 45, "aiExcluded": true },
    { "projectId": "uuid-b", "content": "背单词 50 个", "minutes": 30, "aiExcluded": false }
  ]
}
```

- 只允许修改 `totalMinutes` 与 `entries`；`occurredAt`、`learnedOn`、`createdVia` 不变。
- 语义为**整体替换**：请求中的 `entries` 即新状态；原条目会被替换，响应中的条目 ID 为新 ID。
- 校验与创建相同（至少 1 条、项目归属、不重复、sum ≤ total）。保存前追加一条新的 `record_revisions` 快照（`operation = 'edited'`，`revision_no` 递增），更新 `record_sessions`/`record_entries`/`updated_at` 必须在同一事务内完成。
- 不提供记录删除接口；版本历史只写不展示（后续版本再提供界面）。

**每日档案响应（`Archive`）**

- `sections` 按项目分组，项目内是来自当日所有记录的条目；按项目名称升序、项目 ID 次序排序；同一项目内按 `occurredAt ASC, id ASC`。
- `totalMinutes` 为当日所有 `record_sessions.total_minutes` 之和；`sections[].totalMinutes` 为该项目条目 `minutes` 之和。
- 档案只展示当前内容；条目的 `recordId` 用于定位所属的那次记录并进入整体编辑，不提供单条目编辑。
- 无记录的学习日返回 `200` 且 `totalMinutes = 0, sections = []`，不创建档案行。

### 3.7 统计

| 方法与路径 | 鉴权 | 说明 |
|---|---|---|
| `GET /api/v1/stats/overview` | 会话 | 账户级当前指标（本周、近 30 天、近 7 天活跃、所有目标进度） |
| `GET /api/v1/projects/{projectId}/stats` | 会话 | 单项目指标（本周、近 30 天、近 7 天活跃） |

- 时间窗口（均基于当前学习日与账户时区）：
  - `week`：当前学习周周一至当前学习日；
  - `last30Days`：当前学习日之前 29 天至当前学习日；
  - `activeDays7`：当前学习日之前 6 天至当前学习日内，有学习记录（账户级）或该项目有学习条目（项目级）的学习日数。
- 总时长：窗口内 `record_sessions.total_minutes` 之和（项目级：该项目所有记录条目的分钟之和）。
- `byProject`：仅在账户级 `overview` 返回，项目条目分钟之和大于 0 的项目，按分钟数降序、`projectId` 升序。
- `planCompletion`：窗口内 `planned_for <= 当前学习日` 且状态为 `planned` 或 `done` 的计划项；`cancelled` 排除；`planned` 为分母，`done` 为分子，`percent = round(done×100/planned)`，无分母时为 `null`。当前学习日的计划项计入分母。项目级只统计属于该项目的任务。
- `goals`（仅 `overview`）：所有项目的目标进度，按 `projectName ASC, goalCreatedAt ASC, goalId ASC`；`progress` 与项目详情一致。
- V0.1 实时计算，不返回历史趋势序列、不做指标快照。学习日切换后结果自然变化。

### 3.8 项目知识库

| 方法与路径 | 鉴权 | 说明 |
|---|---|---|
| `GET /api/v1/projects/{projectId}/kb/tree` | 会话 | 文件夹树与文档摘要；返回 `{ "folders": KbFolder[], "documents": KbDocumentSummary[] }` |
| `GET /api/v1/projects/{projectId}/kb/search?q=...` | 会话 | 项目内标题/正文关键词搜索；返回 `{ "items": KbSearchItem[] }` |
| `POST /api/v1/projects/{projectId}/kb/folders` | 会话 + CSRF | 新建文件夹；`{name, parentId?}`；`201 KbFolder` |
| `PATCH /api/v1/kb/folders/{folderId}` | 会话 + CSRF | 重命名/移动文件夹；`{name?, parentId?}`；返回 `KbFolder` |
| `DELETE /api/v1/kb/folders/{folderId}` | 会话 + CSRF | 仅空文件夹可删；`204`，非空 `409 folder_not_empty` |
| `GET /api/v1/kb/documents/{documentId}` | 会话 | 读取完整 Markdown 文档（`KbDocument`） |
| `POST /api/v1/projects/{projectId}/kb/documents` | 会话 + CSRF | 新建文档；`{title, folderId?, contentMd?, aiExcluded?}`；`201 KbDocument` |
| `PATCH /api/v1/kb/documents/{documentId}` | 会话 + CSRF | 修改标题/所在文件夹/正文/AI 开关；返回 `KbDocument` |
| `DELETE /api/v1/kb/documents/{documentId}` | 会话 + CSRF | 硬删除文档；`204` |

- `folders` 按名称升序；`documents` 按 `updatedAt DESC`。`parentId` 为 `null` 表示根目录。
- 文件夹重名规则：同一项目、同一父级（大小写不敏感）不允许同名；创建/修改冲突返回 `409 folder_name_taken`。
- `PATCH /kb/folders/{folderId}` 的 `parentId` 可显式传 `null` 移到根目录；不能移动到自身或其后代；目标父文件夹必须同项目，否则 `400 validation_error` 或 `404 not_found`。
- `search`：`q` 必填，trim 后长度 1–100；用 PostgreSQL `ILIKE` 匹配当前项目文档的 `title` 与 `content_md`，返回最多 50 条；`snippet` 为命中处周围约 120 字符的纯文本摘要；无命中返回空数组。
- 文档 `contentMd` 上限 200,000 字符；`title` 1–200 字符；`aiExcluded` 默认 `false`，用于 AI 上下文检索排除。
- 不提供公共知识库、版本历史、引用、批注、分享、附件/OCR、回收站；删除为硬删除。
- 服务端校验 `folderId`/`parentId` 都属于 URLs 路径中的项目且属于当前用户。

### 3.9 AI 对话与记录解析

| 方法与路径 | 鉴权 | 说明 |
|---|---|---|
| `GET /api/v1/projects/{projectId}/ai/chat/sessions` | 会话 | 项目内对话会话列表；`{ "items": ChatSession[] }`，按 `updatedAt DESC` |
| `GET /api/v1/ai/chat/sessions/{sessionId}` | 会话 | 会话及完整消息列表（`ChatSessionDetail`），消息按 `createdAt ASC` |
| `DELETE /api/v1/ai/chat/sessions/{sessionId}` | 会话 + CSRF | 删除会话及其消息；`204`（用于用户清理历史） |
| `POST /api/v1/projects/{projectId}/ai/chat` | 会话 + CSRF | 发送一条消息并流式返回回答（SSE） |
| `POST /api/v1/ai/parse-record` | 会话 + CSRF | 将自然语言解析为记录候选；不写数据库 |

#### 3.9.1 AI 对话（SSE）

请求：

```json
{ "sessionId": "uuid-or-null", "message": "这个项目我前两周主要学了什么？" }
```

- `message` 1–4000 字符；`sessionId` 可省略或为 `null`，表示新建会话；提供时必须属于该用户且属于 URL 中的项目。
- 新建会话标题：取第一条用户消息中压缩空白后的前 60 个字符；空标题回退为“新对话”。
- 前置校验（在开始流之前，返回普通 JSON 错误）：
  - 项目不存在/非本人 → `404 not_found`；
  - `projects.ai_excluded = true` → `409 ai_excluded`；
  - 未配置 AI provider（服务端环境变量）→ `503 ai_not_configured`；
  - 参数不合法 → `400 validation_error`。
- 开始流之前服务端保存用户消息并返回 SSE 头：`Content-Type: text/event-stream; charset=utf-8`、`Cache-Control: no-cache`、`X-Accel-Buffering: no`。

**SSE 事件序列**

```text
event: meta
data: {"sessionId":"...","userMessage":{...},"redactions":["phone_number"]}

event: delta
data: {"text":"这个项目前两周"}

event: delta
data: {"text":"主要记录了……[1]"}

event: done
data: {"message":{"id":"...","role":"assistant","content":"...","citations":[...],"model":"provider/model","createdAt":"..."}}
```

- `meta`：包含实际 `sessionId`、已保存的 `userMessage`（`ChatMessage`，`citations` 为空）、P0 过滤命中类别 `redactions`（如 `phone_number`、`email`、`id_card`、`bank_card`、`verification_code`、`secret`；没有命中时为空数组）。
- `delta`：增量文本，按顺序拼接为回答；`content` 中可包含 `[1]`、`[2]` 等引用标记。
- `done`：流成功结束时发送一次，包含完整 `assistant` 消息（含 `citations`）。服务端在此前将助手消息写入 `ai_chat_messages`。
- `error`：流已开始后 AI provider 失败时发送 `data: {"error":{"code":"ai_provider_error","message":"..."}}`，随后结束响应；不写入助手消息（用户消息保留）。
- 客户端中断连接时不写入助手消息；再次发送视为新的用户消息。

**模型上下文规则（V0.1）**

- 每次请求重新读取当前项目上下文与最近的对话；不建立长期记忆、不做摘要。模型输入中最多包含会话中最近 30 条已保存文本消息（含本次用户消息），旧消息直接不发送。
- 当前项目上下文包含：项目基础信息、目标与进度、任务、近 14 天计划项、近 30 天记录条目、项目知识库文档标题/正文；具体序列化与截断规则在实现阶段固定并有单测。
- **AI 排除**：跳过 `record_entries.ai_excluded = true` 的条目、`kb_documents.ai_excluded = true` 的文档；`projects.ai_excluded = true` 时整个请求被拒绝。项目状态不参与 AI 过滤。
- **P0 过滤**：对用户消息、对话历史和检索到的上下文统一做规则过滤后再发送给模型；禁发类别至少包括手机号、邮箱、身份证/银行卡号、验证码、常见密钥/口令。过滤后的内容不写回消息表。
- 模型以 OpenAI 兼容接口调用（`AI_BASE_URL`、`AI_API_KEY`、`AI_MODEL` 环境变量配置）；密钥只在服务端。
- 回答的引用格式：上下文源带编号，模型以 `[n]` 引用；服务端只接受本次提供的来源编号，生成 `citations`（`index` 与 `[n]` 对应）。若模型未提供引用，`citations` 为空。上下文不足时提示模型明确说明无法判断；该约束需在系统提示与验收测试中验证。
- 引用 `href` 约定：project / goal / task → `/projects/{projectId}`（goal/task 可带 `#goals` / `#tasks`）；plan_item → `/`；record_entry → `/archives/{learnedOn}`；kb_document → `/projects/{projectId}/kb/documents/{id}`。`label` 为人类可读短标题/摘要。
- V0.1 不提供 AI 写操作、工具调用、A/B/C 预授权、摘要、偏好记忆、跨项目检索；AI 对话只读取当前项目。

#### 3.9.2 AI 记录解析

请求：

```json
{ "text": "今天学了数学第二章 40 分钟，英语背单词 30 分钟，中间休息了 20 分钟" }
```

响应：

```json
{
  "candidate": {
    "totalMinutes": 90,
    "entries": [
      { "projectId": "uuid-math", "projectName": "高等数学", "content": "第二章例题", "minutes": 40 },
      { "projectId": "uuid-english", "projectName": "英语", "content": "背单词 50 个", "minutes": 30 }
    ],
    "warnings": []
  },
  "redactions": [],
  "model": "provider/model"
}
```

- 请求 `text` 1–4000 字符。返回的是**草稿候选**，不写入 `record_sessions`、`record_entries`、`daily_archives` 或版本表；用户确认/编辑后由前端调用 `POST /records` 保存。
- AI 只读取：用户文本 + 当前账户中未设置 `ai_excluded` 的项目（id、名称）；不读取项目/记录/知识库正文。
- P0 过滤：用户文本先过滤再发给模型；响应的 `redactions` 列出命中类别。原始文本不保存到服务端。
- `candidate.totalMinutes`、`entries[].minutes` 可为整数或 `null`（模型无法判断时），由前端要求用户补全；
- `projectId` 必须对应当前用户且未排除 AI 的项目；模型返回未知项目时该条目丢弃并写入 `warnings`；无有效条目时 `entries = []`（仍返回 200 候选）。
- 服务端用 JSON Schema/结构化输出解析并校验一次；解析失败可重试最多一次，仍失败返回 `502 ai_parse_failed`。
- 保存时前端可将 `createdVia` 设为 `ai_assisted`；服务端不强制校验来源。

## 4. 兼容性与实现约定

- 请求/响应字段命名以本文档为准；后端 Serde 使用 `rename_all = "camelCase"`；日期字段手工格式化/解析。
- 所有接口返回 `Cache-Control: no-store`（除静态资源；API 不缓存）。
- 不实现分页、限流与幂等键；PoC 前端在请求进行中禁用提交按钮，并在 401/403 时按统一错误处理。
- 输入校验失败时优先返回 `400 validation_error`，`details` 中 `field` 使用前端可直接定位的路径（如 `entries[0].minutes`）。
- PoC 阶段以本文档为准产出 OpenAPI 3.1 规格并用 `openapi-typescript` 生成 TypeScript 类型，前端在此基础上薄封装 API 客户端；实现若偏离契约，需先更新本文档和规格。
- 健康检查：`GET /healthz` 返回 `200 {"status":"ok"}`，不鉴权，不属于 `/api/v1` 业务接口。
- V0.1 明确不实现：邮箱验证、找回密码、修改邮箱/密码、账号删除、多端会话管理界面、附件上传、公开分享、AI 写操作与工具调用。
