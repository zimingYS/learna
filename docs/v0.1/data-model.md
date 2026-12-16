# V0.1 数据模型（PostgreSQL）

> 状态：实施设计草案（2026-12-16）  
> 依据：[V0.1 MVP 冻结范围](../mvp.md)、[系统设计文档](../design.md)  
> 对应技术栈：Rust + SQLx + PostgreSQL（见设计文档 §4.12）  
> 文档边界：只定义 V0.1 落地的表、约束与派生口径；不新增 V0.1 范围外功能。

## 1. 约定

- 数据库使用 PostgreSQL（当前稳定版）；不使用原生 enum，枚举用 `text + CHECK`，便于后续迁移。
- 主键统一为 `uuid`，由后端生成 UUIDv7；DDL 不设数据库默认值。接口层使用字符串 UUID。
- 时间戳统一为 `timestamptz`，接口输出 RFC3339 UTC；业务日期（学习日、计划日）使用 `date`。
- **学习日**：以账户 `timezone` 为准，每天本地时间 04:00 为分界。`learning_date(occurred_at, timezone)` 由服务端计算，不依赖客户端时区。
- 所有查询必须带当前账户归属条件（`user_id` 或经关联校验）；跨账户资源统一返回 404，不暴露存在性。
- **V0.1 不提供软删除**。项目、目标、任务、记录不提供删除接口；知识库文档硬删除，文件夹仅在空时允许删除。
- 领域对象不依赖级联删除保证正确性：除会话/记录子行的技术性级联外，不使用 `ON DELETE CASCADE` 删除用户数据。
- `updated_at` 由服务端在更新时写入，不使用数据库触发器。
- 下列 DDL 是表结构与关键约束的直接依据；具体迁移文件在实现阶段拆分为 SQLx migration。

## 2. 表总览

| 领域 | 表 | 说明 |
|---|---|---|
| 账户 | `users` | 账户、学习时区、登录凭据 |
| 账户 | `sessions` | 服务端会话与 CSRF |
| 项目 | `projects` | 项目、状态、AI 排除开关、预留子项目字段 |
| 项目 | `stages` | 预留阶段表；V0.1 无 API、无界面 |
| 项目 | `goals` | 目标与简化进度模式、预留子目标/阶段字段 |
| 项目 | `tasks` | 任务 |
| 计划 | `plan_items` | 每日计划项 / Todo |
| 档案 | `daily_archives` | 每用户每学习日一份 |
| 档案 | `record_sessions` | 一次多项目记录（含总时长） |
| 档案 | `record_entries` | 一次记录中的项目条目（内容、时长） |
| 档案 | `record_revisions` | 记录完整快照的版本记录（V0.1 不展示） |
| 知识库 | `kb_folders` | 项目内多级文件夹 |
| 知识库 | `kb_documents` | 项目内 Markdown 文档 |
| AI | `ai_chat_sessions` | 项目上下文内的对话会话 |
| AI | `ai_chat_messages` | 会话消息与引用 |

## 3. 表结构 DDL

### 3.1 账户与会话

```sql
CREATE TABLE users (
  id uuid PRIMARY KEY,
  email text NOT NULL,
  password_hash text NOT NULL,
  display_name text NOT NULL,
  timezone text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT users_email_unique UNIQUE (email),
  CHECK (email = lower(email)),
  CHECK (char_length(btrim(display_name)) BETWEEN 1 AND 80),
  CHECK (char_length(timezone) BETWEEN 1 AND 64)
);

CREATE TABLE sessions (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  token_hash bytea NOT NULL,
  csrf_token text NOT NULL,
  expires_at timestamptz NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  last_seen_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT sessions_token_hash_unique UNIQUE (token_hash)
);

CREATE INDEX sessions_user_idx ON sessions (user_id);
CREATE INDEX sessions_expires_idx ON sessions (expires_at);
```

- `email` 入库前统一 `lower()`；格式校验在服务端完成。
- `password_hash` 为 Argon2id 的 PHC 字符串；数据库不保存明文密码。
- 会话 Cookie 中的原始 token 只以 SHA-256 哈希形式存入 `token_hash`。
- `csrf_token` 随登录、注册、`GET /auth/me` 返回给同源 SPA；所有非 GET 请求必须在 `X-CSRF-Token` 请求头中携带。
- `timezone` 使用 IANA 时区名（例如 `Asia/Shanghai`），服务端用 `chrono-tz` 校验；默认值不由数据库提供，注册时由 API 必填。

### 3.2 项目、阶段、目标、任务

```sql
CREATE TABLE projects (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  name text NOT NULL,
  description text NOT NULL DEFAULT '',
  status text NOT NULL DEFAULT 'active',
  ai_excluded boolean NOT NULL DEFAULT false,
  parent_project_id uuid NULL REFERENCES projects(id),
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (status IN ('active', 'paused', 'completed', 'archived')),
  CHECK (char_length(btrim(name)) BETWEEN 1 AND 120)
);

CREATE INDEX projects_user_status_idx ON projects (user_id, status);
CREATE INDEX projects_parent_idx ON projects (parent_project_id);

-- 预留：V0.1 不开放阶段界面与 API
CREATE TABLE stages (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  project_id uuid NOT NULL REFERENCES projects(id),
  name text NOT NULL,
  position integer NOT NULL DEFAULT 0,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(btrim(name)) BETWEEN 1 AND 120)
);

CREATE INDEX stages_project_idx ON stages (project_id, position);

CREATE TABLE goals (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  project_id uuid NOT NULL REFERENCES projects(id),
  parent_goal_id uuid NULL REFERENCES goals(id),
  stage_id uuid NULL REFERENCES stages(id),
  title text NOT NULL,
  description text NOT NULL DEFAULT '',
  progress_mode text NOT NULL DEFAULT 'task_count',
  manual_percent smallint NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (progress_mode IN ('task_count', 'manual_percent')),
  CHECK (char_length(btrim(title)) BETWEEN 1 AND 200),
  CHECK (
    (progress_mode = 'manual_percent' AND manual_percent BETWEEN 0 AND 100)
    OR (progress_mode = 'task_count' AND manual_percent IS NULL)
  )
);

CREATE INDEX goals_project_idx ON goals (project_id, created_at);
CREATE INDEX goals_parent_idx ON goals (parent_goal_id);

CREATE TABLE tasks (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  project_id uuid NOT NULL REFERENCES projects(id),
  goal_id uuid NULL REFERENCES goals(id),
  title text NOT NULL,
  notes text NOT NULL DEFAULT '',
  completed_at timestamptz NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(btrim(title)) BETWEEN 1 AND 200)
);

CREATE INDEX tasks_project_idx ON tasks (project_id);
CREATE INDEX tasks_goal_idx ON tasks (goal_id);
```

- `projects.parent_project_id`、`goals.parent_goal_id`、`goals.stage_id` 与 `stages` 表是 V0.1 的**预留结构**：界面与 API 不开放，创建时均为空；后续版本启用前需补充子项目/子目标的归属一致性校验。
- `projects.status` 在 V0.1 是列表/展示状态：支持暂停、完成、归档标签；归档只读、取消归档、回收站、完成快照等语义属于后续版本，V0.1 不在服务端按状态限制写入。
- **目标进度**（读取时计算，不落库）：
  - `task_count`：仅统计该项目下 `goal_id` 指向本目标的任务；`done = count(completed_at IS NOT NULL)`，`total = count(*)`；`percent = total = 0 ? 0 : round(done × 100 / total)`。
  - `manual_percent`：`percent = manual_percent`；`done`、`total` 为空。
  - `manual_percent` 只在 `progress_mode = 'manual_percent'` 时填写。
- 任务完成只能通过当日计划项完成操作触发（见 3.3）；V0.1 不提供任务删除与直接改完成状态的接口。
- `tasks.goal_id` 必须属于同一项目且属于同一用户；由服务层校验。

### 3.3 计划项

```sql
CREATE TABLE plan_items (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  task_id uuid NOT NULL REFERENCES tasks(id),
  planned_for date NOT NULL,
  status text NOT NULL DEFAULT 'planned',
  completed_at timestamptz NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (status IN ('planned', 'done', 'cancelled')),
  CHECK (
    (status = 'done' AND completed_at IS NOT NULL)
    OR (status <> 'done' AND completed_at IS NULL)
  )
);

CREATE UNIQUE INDEX plan_items_one_planned_per_task_uq
  ON plan_items (task_id) WHERE status = 'planned';
CREATE INDEX plan_items_user_date_idx ON plan_items (user_id, planned_for, status);
```

- 一个任务同一时刻最多有一个 `planned` 计划项；顺延只修改该计划项的 `planned_for`；取消（`DELETE /plan-items/{id}`）将状态置为 `cancelled`，释放任务后可重新安排。
- 完成计划项时，同一事务内：`plan_items.status = 'done'`、`completed_at = now()`；若任务尚未完成，则设置 `tasks.completed_at = now()`。计划项已完成、已取消或任务已完成时不得重复完成。
- V0.1 不保存计划版本或计划调整历史；顺延、取消直接修改当前计划项。

### 3.4 每日档案与多项目记录

```sql
CREATE TABLE daily_archives (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  archive_date date NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT daily_archives_user_date_unique UNIQUE (user_id, archive_date)
);

CREATE TABLE record_sessions (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  archive_id uuid NOT NULL REFERENCES daily_archives(id),
  total_minutes integer NOT NULL,
  occurred_at timestamptz NOT NULL DEFAULT now(),
  created_via text NOT NULL DEFAULT 'manual',
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (total_minutes > 0),
  CHECK (created_via IN ('manual', 'ai_assisted'))
);

CREATE INDEX record_sessions_archive_idx ON record_sessions (archive_id);
CREATE INDEX record_sessions_user_occurred_idx ON record_sessions (user_id, occurred_at DESC);

CREATE TABLE record_entries (
  id uuid PRIMARY KEY,
  session_id uuid NOT NULL REFERENCES record_sessions(id) ON DELETE CASCADE,
  project_id uuid NOT NULL REFERENCES projects(id),
  content text NOT NULL,
  minutes integer NOT NULL,
  ai_excluded boolean NOT NULL DEFAULT false,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT record_entries_session_project_unique UNIQUE (session_id, project_id),
  CHECK (char_length(btrim(content)) > 0),
  CHECK (minutes > 0)
);

CREATE INDEX record_entries_project_idx ON record_entries (project_id);

CREATE TABLE record_revisions (
  id uuid PRIMARY KEY,
  record_session_id uuid NOT NULL REFERENCES record_sessions(id) ON DELETE CASCADE,
  revision_no integer NOT NULL,
  operation text NOT NULL,
  snapshot jsonb NOT NULL,
  created_by uuid NOT NULL REFERENCES users(id),
  created_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT record_revisions_session_rev_unique UNIQUE (record_session_id, revision_no),
  CHECK (revision_no >= 1),
  CHECK (operation IN ('created', 'edited'))
);
```

- `occurred_at` 与 `archive_id` 由服务端在创建记录时确定：按账户时区与 04:00 分界计算学习日并 `INSERT ... ON CONFLICT (user_id, archive_date)` 取档案；**V0.1 不支持手动补记或改记录日期**。
- 一次记录（`record_sessions`）代表“一次提交的多项目记录”；一个记录至少包含 1 个条目；每个项目在一条记录中最多一段内容（唯一约束）。
- 约束（事务内校验）：`sum(record_entries.minutes) <= record_sessions.total_minutes`；所有 `project_id` 均属于当前用户。
- **条目 AI 排除开关**：`record_entries.ai_excluded`；AI 数据读取（chat / parse）必须排除这些条目的内容。
- **统计口径**：
  - 学习总时长使用 `record_sessions.total_minutes`；
  - 项目分摊时长使用 `record_entries.minutes` 按 `project_id` 汇总；
  - 同一记录内的项目分摊只统计一次，避免重复计算。
- **版本记录**：创建时写入 `revision_no = 1` 的完整快照；每次编辑记录写入下一个 `revision_no` 的完整快照（先快照后更新或同事务更新均可，必须原子）。快照结构：

  ```json
  {
    "totalMinutes": 90,
    "entries": [
      {
        "projectId": "uuid",
        "content": "字符串",
        "minutes": 30,
        "aiExcluded": false
      }
    ]
  }
  ```

- 编辑记录（`PUT /records/{id}`）只允许修改 `totalMinutes` 与 `entries`，不改变 `archive_id` 与 `occurred_at`；`record_sessions.updated_at` 同步更新。
- V0.1 不提供记录删除接口；只读版本历史写入但不由界面展示。

### 3.5 项目知识库

```sql
CREATE TABLE kb_folders (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  project_id uuid NOT NULL REFERENCES projects(id),
  parent_id uuid NULL REFERENCES kb_folders(id),
  name text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(btrim(name)) BETWEEN 1 AND 120)
);

CREATE INDEX kb_folders_project_parent_idx ON kb_folders (project_id, parent_id);
CREATE UNIQUE INDEX kb_folders_root_name_uq
  ON kb_folders (project_id, lower(name)) WHERE parent_id IS NULL;
CREATE UNIQUE INDEX kb_folders_child_name_uq
  ON kb_folders (project_id, parent_id, lower(name)) WHERE parent_id IS NOT NULL;

CREATE TABLE kb_documents (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  project_id uuid NOT NULL REFERENCES projects(id),
  folder_id uuid NULL REFERENCES kb_folders(id),
  title text NOT NULL,
  content_md text NOT NULL DEFAULT '',
  ai_excluded boolean NOT NULL DEFAULT false,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(btrim(title)) BETWEEN 1 AND 200)
);

CREATE INDEX kb_documents_project_folder_idx ON kb_documents (project_id, folder_id);
CREATE INDEX kb_documents_project_updated_idx ON kb_documents (project_id, updated_at DESC);
```

- 文件夹与文档必须属于同一个项目；服务层校验 `folder_id` 的归属与项目一致。
- 删除文件夹：仅当没有子文件夹且没有文档时允许；数据库外键使用默认的 NO ACTION，服务层先检查并返回 409，避免误删。删除文档为硬删除；V0.1 不提供回收站。
- 搜索：`title` 与 `content_md` 的 `ILIKE` 关键词匹配（只限当前项目）；V0.1 不建全文/trigram 索引，规模大时的方案见后续版本。
- `ai_excluded` 为文档级“不参与 AI”开关。项目级开关在 `projects.ai_excluded`。
- 不建立草稿/版本文件/公共文档/引用/附件/分享表。

### 3.6 AI 对话

```sql
CREATE TABLE ai_chat_sessions (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  project_id uuid NOT NULL REFERENCES projects(id),
  title text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(btrim(title)) BETWEEN 1 AND 120)
);

CREATE INDEX ai_chat_sessions_project_idx ON ai_chat_sessions (project_id, updated_at DESC);

CREATE TABLE ai_chat_messages (
  id uuid PRIMARY KEY,
  session_id uuid NOT NULL REFERENCES ai_chat_sessions(id) ON DELETE CASCADE,
  role text NOT NULL,
  content text NOT NULL,
  citations jsonb NOT NULL DEFAULT '[]'::jsonb,
  model text NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  CHECK (role IN ('user', 'assistant')),
  CHECK (jsonb_typeof(citations) = 'array')
);

CREATE INDEX ai_chat_messages_session_idx ON ai_chat_messages (session_id, created_at);
```

- 对话会话固定属于一个项目；创建会话时读取当前项目上下文，不跨项目检索。
- V0.1 保存消息文本与引用列表；不做摘要、偏好记忆、待确认卡片、工具调用或 AI 写操作。
- 每次请求最多将最近 30 条已完成的用户/助手文本消息作为对话历史送入模型；超出部分 V0.1 直接不召回（不生成摘要，V0.3 再实现正式窗口摘要）。引用与模型信息仅作展示/调试。
- 用户消息按用户提交的文本入库为 `role = 'user'`；每次调用模型前，对用户输入、对话历史与检索上下文统一应用 P0 规则过滤后再发送给模型（过滤后的内容不写回消息表，过滤类别在 SSE `meta` 事件中告知前端）。助手消息在流式完成且通过校验后入库；模型调用失败时不写入 assistant 消息。
- 对话上下文每次请求重新从当前数据读取：跳过 `projects.ai_excluded = true` 的项目（此时直接拒绝请求）、`record_entries.ai_excluded = true` 的条目、`kb_documents.ai_excluded = true` 的文档；读取结果、对话历史与用户输入统一经过 P0 过滤后再发送给模型。
- 删除会话会删除其消息（V0.1 提供删除接口用于用户清理历史）。

## 4. 派生指标口径（V0.1）

- 以下指标全部实时计算，不建快照表：
  - **本周**：当前学习日所在周的周一至当前学习日。
  - **近 30 天**：当前学习日往前 29 天至当前学习日（含两端）。
  - **近 7 天活跃天数**：当前学习日往前 6 天至当前学习日，存在至少一次记录的学习日数。
  - **总时长**：统计窗口内 `record_sessions.total_minutes` 之和。
  - **项目分摊**：统计窗口内 `record_entries.minutes` 按项目汇总；只返回大于 0 的项目。
  - **计划完成率**：窗口内 `planned_for <= 当前学习日` 且 `status IN ('planned','done')` 的计划项；`done = count(status='done')`，`planned = count(*)`，排除 `cancelled`；`percent = planned = 0 ? null : round(done × 100 / planned)`。当前学习日的计划项计入分母。
  - **目标进度**：按 3.2 实时计算；项目详情页展示。
- 不同口径不得混用：总时长用总时长表，项目分摊用条目表；不能把条目时长之和当作总时长。
- 当前学习日的判定函数：取账户时区下的本地日期与本地时间；本地时间早于 04:00 时归前一自然日，否则归当日。

## 5. V0.1 不建立的表/字段（范围控制）

不建立：隐私等级/授权/审计表、附件与提取表、文档版本/公共知识库/引用/批注/分享表、学习科学（知识点、证据、掌握度、题库、卡片、复习日志）表、指标快照、报告、风险预警、提醒通知、假期、模板、标签、自动化授权/日志、计划版本、AI 操作卡片/摘要/偏好记忆、团队/空间。对应能力按 [版本路线图](../versions.md) 在 V0.2–V1.0 引入。
