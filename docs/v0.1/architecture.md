# V0.1 实现架构与模块设计

> 状态：实施设计草案（2026-12-16）  
> 定位：V0.1 的代码级架构基线——运行时拓扑、模块边界、数据归属、依赖方向、事务边界、AI 切面、前端结构与项目目录。  
> 依据：[V0.1 MVP 冻结范围](../mvp.md) · [V0.1 实施设计索引](README.md) · [数据模型](data-model.md) · [API 契约](api.md) · [页面与数据流](pages.md) · [最小 PoC 计划](poc.md) · [总体技术栈](../design.md)

## 1. 范围与设计原则

### 1.1 本文件解决什么

本文件把已经确认的技术栈、数据模型、API 和页面方案，落成可以直接照着建仓库的 V0.1 实现结构。它回答：

- 后端有哪些模块，各自拥有哪些表和路由，谁能调用谁；
- 哪些写入必须放在同一个数据库事务里；
- AI 对话与解析的边界在哪里，哪些数据会进入模型；
- 前端如何分层，生成类型、查询和 SSE 如何接入；
- 仓库与模块的目录长什么样，以及 PoC 按什么顺序落地。

**本文件不新增产品功能，不改变冻结范围，也不设计 V1.0 的模块。** V0.1 只实现 [mvp.md](../mvp.md) 与 [README.md](README.md) 中的范围；技术栈不在这里重新讨论。

### 1.2 核心原则

1. **一个后端进程、一个数据库、一个前端 SPA。** PoC 与 V0.1 都采用 Rust 模块化单体；REST 和 SSE 在同一个 API 进程中处理。
2. **模块按业务能力切分，不按技术层切分。** 每个模块拥有自己的路由、服务、SQL、领域规则和管理的数据表；拒绝全局 `services/`、`repositories/` 万能分层。
3. **数据归属唯一。** 一个表只有一个拥有者模块；其他模块不能直接写它的表，也不能随手复制它的 SQL。
4. **事务边界在服务层。** 需要原子性的写操作在一个数据库事务内完成；跨模块的同事务写入必须调用数据拥有者导出的函数，并把事务句柄传进去。
5. **外部调用不进数据库事务。** AI provider 的网络请求发生在事务之外；流式过程中不持有数据库事务。
6. **规则在服务端。** 学习日、归属校验、时长约束、AI 排除、P0 过滤、任务完成联动都由后端决定，前端不复制规则。
7. **先简单。** V0.1 不引入事件总线、outbox、消息队列、worker、Redis、对象存储、向量库或独立搜索服务；未来引入由 [versions.md](../versions.md) 的版本门槛触发。

### 1.3 V0.1 明确不包含的架构件

- 独立 worker 进程、后台调度、异步任务队列；
- Redis、S3 兼容对象存储、pgvector、独立搜索服务、消息队列；
- 通知渠道、系统推送、邮件服务；
- 多端离线同步、WebSocket、CRDT；
- 微服务拆分、服务间 HTTP 调用、分布式事务；
- 任何 V0.2+ 的界面入口或 API（阶段/子项目/目标标准界面、模板、标签、提醒、报告、附件、共享、学习科学等）。

## 2. 运行时架构

### 2.1 拓扑

```text
浏览器（React SPA）
        │  HTTPS，同源 /api/v1 + SSE
        ▼
反向代理（生产：Caddy/Nginx；开发：Vite dev server 代理）
        │                         │
        │ 静态文件                 │ /api、/healthz 转发
        ▼                         ▼
   Web 构建产物            Rust API 进程（Axum）
                                  │  SQLx 连接池        │ HTTP（仅服务端）
                                  ▼                     ▼
                             PostgreSQL          OpenAI 兼容 AI provider
```

- 生产：单机 Docker Compose 形态为 Nginx + API + PostgreSQL，已提供完整栈（见根 README 的 Docker 部署）；开发可使用本地 API + Vite dev server + PostgreSQL。
- 开发：Web 由 Vite 提供；`/api` 代理到 API，浏览器与 API 始终同源，Cookie 使用 `SameSite=Lax`，不引入跨域 CORS/Cookie 方案。生产环境在同一域名下由反向代理服务器同时提供静态文件与 `/api`。
- API 监听地址与端口由配置给出，推荐本地默认 `127.0.0.1:8080`；Vite 开发服务器默认使用其本地端口。
- SSE 与普通 REST 走同一个 API 进程。SSE 响应由异步 handler 直接写入并保持连接；代理层必须允许流式转发（API 设置 `Cache-Control: no-cache`、`X-Accel-Buffering: no`，部署代理不做响应缓冲）。
- AI 仅由后端调用。浏览器不持有 API Key，也不直接连接 provider；密钥只从服务端环境读取，不进入数据库、响应体或日志。

### 2.2 数据存储

V0.1 只使用 PostgreSQL：

- 全部领域实体、会话、AI 消息与引用、每日档案、记录修订都在 PostgreSQL；
- 知识库 Markdown 正文直接存 `kb_documents.content_md`，不引入对象存储；
- 统计实时查询，不建立指标快照表；
- 业务日期（学习日）以账户时区 + 04:00 分界计算；服务端是唯一计算点，前端只显示服务端返回的学习日。

### 2.3 启动、迁移与配置

- `main.rs` 只负责加载配置、初始化 tracing、建立连接池、执行启动前必需步骤并启动 HTTP 服务；路由与模块的组装集中在 `app.rs`，使集成测试可以直接构建同一套 Router。
- SQL 迁移是版本化文件，放在 `apps/api/migrations/`，由显式命令或启动脚本在服务开始监听前应用；不在请求处理路径中执行迁移。空库能从迁移建出 `data-model.md` 定义的全部 V0.1 表。
- 配置全部来自环境变量，仓库只提交 `.env.example`。建议的最小配置面：

  | 变量 | 用途 | 说明 |
  |---|---|---|
  | `DATABASE_URL` | PostgreSQL 连接串 | 必需；不写入日志 |
  | `API_BIND` | API 监听地址 | 本地默认 `127.0.0.1:8080`；容器内使用 `0.0.0.0:8080` |
  | `COOKIE_SECURE` | 会话 Cookie 是否带 `Secure` | 生产为 `true`；本地 HTTP 开发为 `false` |
  | `AI_PROVIDER` | provider 选择 | `mock` 或 `openai`；未配置时 AI 相关接口返回 `503 ai_not_configured` |
  | `AI_BASE_URL`、`AI_API_KEY`、`AI_MODEL` | OpenAI 兼容 provider | `AI_PROVIDER=openai` 时必需；API Key 只存环境变量 |
  | `RUST_LOG` | tracing 过滤级别 | 可选，默认不打印请求体、Cookie、CSRF token 或密钥 |

  `AI_PROVIDER=mock` 用于 PoC 和本地开发，返回确定性的流式文本与引用，不访问外网；`mock` 不是 V0.1 线上默认模式。该变量需在 PoC 中随 `.env.example` 固定；若需要调整 `api.md` 的配置描述，先同步契约再改实现。

- 健康检查为 `GET /healthz`（不鉴权、位于 `/api/v1` 之外），返回 `200 {"status":"ok"}`；它不触发数据库写入或 AI 调用。

### 2.4 请求处理链路

```text
HTTP 请求
  → 反向代理 / Vite 同源代理
  → Tower 中间件（请求 ID、tracing、统一错误边界）
  → /api/v1 路由
  → 认证 extractor（需要会话的路由）→ CurrentUser
  → 非 GET/HEAD/OPTIONS 的 CSRF 校验（注册、登录除外）
  → handler：路径/查询/请求体解析与字段校验
  → 模块 service：归属校验、领域规则、事务、调用其他模块公开能力
  → 模块 repo：SQLx 查询/写入
  → PostgreSQL
  → 统一响应/错误格式（api.md）
```

- 认证使用服务端会话：Cookie 名 `learna_session`，`HttpOnly; SameSite=Lax; Path=/`，生产带 `Secure`；数据库只存 token 的 SHA-256。所有非安全方法（除注册、登录）校验 `X-CSRF-Token`；详见 [api.md §1.1](api.md#11-认证与-csrf)。
- 所有受保护资源按 `user_id` 作用域访问；不存在或不属于当前用户的资源统一返回 `404`。V0.1 不使用 PostgreSQL RLS，隔离由模块 repository 的 user 条件与集成测试保证。
- 错误在领域/服务层使用统一错误类型，在 HTTP 层映射为 api.md 的错误码与结构；未知错误不返回 SQL/内部细节，由服务端带请求 ID 记录。
- 所有写请求同步完成；V0.1 没有“提交后异步执行”的业务副作用。唯一的外部长连接是 AI 对话的 SSE。

## 3. 后端模块划分

### 3.1 模块总览

V0.1 后端有 7 个业务模块，加 `shared` / `infra` 公共支撑。模块名与职责如下：

| 模块 | 路由归属（`/api/v1` 下，除特别说明） | 拥有的表 | 核心职责 |
|---|---|---|---|
| `accounts` | `/auth/register`、`/auth/login`、`/auth/logout`、`/auth/me`、`/account` | `users`、`sessions` | 注册/登录/退出、Argon2id 密码哈希、会话与 CSRF、当前用户 extractor、显示名与时区修改、学习时区归属 |
| `projects` | `/projects`、`/projects/{projectId}`、`/goals/{goalId}`、`/tasks/{taskId}` | `projects`、`stages`、`goals`、`tasks` | 项目、目标、任务；项目 AI 排除开关；项目/目标/任务归属校验；目标进度实时计算；任务完成写入 |
| `planning` | `/plan`、`/plan-items`、`/plan-items/{planItemId}` | `plan_items` | 每日计划项（Todo）；安排、顺延、取消、完成；同一任务只能有一个未结束计划项 |
| `records` | `/records`、`/records/{recordId}`、`/archives/{date}` | `daily_archives`、`record_sessions`、`record_entries`、`record_revisions` | 一次记录多项目、学习日档案读取、记录修订快照；记录与档案的归属和时长规则 |
| `stats` | `/stats/overview`、`/projects/{projectId}/stats` | 无 | 只读聚合统计：本周、近 30 天、近 7 天活跃、项目分摊、计划完成率、目标进度 |
| `kb` | `/projects/{projectId}/kb/*`、`/kb/folders/{folderId}`、`/kb/documents/{documentId}` | `kb_folders`、`kb_documents` | 项目私有知识库：文件夹树、Markdown 文档、同项目关键词搜索、文档级 AI 排除开关 |
| `ai` | `/projects/{projectId}/ai/chat/sessions`、`/ai/chat/sessions/{sessionId}`、`/projects/{projectId}/ai/chat`、`/ai/parse-record` | `ai_chat_sessions`、`ai_chat_messages` | 项目内对话、上下文构建、P0 过滤、OpenAI 兼容 provider（含 mock）、SSE 事件、引用校验、记录解析候选 |
| `shared` | —（无路由） | 无 | 可注入时钟与学习日计算、UUIDv7、通用错误/映射基础设施、跨模块通用类型 |
| `infra` | —（无路由） | 无 | 配置加载、PostgreSQL 连接池、迁移入口、tracing 初始化、`/healthz` |

> `stages` 表在 V0.1 只有表结构与字段，没有 API、界面和业务操作；属于 `projects` 模块的数据范围。V0.2 才启用阶段操作。

### 3.2 模块职责与公开能力

模块私有内容：`routes.rs` 中的 handler、`service.rs` 中的用例方法、`repo.rs` 中的 SQL、`model.rs` 中的领域/DTO 类型。模块对外只暴露 `mod.rs` 明确重新导出的公共函数和类型。

| 模块 | 对其他模块公开的能力 | 依赖（业务模块） |
|---|---|---|
| `accounts` | `CurrentUser` 认证 extractor、CSRF 校验中间件、会话查找；不向其他模块暴露密码哈希细节 | 无 |
| `projects` | 项目/目标/任务归属校验；`complete_task_in_tx(tx, user_id, task_id)`；AI 上下文所需的项目/目标/任务只读查询 | 无 |
| `planning` | AI 上下文所需的近 14 天计划项只读查询（返回已按 user/project 过滤的数据） | `projects` |
| `records` | AI 上下文所需的近 30 天记录条目只读查询（已应用项目归属与 `ai_excluded` 过滤） | `projects` |
| `stats` | 无对外服务；只读聚合 | 直接读取 `projects`、`planning`、`records` 拥有的表（唯一例外，见 3.4） |
| `kb` | AI 上下文所需的知识库文档只读查询（已应用项目归属与 `ai_excluded` 过滤） | `projects` |
| `ai` | 不向其他模块暴露写能力；只读调用各模块上下文查询 | `projects`、`planning`、`records`、`kb` |

说明：

- 所有 HTTP handler 从 `accounts` 的 extractor 得到 `CurrentUser`；业务模块之间不互相调用账号服务。
- `planning` 完成计划项时，必须在自己的事务中调用 `projects::complete_task_in_tx`，由 `projects` 更新 `tasks.completed_at`；`planning` 不直接写 `tasks`。
- `records` 创建/编辑记录时需要验证条目项目属于当前用户，调用 `projects` 的归属校验；不读取或修改任务、计划表。
- `kb` 的文件夹/文档操作需要验证项目归属；不碰其他模块表。
- `ai` 的上下文构建通过各模块公开的只读函数获取数据，自己只写 `ai_chat_sessions` / `ai_chat_messages`；绝不在 AI 路径中修改项目、计划、记录或知识库。
- 任何模块都不允许导入其他模块的 `repo` 或拼接其表名。发现跨模块需求先判断是否应扩展拥有者的公开 service，而不是绕过边界。

### 3.3 依赖方向

```text
                       ┌──────────────┐
                       │  shared/infra │
                       └──────▲───────┘
                              │ 所有模块可依赖
    accounts（仅认证/CSRF extractor 被路由层使用）
                │
   projects ◄───┼── planning（同事务完成计划项）
      ▲          ├── records
      │          └── kb
      │
      ├────────── stats（只读跨表例外）
      │
      └────────── ai（只读上下文：projects / planning / records / kb）
```

规则：

1. 禁止循环依赖；`projects` 不依赖任何业务模块，`accounts` 不依赖业务模块。
2. `planning`、`records`、`kb` 只向下依赖 `projects`；`ai` 只做只读上下文组合；`stats` 是唯一允许直接读多个模块表的模块。
3. 同模块内按 `routes → service → repo` 调用；repo 不调用 service，service 不返回 HTTP 响应对象。
4. 跨模块需要写同一事务时，传递 `&mut sqlx::Transaction<'_, Postgres>` 给数据拥有者导出的函数，不提交事务，由调用方提交/回滚。
5. 不引入模块间事件、回调注册或动态插件系统；V0.1 的模块协作全部是显式函数调用。

### 3.4 允许的例外

- **`stats` 只读跨表**：统计需要临时 join `record_sessions`、`record_entries`、`plan_items`、`tasks`、`projects`、`goals` 等表；该模块可以写只读 SQL，但**不得写任何表**，并且每条查询都必须带 `user_id` 作用域。其他模块仍不得直接查询这些表。
- 其他模块不允许“顺手 join 一下”不属于自己的表；如需数据，调用拥有者模块的公开查询函数。

## 4. 事务、一致性与跨模块用例

### 4.1 总则

- 一个写请求的原子性由模块 service 决定；HTTP handler 不拥有事务。
- 涉及多个表且业务上必须同时成功的写操作，在 `service` 层用 `PgPool.begin()` 开事务，传给 repo 与跨模块 helper；任一步失败整体回滚。
- **禁止**在事务中调用 AI provider、读取网络、等待 SSE 客户端或做耗时外部调用。
- 只读查询优先使用 `&PgPool`；需要同一响应内保持一致口径的统计接口，可在只读事务内读取（V0.1 统计必须是当时数据库的一致结果）。
- 唯一性/条件约束由 PostgreSQL 承担（如 `plan_items` 部分唯一索引、同父文件夹名称唯一），冲突转成 api.md 的错误码；不依赖“先查再插”规避并发。
- V0.1 不做 ETag/乐观锁/幂等键；编辑冲突按最后写入生效。AI 等外部调用失败后的用户消息保留规则见第 5 节。 
- 写请求成功后由前端按 pages.md 第 6 节失效查询；本架构不引入服务端事件推送或缓存失效总线。

### 4.2 关键事务边界

| 用例 | 同一事务内完成 | 事务拥有者 | 失败/边界 |
|---|---|---|---|
| 注册 | 插入 `users`、插入首条 `sessions` | `accounts` | 邮箱唯一冲突 `409 email_taken`；密码哈希失败或回滚则不产生用户/会话 |
| 登录 | 校验凭据、创建 `sessions`、更新必要时间戳 | `accounts` | 错误凭据不区分邮箱/密码；不产生会话 |
| 项目/目标/任务创建与修改 | 单表写入；任务/目标归属校验在同一 service 调用中完成 | `projects` | 归属不符返回 404；目标进度不落库，读取时计算 |
| 安排/顺延/取消计划项 | `plan_items` 状态/日期更新 | `planning` | 违反“同一任务仅一个未结束计划项”由数据库约束拦截并映射 409；取消是把计划项置 `cancelled`，不删除任务 |
| 完成计划项 | 更新 `plan_items.status='done'`、设置计划项 `completed_at`；若任务尚未完成则更新 `tasks.completed_at` | `planning` 事务中调用 `projects::complete_task_in_tx` | 任一步失败全部回滚；任务完成状态不通过任务接口设置 |
| 创建记录 | 取得/创建当日 `daily_archives`；插入 `record_sessions`、`record_entries`、`record_revisions`（`revision_no = 1`） | `records` | 项目归属、条目去重、时长合计在事务前后校验；失败不产生任何可见数据 |
| 编辑记录 | 追加 `record_revisions`（新 revision）；整体替换 `record_entries`；更新 `record_sessions` | `records` | 新条目属于新 ID；`learnedOn`、`occurredAt`、`createdVia` 保持不变；失败不留下新修订 |
| 知识库文件夹创建/移动/重命名、删除 | 单表写入；移动时在事务内校验目标父目录、同项目、非自身/后代 | `kb` | 非空文件夹删除返回 409；重名按同项目同父级（大小写不敏感）处理，冲突按 api.md 映射 |
| 知识库文档新建/修改/删除 | 单表写入；文件夹/项目归属校验 | `kb` | 删除为物理删除；文档级 `ai_excluded` 只影响后续 AI 上下文 |
| AI 对话 | 见第 5 节：用户消息单独保存；provider 调用不在事务内；成功后在独立事务中保存助手消息 | `ai` | 开始流前拒绝（项目不存在/关闭 AI/未配置 provider）不创建会话或用户消息；流开始后失败保留用户消息、不写助手消息 |
| AI 记录解析 | 不写数据库 | `ai` | 只返回候选；用户确认后由 `records` 接口保存；模型/解析失败返回错误 |

### 4.3 各模块的边界规则

**accounts**

- 除 `POST /auth/register`、`POST /auth/login` 外，`/api/v1` 下的写请求先校验 CSRF。会话无效/过期返回 401，CSRF 失败返回 403。
- 会话 token 只在响应中通过 Cookie 发出；数据库只保存 SHA-256，任何日志不得打印 Cookie、token 或 CSRF 值。
- 账户时区变更只影响后续计算的学习日与时间窗口；不迁移历史记录日期。

**projects**

- 项目状态只是标签；不因暂停/完成/归档阻止其他模块写入。
- 目标进度只在读取时按任务完成情况或手动百分比计算，不在 `goals` 中保存冗余进度。
- 任务完成只能由计划项完成触发；`PATCH /tasks/{id}` 不接收完成状态字段。

**planning**

- 计划项是每日 Todo 与学习安排的唯一载体；一个任务同时最多一个未结束（非 cancelled / 非 done）的计划项，由数据库部分唯一索引兜底。
- 完成计划项行为见 api.md 3.5；计划项的完成不可在 V0.1 撤销。

**records**

- 学习日由 `accounts` 提供的账户时区 + 服务端时钟经 `shared::clock` 计算；请求体不能指定 `learnedOn` 或 `occurredAt`。
- 总时长与项目分条目时长保持各自口径：`record_sessions.total_minutes` 与各条目分钟数之和可以不等，但条目之和不得超过总时长。
- 记录与档案写入、读取都验证项目归属；A 账户的记录对 B 账户如同不存在。

**kb**

- 项目内文件夹树和文档全部按项目归属隔离；搜索只覆盖当前用户当前项目的文档。
- 关键词搜索用 PostgreSQL `ILIKE`（V0.1 契约明确的最小实现）；后续版本再引入全文索引/独立搜索。
- 文档级 `ai_excluded` 是 V0.1 已确认保留的实现细化，AI 上下文不得读取被排除文档。

**stats**

- 无写接口；计算窗口与口径完全沿用 [data-model.md §4](data-model.md#4-派生指标口径v01) 与 [api.md §3.7](api.md#37-统计)。不得把总时长与项目分摊混用。
- 当前学习日由服务端时钟实时决定；在跨过 04:00 后统计自然变化，不缓存日快照。

**ai**

- 详见第 5 节；不保存摘要、不提供工具调用、不写业务数据、不做跨项目检索。

### 4.4 共享内核

`shared` / `infra` 只放真正跨模块且无业务规则的内容：

- `shared::clock`：可注入时钟与学习日计算（时区、04:00 分界）以及时间窗口计算辅助；由测试替换时钟覆盖 03:59/04:00 与跨越周界。
- `shared::id`：应用侧生成 UUIDv7。
- `shared::error`：统一错误类型/映射基础；HTTP 层组装 `api.md` 定义的错误响应与请求 ID。
- `infra::config`：环境变量解析与默认值；拒绝在生产环境使用不安全的 Cookie 配置。
- `infra::db`：`PgPool` 创建、迁移入口、数据库事务辅助；不在此处封装业务 repository。
- `infra::telemetry`：tracing 初始化、请求 ID 关联；日志不出现在错误响应中的内部细节。

不在 `shared` 中放：通用 CRUD repository、项目/目标模型、认证用户业务规则、SQL 表访问封装。跨模块共享业务逻辑应通过拥有者模块的公开 service，而不是抽到“common”里。

## 5. AI 模块设计

### 5.1 内部分工

```text
ai/
├─ mod.rs
├─ routes.rs        # HTTP 入口与 SSE 响应
├─ service.rs       # 对话用例、解析用例、消息保存时机
├─ repo.rs          # ai_chat_sessions / ai_chat_messages 的 SQL
├─ model.rs         # 会话、消息、引用、事件等类型
├─ context.rs       # 当前项目上下文组装：projects / planning / records / kb
├─ p0.rs            # P0 规则过滤
├─ provider.rs      # AiProvider trait、OpenAI 兼容实现、mock 实现
├─ sse.rs           # meta / delta / done / error 事件编码
└─ parse.rs         # AI 记录解析：请求、JSON Schema 校验、候选映射
```

- `routes.rs` 只做鉴权、解析请求、调用 `service`、写 SSE；不把上下文拼接、P0 过滤或 provider 调用写进 handler。
- `context.rs` 是 AI 读取业务数据的唯一入口：它调用 `projects`、`planning`、`records`、`kb` 导出的只读上下文函数，不在 `ai` 的 SQL 里直接查别的模块表。
- `provider.rs` 抽象统一的流式/非流式调用，实现 `mock` 与 `openai` 两种 provider；HTTP 层不依赖具体 provider。
- `sse.rs` 只负责 SSE 帧编码与错误映射；`service.rs` 决定什么时候可以发送 `done`、什么时候写助手消息。
- `parse.rs` 只生成并校验候选数据；任何情况下不调用 `records` 写库。

### 5.2 AI 对话流程

`POST /api/v1/projects/{projectId}/ai/chat`：

1. 认证与 CSRF 校验；校验 `message`、`sessionId`。
2. 校验项目属于当前用户且 `projects.ai_excluded = false`；否则 `404` / `409 ai_excluded`。
3. 读取 provider 配置；未配置返回 `503 ai_not_configured`。项目不存在、关闭 AI 或配置缺失产生的响应按 api.md 为普通 JSON 错误，不开启 SSE。
4. 取得或创建会话；把本次用户消息以用户原文写入 `ai_chat_messages`（不写过滤后文本），并记录会话标题等必要字段。**此时不开启数据库事务跨过流式响应。**
5. `context.rs` 每次请求重新构建当前项目上下文：
   - 项目基础信息；目标及进度；任务；近 14 天计划项；近 30 天记录条目；知识库文档标题与正文。
   - 跳过 `record_entries.ai_excluded = true`、`kb_documents.ai_excluded = true` 的数据；`projects.ai_excluded = true` 时已在第 2 步拒绝。
   - 项目状态不参与过滤。
6. 取会话中最近 30 条已完成用户/助手文本消息（含本次用户消息）作为对话历史；超出部分不发送，不生成摘要。
7. 对用户输入、历史消息、上下文统一应用 P0 规则；命中的类别通过 `meta.redactions` 告知前端。**被过滤的内容不写回消息表。**
8. 通过 provider 流式生成：向浏览器发送 `meta`，再发送多个 `delta`；引用协议只接受本次提供的来源编号。
9. 流成功结束：校验并构建引用列表，写入助手消息（包含模型信息与引用），发送 `done`。
10. 流开始后 provider 失败：发送 `error` 事件，不写助手消息，保留已写入的用户消息。客户端中断连接：不写助手消息；用户再次发送即新请求。

约束：

- 30 条窗口是 V0.1 的硬上限；V0.1 不生成摘要、不保存长期记忆、不做工具调用。
- 引用只允许来自本次上下文提供的来源编号；`href` 规则见 api.md §3.9。
- 若上下文不足，系统提示应要求模型明确说明无法判断。该要求需用 mock 与真实 provider 的提示词/验收测试验证。
- 现有会话在项目关闭 AI 后仍可查看和删除，但不能再发起新对话；这与 api.md 3.2 一致。

### 5.3 AI 记录解析

`POST /api/v1/ai/parse-record`：

- 读取当前用户可用的项目列表作为候选映射上下文；不访问跨项目数据或关闭 AI 的项目。
- 调用 provider（非流式 JSON 输出或等价的结构化响应），用 JSON Schema 校验 `candidate` 结构；解析失败返回 `502 ai_parse_failed`。
- 只返回 `candidate`；**不写 `record_sessions`、`record_entries`、`daily_archives` 或修订表**。
- 日期、项目、时长、内容都由前端展示为可编辑字段；保存走 `POST /records`，保存时传 `createdVia: "ai_assisted"`。
- P0 过滤与 provider 错误处理复用 `p0.rs` 和 `provider.rs`；解析接口不需要 SSE。

### 5.4 Provider 与配置

- `openai`：使用 `AI_BASE_URL`、`AI_API_KEY`、`AI_MODEL` 调用 OpenAI 兼容接口；连接失败、超时、上游错误不把密钥或原始异常细节传给前端。
- `mock`：不访问外网，按固定规则产生可流式输出的回答与引用；测试中用它记录实际发给模型的请求，以断言 P0 过滤与排除规则生效。
- provider 调用自身不得写数据库；消息持久化时机由 `service.rs` 掌控。异步流式在内存中进行，V0.1 不引入后台 worker。

## 6. 前端架构

### 6.1 原则与分层

- React + TypeScript + Vite SPA；服务端状态由 TanStack Query 管理；不引入 Redux、Zustand 或全局事件总线。
- 认证状态只存内存，刷新后通过 `/auth/me` 恢复；CSRF token 从会话响应获取，在写请求中放入 `X-CSRF-Token`。
- 页面（`pages/`）负责路由级组合；功能（`features/`）拥有查询/变更 hooks、表单校验调用和局部组件；共享层（`shared/`）只放 API 客户端、生成类型、通用 UI 与工具。
- 不做乐观更新；写请求成功后按 [pages.md 第 6 节](pages.md#6-查询失效对照表) 失效查询，提交期间禁用提交入口。
- 所有用户可见的数据格式、学习日、来源引用都以服务端为准；前端不自行计算 04:00 学习日。

### 6.2 目录与代码映射

```text
apps/web/
├─ index.html
├─ package.json
├─ tsconfig.json
├─ vite.config.ts
└─ src/
   ├─ main.tsx
   ├─ app/
   │  ├─ App.tsx
   │  ├─ router.tsx
   │  ├─ providers.tsx              # QueryClient、Auth provider、全局错误边界
   │  └─ layouts/
   │     ├─ AuthLayout.tsx
   │     └─ AppLayout.tsx
   ├─ pages/
   │  ├─ auth/                      # /register、/login
   │  ├─ today/                     # /
   │  ├─ projects/                  # /projects、/projects/:projectId
   │  ├─ records/                   # /records/new、/records/:recordId/edit
   │  ├─ archives/                  # /archives/:date
   │  ├─ stats/                     # /stats
   │  ├─ kb/                        # /projects/:projectId/kb
   │  ├─ ai/                        # /projects/:projectId/ai 及会话路由
   │  └─ settings/                  # /settings
   ├─ features/
   │  ├─ auth/                      # AuthContext、auth hooks、登录/注册表单
   │  ├─ projects/                  # 项目/目标/任务 hooks 与组件
   │  ├─ planning/                  # 今日计划、安排/顺延/取消/完成
   │  ├─ records/                   # 记录编辑、档案查询、计时器与失效逻辑
   │  ├─ stats/                     # 统计 hooks 与 ECharts 包装
   │  ├─ kb/                        # 文件树、Markdown 编辑、搜索
   │  └─ ai/                        # 会话列表、流式发送、候选解析
   ├─ shared/
   │  ├─ api/
   │  │  ├─ client.ts               # 请求封装：credentials、CSRF、错误归一化
   │  │  ├─ sse.ts                  # fetch + ReadableStream 的 SSE 解析
   │  │  ├─ errors.ts
   │  │  └─ generated/              # OpenAPI → TS 生成物，不手改
   │  ├─ ui/                        # 通用 UI 原语与布局组件（shadcn/ui 约定）
   │  └─ lib/                       # 展示格式化、hooks、错误文案映射
   └─ styles/
```

说明：

- 路由按 pages.md 第 1 节实现；当前 `pages/` 的 `today`、`projects`、`records` 等与路由一一对应。数据查询 hooks 放在对应 `features/` 中，页面只做布局与事件组合。
- `features/records/` 同时拥有记录与每日档案，因为二者在业务上同属一个领域；页面 `archives/` 只组合这些 hooks。
- 生成类型进入 `shared/api/generated/`，不手改；不要在各页面重复定义接口类型。OpenAPI 3.1 规格由后端生成并接入 `openapi-typescript`；在生成物上薄封装 `client.ts`（credentials、CSRF、错误体解析）。
- SSE 不走 `EventSource`：AI 对话是带 CSRF 的 POST 请求，使用 `fetch` + `ReadableStream` 解析 `meta` / `delta` / `done` / `error`，与会话状态一起由 `features/ai/` 管理。
- 计时器只在记录页面本地运行，不持久化倒计时状态；保存时把分钟数提交到记录接口。
- 首页、项目详情、档案、统计的数据失效遵循 pages.md 第 6 节；跨功能失效通过共享 query key 约定或统一失效范围完成，不能依赖人工刷新页面。
- V0.1 不加入未来功能的页面入口或占位按钮；V0.2+ 的模板/标签/提醒/报告/学习科学等前端模块在对应版本才创建。

### 6.3 认证与请求流

- App 启动调用 `GET /auth/me`；成功则写入内存中的 user、csrfToken、currentLearningDate；401 则跳转 `/login`。
- 受保护路由由路由守卫检查内存认证状态；写请求由 `client.ts` 加 `X-CSRF-Token`，不把 token 存到 localStorage。
- 401 统一清除会话状态并跳登录页；403 `csrf_failed` 可先尝试 `/auth/me` 刷新再提示重试；409/400/502/503 按 api.md 错误码展示可读提示。
- 同一来源的 Cookie 依赖 `credentials: 'include'`；开发使用 Vite 代理，生产由反向代理同源提供 `/api` 与 SPA，因此不启用 CORS。

## 7. 项目整体结构

### 7.1 仓库树（PoC 起点与 V0.1 方向）

以下为 V0.1 的整体目录约定。标有“PoC 起点”的部分在 P0 就需要建立；PoC 阶段不要求实现全部页面和接口，但目录与模块边界应从一开始保持一致。V0.1 的部署文件已在 PoC 通过后补齐（Dockerfile、nginx.conf 与 compose 完整栈）。

```text
learna/
├─ Cargo.toml                       # workspace: members = ["apps/api"]
├─ Cargo.lock
├─ .gitignore                       # target/、node_modules/、.env 等
├─ .env.example                     # 配置示例，不含真实密钥
├─ docker-compose.yml               # 完整部署栈（Nginx + API + PostgreSQL）；也可只启动 postgres 本地开发
├─ docs/
│  ├─ design.md
│  ├─ mvp.md
│  ├─ versions.md
│  └─ v0.1/
│     ├─ README.md
│     ├─ architecture.md            # 本文件
│     ├─ data-model.md
│     ├─ api.md
│     ├─ pages.md
│     ├─ poc.md
│     └─ poc-report.md              # PoC 执行后新增
├─ apps/
│  ├─ api/                          # V0.1 唯一后端 crate（Rust workspace member）
│  │  ├─ Cargo.toml
│  │  ├─ openapi.json               # 生成的 OpenAPI 3.1 规格
│  │  ├─ migrations/                # SQLx 版本化迁移
│  │  ├─ seeds/                     # PoC 种子数据脚本
│  │  ├─ src/
│  │  │  ├─ lib.rs                  # 导出 app 与模块，供集成测试使用
│  │  │  ├─ main.rs                 # 入口：配置、tracing、db、启动
│  │  │  ├─ app.rs                  # AppState、路由组装、/healthz
│  │  │  ├─ config.rs
│  │  │  ├─ infra/
│  │  │  │  ├─ mod.rs
│  │  │  │  ├─ db.rs                # 连接池、迁移入口
│  │  │  │  └─ telemetry.rs         # tracing/请求关联
│  │  │  ├─ shared/
│  │  │  │  ├─ mod.rs
│  │  │  │  ├─ clock.rs             # 可注入时钟、学习日与时间窗口
│  │  │  │  ├─ error.rs             # 统一错误与 HTTP 映射
│  │  │  │  └─ id.rs                # UUIDv7
│  │  │  └─ modules/
│  │  │     ├─ mod.rs
│  │  │     ├─ accounts/            # users、sessions、认证与 CSRF
│  │  │     ├─ projects/            # projects、stages、goals、tasks
│  │  │     ├─ planning/            # plan_items
│  │  │     ├─ records/             # daily_archives、records、revisions
│  │  │     ├─ stats/               # 只读统计
│  │  │     ├─ kb/                  # kb_folders、kb_documents
│  │  │     └─ ai/                  # 对话、上下文、P0、provider、SSE、解析
│  │  └─ tests/
│  │     ├─ common/                 # 测试库、测试 Router、fixtures
│  │     ├─ auth.rs
│  │     ├─ core_flow.rs
│  │     └─ ai_flow.rs
│  └─ web/                          # React + TypeScript + Vite SPA
│     ├─ package.json
│     ├─ tsconfig.json
│     ├─ vite.config.ts
│     ├─ index.html
│     └─ src/                       # 结构见 6.2
```

补充约定：

- **只有一个后端 crate**：`apps/api`。模块之间是 Rust 模块，不是独立 crate；不创建 `apps/worker`、`crates/domain` 等拆分。`Cargo.toml` 仍是 workspace 形式，为后续版本留出成员位置，但 V0.1 不预建未来 crate。
- **OpenAPI 产物**：`apps/api/openapi.json` 为后端生成的 3.1 规格；Web 通过 `openapi-typescript` 生成类型到 `apps/web/src/shared/api/generated/`。生成工具与脚本在 PoC H6 固化。
- **迁移**：`apps/api/migrations/` 由 SQLx 管理，一个迁移目录；表结构与 `data-model.md` 对应，不手工在数据库里建表。
- **种子数据**：`apps/api/seeds/` 只用于 PoC 与本地验证，不进入生产迁移；具体命令在 PoC 中固定。
- **部署**：`docker-compose.yml` 在 PoC 阶段只负责启动 PostgreSQL；V0.1 收尾阶段已扩展为完整单机栈（Nginx Web + API + PostgreSQL，见根 README 的 Docker 部署章节），部署编排不阻塞 PoC。
- **根目录不建多语言 monorepo 工具链**：前端包管理器使用 `npm`（PoC 暂定）；后端使用 Cargo；两者通过生成的 OpenAPI 类型衔接，不需要额外的包管理/任务编排框架。

### 7.2 模块内部模板

每个后端业务模块的最小结构：

```text
modules/<name>/
├─ mod.rs        # 声明子模块；只导出真正对外的 service/上下文查询类型
├─ routes.rs     # Axum router 片段与 handler；只做输入解析、调用 service、响应映射
├─ service.rs    # 用例编排、归属规则、事务边界、跨模块公开调用
├─ repo.rs       # 本模块表的 SQL；不访问其他模块拥有的表
├─ model.rs      # 领域类型、请求/响应 DTO（DTO 的 JSON 形状与 api.md 一致）
└─ ...           # 模块专属拆分，例如 accounts/auth.rs、ai/context.rs
```

- 例：`records/service.rs` 编排 `create_record` / `edit_record` / `get_archive`；`projects/service.rs` 暴露 `complete_task_in_tx` 与上下文查询；`ai/service.rs` 负责会话流程，provider 细节在 `ai/provider.rs`。
- 测试文件按用例或模块组织，不强制每个模块同名测试文件；纯领域规则与路由集成测试分开。

### 7.3 与 PoC 计划的对应关系

| PoC 假设/阶段 | 架构落点 | 主要产出 |
|---|---|---|
| P0 骨架 / H1 | `Cargo.toml`、`apps/api` 基础结构、`infra/db`、迁移、`docker-compose.yml`、`apps/web` 骨架、`/healthz` | 空库可迁移；API/Web 可启动；测试入口可运行 |
| P1 认证 / H2 | `modules/accounts` 的路由、service、repo、auth/CSRF；`CurrentUser` | Cookie 会话、CSRF 403、退出后旧会话失效 |
| P2 核心规则 / H3、H4 | `shared/clock`、`projects`、`planning`、`records`、`stats` | 学习日/统计单测、记录事务与修订、隔离测试 |
| P3 最小 Web / H6 | `apps/web` 的 `app/pages/features/shared`、OpenAPI 生成类型、Vite 代理 | 浏览器主路径走通、类型可编译 |
| P4 KB 与 AI / H5 | `modules/kb`、`modules/ai`（context、p0、provider、sse、parse） | mock SSE、排除与 P0 过滤、解析不落库 |
| P5 决策 | 文档化偏差，写 `poc-report.md` | Go / 修正方案 / 不通过 |

PoC 中 H5 的 provider 必须可替换为 mock；`AI_PROVIDER=mock` 与真实 provider 走同一 service、context、P0 与 SSE 边界，只替换 `provider.rs` 的实现。

## 8. 横切规则与测试边界

### 8.1 配置、安全与日志

- `.env` 不提交；`.env.example` 只列变量名与占位值，不写真实凭证。
- 日志通过 `tracing` 输出；记录请求 ID、路由与错误类别，不记录 Cookie、CSRF token、密码、完整 AI 请求正文或 API Key。AI provider 的错误细节在上游响应中脱敏。
- 所有 SQL 使用 SQLx 参数绑定，不拼接不可信输入；动态排序/过滤如果出现，必须白名单。V0.1 契约下多数查询是固定 SQL。
- CSRF 校验覆盖除注册/登录外的非 GET/HEAD/OPTIONS 请求；退出也会使旧会话失效；`GET /auth/me` 在会话过期时返回 401。
- 时间计算统一使用账户时区与 04:00 学习日；服务端不接受客户端日期来决定记录归属日。
- 每个 HTTP 错误响应沿用 api.md 的错误体和请求 ID，不新增不兼容的错误格式。

### 8.2 测试分层

- **领域/单元测试**：学习日 03:59/04:00 与周起点、时间窗口、目标进度、P0 过滤、AI 排除与引用校验等纯逻辑；使用可注入时钟与 mock provider，不依赖真实时间/external API。 
- **数据库/服务测试**：针对真实 PostgreSQL 运行迁移、记录/计划/KB 的关键事务与约束；用 user 隔离断言跨账户访问按契约返回 404。测试数据的准备/清理方式（事务回滚或独立测试 schema）在 PoC 中固定。
- **HTTP 集成测试**：通过 `app.rs` 暴露的 Router 测试认证、CSRF、错误映射、SSE 事件序列；AI 用 mock provider，记录实际请求以断言 P0 与排除规则。
- **前端**：先依赖 TypeScript 类型检查、Vite 构建与主路径手工验收；不在 PoC 引入大型 E2E 框架。生成的 OpenAPI 类型必须参与编译，不能手写重复类型。
- **H6 契约**：OpenAPI 规格生成成功，`openapi-typescript` 生成类型被 Web 编译使用；实现偏离 `api.md` 时先更新契约/规格再改代码。

### 8.3 不在本架构内的实现问题

以下问题在 PoC 或落地开发计划中定案，但不得违背本文件的模块边界与已确认技术栈：

- SQLx 使用编译期宏还是运行时查询，以及具体测试数据库隔离策略（README §7 PoC 验证项）。
- 生成 OpenAPI 3.1 规格的后端工具（如 utoipa/aide 等）与生成脚本位置；契约要求是 OpenAPI 3.1 + `openapi-typescript`。
- AI mock provider 的选取方式与测试用响应内容（`AI_PROVIDER=mock` 的最小实现）。
- PostgreSQL 连接池参数、日志采样、生产部署端口与域名；这些不影响模块与数据所有权。

## 9. 后续演进挂点

本文件不为未来版本预建模块，只保留以下清晰挂点，避免后续推倒：

- **V0.2**：阶段/子项目/目标标准启用会扩展 `projects` 与其界面；不会改变 `planning`/`records` 的拥有关系。
- **V0.3**：AI 的预授权、工具/动作、上下文检索会扩展 `ai` 模块与相关表；外部 AI 网关、worker/Redis 按 [versions.md](../versions.md) 引入，不在 V0.1 预造。
- **V0.4**：掌握度与学习科学将作为独立模块引入，消费已有记录与知识库数据，不把算法塞进 `stats` 或 `records`。
- **V0.5**：知识库版本/公共文档/附件与存储能力扩展 `kb` 及相关基础设施；V0.1 的文档模型与模块边界不阻止该演进。
- **V0.6**：桌面/移动客户端复用同一 API 与领域规则；需要客户端框架与离线队列的另行设计。
- **V1.0**：团队/多用户共享、权限、协作等进入前先补设计；V0.1 不提前为这些能力增加表和接口。

## 10. 变更记录

- 2026-12-16：创建 V0.1 实现架构与模块设计（运行时、7 个业务模块、依赖与事务边界、AI 切面、前端结构、项目目录、PoC 映射）。
