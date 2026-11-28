# M12 AI 智能服务模块

**契约状态：** 学习分析 2 端点 ✅ **已实现**（`POST /api/v1/ai/analysis`、`GET /api/v1/ai/status`）；AI 提案接口 ❓ 未设计；内部端点中 `learning/analyze` + `status` 已实现，其余 4 个仍为 501 占位
**实现状态：** Rust `ai_task` ✅ 分析链路可用（取数 + 编排 + 结构二次校验，不写业务表）；`AiClient` ✅ 90s 超时、GET/POST；Python `ai-service` ✅ LLM provider 抽象 + 严格 Schema + Prompt 管理，内部鉴权 fail-closed（启动期 + 请求期双闸门）；`plan_change` 🟡 仍为空壳
**依据：** PRD §14（AI 能力与密钥管理）、§16.4（可解释性）、§3.2（AI 深度学习分析属后续版本）、§18 第 16 项；ERD §5.5 `ChangeProposal`；TAD §6.4（异步任务机制）、§11.9

## 1. 职责与边界

**做什么**：

| 层 | 职责 | 状态 |
|---|---|---|
| Rust `ai_task` | 取本用户学习数据 → 调 Python → 二次校验结构 → 返回。**不写任何业务表** | ✅ 分析链路可用 |
| Rust `plan_change` | 变更提案：AI 建议的调整（改期、调优先级、阶段切换），须用户确认才生效 | 🟡 空壳（本阶段未动） |
| Rust `AiClient` | 调 Python 内部端点，90s 超时、错误截断、内部 token，GET/POST 双方法 | ✅ 可用 |
| Python `ai-service` | LLM 调用、提示词、结构化输出校验、密钥管理 | ✅ 学习分析可用 |

**能力清单（PRD §14.1 九项，按落地成本排序）**：

| # | 能力 | 依赖 | 建议顺序 |
|---|---|---|---|
| 1 | 生成项目阶段、子目标和里程碑 | M04 契约（**已冻结**） | ① 最先做 |
| 2 | 生成知识点 / 技能点结构 | M03（契约未设计） | ③ |
| 3 | 规划学习任务 | M04 契约（已冻结） | ① |
| 4 | 提出阶段切换建议 | M04 状态机 + `ChangeProposal` | ② |
| 5 | 推荐项目资源分配 | M02 重要程度 + M04 调度 | ④ |
| 6 | 评价学习证据、提出掌握等级建议 | M06（算法未定）+ M05 | ⑤ |
| 7 | 分析错题和薄弱知识点 | M08（模型未锁定） | ⑥ |
| 8 | 生成练习题候选 | M08 | ⑥ |
| 9 | 分析学习趋势 | M11（无数据源） | ⑦ |

**v1 已落地的能力（2026-11-28）**：与上表不同，这五项是**对已有数据的回顾性分析**，不产生新的领域对象，因此不依赖 M04/M06/M08/M11 的未决契约：

| 能力 | `analysis_type` | 输入 | 输出侧重 |
|---|---|---|---|
| 学习记录总结 | `session_summary` | `learning_sessions` | 学了什么 / 投入多久 / 产出什么 |
| 学习内容分析 | `content_analysis` | `learning_contents` + `project_contents` | 类型分布、状态分布、覆盖与推进 |
| 问题与困难分析 | `problem_analysis` | `sessions.problems` + 停滞任务 + 证据缺口 | 卡点、停滞、可量化的异常 |
| 学习成果总结 | `achievement_summary` | 时长 + 活动 + `learning_evidence` | 可验证的产出，不做鼓励式评价 |
| 后续学习建议 | `next_steps` | 上述全部 | 可立即执行的动作 + 依据 |

五类共用同一份输出结构（`headline` / `findings` / `problems` / `suggestions` / `data_note`），差异只在提示词侧重点。共用结构的理由：Rust 与前端各只需一套 DTO；分开会让五个几乎相同的结构在三种语言里各维护一遍，而用户看不出区别。

**为什么先做分析而不是路线生成**：§10 原建议先做「路线生成」，理由是 M04 契约已冻结。但那条链路的产物要落 `roadmaps` + `stages` 两张表并处理 `draft` 状态机，属于「AI 直接产出业务对象」；本阶段的硬约束是「AI 建议与正式业务数据严格分离、不得未经确认修改数据」。分析类能力天然满足——**没有落库目标，就没有越权写入口**。

**不做什么**（红线，违反即设计失败）：

| 不做 | 依据 |
|---|---|
| **Rust 侧不直连 LLM**。`ENCRYPTION_MASTER_KEY` 与所有 provider key 只在 Python 侧 | PRD §14.2（密钥不得进前端/日志）、§16.1 |
| **AI 不得直接写生效数据**。所有产出先落 `draft` 或 `change_proposals.pending`，由用户动作转正 | PRD §4.4、§4.5、§14.1「AI 输出应区分草稿、待确认建议和已确认数据」 |
| **AI 不做判定**。阶段完成、掌握度认定最终由用户确认 | PRD §4.4、§7.2 |
| **占位接口不得向用户表现为已完成能力** | PRD §14.3 |
| **AI 不得擅自修改用户设置的基础重要程度** | PRD §5.1 |

**最后一条的工程含义**：`importance_level` 是用户长期偏好的表达，AI 只能读不能写。若某天要实现「AI 建议调整重要程度」，必须走 `ChangeProposal` 并明确标注为建议，且不能自动应用。

## 2. 目录与文件形态

```text
backend/src/modules/ai_task/        ✅ 分析链路
├── mod.rs                          # 只做声明 + re-export，不写逻辑
├── dto.rs                          # 对外契约 / 对内报文 / 取数行结构，三组刻意分开
├── handler.rs                      # POST /ai/analysis、GET /ai/status
├── service.rs                      # 编排：校验 → 取数 → 调 Python → 二次确认（不写业务表）
├── context.rs                      # 五条取数 SQL：owner 过滤 + 软删排除 + 条数/文本限量
└── rules.rs                        # 类型解析、窗口边界、字符截断、空数据拦截（纯函数 + 单测）

backend/src/modules/plan_change/    🟡 空 mod.rs（本阶段未动）
├── mod.rs
├── dto.rs                          # 待建：ProposalItem / AcceptProposalRequest
├── handler.rs                      # 待建：列表 / 详情 / accept / reject
├── service.rs                      # 待建：提案 CRUD + 接受时的领域校验编排
└── payload.rs                      # 待建：各类提案 payload 的结构校验（不能绕过领域规则）

backend/src/infrastructure/ai_client/   ✅
├── mod.rs                          # pub use client::AiClient
└── client.rs                       # new / post_internal / get_internal（90s 超时、错误截断、token）

backend/src/router/ai.rs            ✅ 挂到 /api/v1/ai，随业务路由一起过 auth 中间件

ai-service/                         ✅ 学习分析可用
├── app/main.py                     # FastAPI + lifespan 闸门（内部 token / 提示词模板）+ /healthz
├── app/api/internal/
│   ├── router.py                   # prefix=/internal，统一 require_internal_token
│   ├── auth.py                     # X-Internal-Token 校验（fail-closed），错误走 ApiResponse 信封
│   ├── deps.py                     # get_llm_client：测试可注入 MockTransport，端点代码不变
│   ├── errors.py                   # LlmError → 统一信封；provider 原始响应只进日志
│   ├── learning.py                 # POST /internal/learning/analyze   ✅ 真实实现
│   ├── status.py                   # GET  /internal/status            ✅ 只回 llm_configured + model
│   ├── roadmaps.py                 # POST /internal/roadmaps/generate        → 501
│   ├── plans.py                    # POST /internal/plans/propose-adjustment → 501
│   ├── reports.py                  # POST /internal/reports/generate         → 501
│   └── documents.py                # POST /internal/documents/parse          → 501
├── app/llm/
│   ├── client.py                   # OpenAI 兼容 /chat/completions，强制 json_object
│   └── errors.py                   # NotConfigured / Timeout / UpstreamError / OutputInvalid
├── app/prompts/
│   ├── registry.py                 # 模板加载 + 占位符渲染 + 启动期完整性检查
│   └── templates/                  # _system.md + 5 个分析类型各一份（.md 随 app 打包）
├── app/schemas/analysis.py         # 请求 / LLM 输出模型，全部 extra="forbid"
├── app/schemas/base.py             # ApiResponse + schema_version="v1"
└── app/config/settings.py          # 内部 token + LLM 三要素（base_url / api_key / model）
```

**为什么 Python 侧不按业务模块拆**：Python 的职责是「文本进、结构化 JSON 出」，它**不理解领域模型**——它不知道什么是 `superseded` 路线，也不需要知道。按业务拆成 12 个包会诱导把领域规则写进提示词与 Python 代码，形成两套规则。现状的「按端点类型拆（roadmaps / plans / learning / reports / documents）」是对的：一个端点对应一类产出结构。

## 3. 契约映射

**对外（浏览器 → Rust）**：

| 方法 | 路径 | 状态 |
|---|---|---|
| POST | `/api/v1/ai/analysis` | ✅ 已实现（同步，30s 级等待） |
| GET | `/api/v1/ai/status` | ✅ 已实现（永不 5xx，供前端降级提示） |
| POST | `/api/v1/ai/roadmaps/generate` | ❓ |
| POST | `/api/v1/ai/plans/propose` | ❓ |
| GET | `/api/v1/ai/tasks/{id}` | ❓（若走异步） |
| GET | `/api/v1/proposals` | ❓ |
| GET | `/api/v1/proposals/{id}` | ❓ |
| POST | `/api/v1/proposals/{id}/accept` | ❓ |
| POST | `/api/v1/proposals/{id}/reject` | ❓ |

**`POST /api/v1/ai/analysis` 要点**：

| 项 | 取值 |
|---|---|
| 请求 | `{ analysis_type, period_days?, project_id?, focus? }` |
| `analysis_type` | `session_summary / content_analysis / problem_analysis / achievement_summary / next_steps` |
| `period_days` | 1–365，缺省 30，越界 422（不静默 clamp） |
| 响应 | `{ analysis_type, headline, findings[], problems[], suggestions[], data_note, model, generated_at, context{} }` |
| `context` | 本次实际读取的计数与 `truncated` 标记（PRD §16.4：用户要能判断依据） |
| 分级 | `problem.severity` / `suggestion.priority` 统一用 `high / medium / low` 三值 |
| 落库 | **无**。响应即全部产物，服务端不保存分析结果（见 §5） |

**对内（Rust → Python）**：

| 端点 | 状态 |
|---|---|
| `POST /internal/learning/analyze` | ✅ 已实现 |
| `GET /internal/status` | ✅ 已实现（只回 `llm_configured` + `model`，不回 key 连掩码都不回） |
| `POST /internal/roadmaps/generate` | 501 |
| `POST /internal/plans/propose-adjustment` | 501 |
| `/internal/reports/*` | 空 router |
| `/internal/documents/*` | 空路由 |
| `GET /healthz` | ✅ 返回 `{"status":"ok"}`（免鉴权，供存活探针） |

**内外信封刻意不同**：

| 层 | 信封 | `code` 形态 |
|---|---|---|
| 对外 | `接口契约/README.md` 的 `{code,message,data,request_id}` | `"200"` 字符串 |
| 对内 | `schemas/base.py` 的 `ApiResponse` + `schema_version: "v1"` | `"NOT_IMPLEMENTED"` 这类语义码 |

Rust 的 `post_internal` 只判断 HTTP 状态与反序列化，**不解析 `code`**。这样 Python 侧改语义码不会破坏 Rust，代价是 Rust 无法从 `code` 拿到细分错误——需要时靠 HTTP 状态 + 结构化 `error` 字段。

**九项待决策**（建议编号接续 D-90 起）：

| # | 待决策 | 影响 |
|---|---|---|
| 1 | **AI 线形态**（P0-③ 未启动） | ✅ 已解除：本阶段定为「分析类 + 同步 + 不落库」，见 §1 |
| 2 | **同步 vs 异步** | ✅ v1 定同步：一次分析 10~30s，30s 级等待用户可接受；整本书解析一类长任务仍待定（需 `ai_tasks` 表） |
| 3 | **先做哪些能力** | ✅ 已定：五类学习分析先落地，路线生成延后（理由见 §1） |
| 4 | **提案 payload 的结构** | ⬜ 仍未定，`change_proposals` 无 Migration，依赖 `plan_change` |
| 5 | **提案过期规则** | ⬜ 仍未定（建议按 §6 采纳「不做 `expired` 状态，只回 `is_expired`」） |
| 6 | **`accepted` 与 `applied` 的失败处理** | ⬜ 仍未定 |
| 7 | **provider 与模型选择** | ✅ 已关闭：OpenAI 兼容三要素 + 超时 + 输出上限，见 §5 配置表 |
| 8 | **成本与配额** | 🟡 部分：已记录 `prompt_tokens` / `completion_tokens` 到日志与响应，但无日限额 |
| 9 | **降级策略** | ✅ 已实现：`GET /ai/status` 永不 5xx，前端据此禁用入口并显示原因；核心业务端点不依赖 AI |

## 4. 调用链与分层

**生成路线草案（同步，推荐 v1 形态）**：

```text
前端 → POST /api/v1/ai/roadmaps/generate { project_id, goal_description }
  request_id_middleware → auth_middleware → Extension<UserId>
  handler::generate(State, Extension<UserId>, Extension<RequestId>, Json<…>)
    → ai_task::service::generate_roadmap(&db, &ai_client, user_id, req)
        1. 校验项目归属（SQL 带 owner_id）
        2. 构造请求体（只传必要上下文：项目名、目标描述、已有阶段数）
        3. **事务外**调 AiClient：
             state.ai_client.post_internal::<PythonReq, PythonResp>(
                 "/internal/roadmaps/generate", &body)
               - 30s 超时
               - header X-Internal-Token（未配置时省略，ai-service 回 503 并 debug 记日志）
               - 非 2xx → AppError::Upstream（body 截断 200 字符）
        4. **校验返回结构**（serde 反序列化 + 业务校验：阶段数上限、字段非空、层级合法）
        5. 事务：写 `roadmaps`（status=draft）+ `stages`（created_source='ai'）
        6. 返回 draft 路线（**不 confirm**，用户须手动确认）
    → ApiReply(Ok(RoadmapItem), req_id)
```

**为什么第 3 步在事务外**：外部 HTTP 不能进事务（`README.md` §6.3）。长事务会持锁数十秒，期间该项目的任何写操作都被阻塞。

**为什么不写 `ai_tasks` 表**：v1 同步调用，不需要任务表。**不要**为了「将来可能异步」而先建表——那会是一张永远空着的表，且让人误以为已经支持异步。

**接受提案（最复杂的事务）**：

```text
POST /api/v1/proposals/{id}/accept
  → plan_change::service::accept(&db, user_id, proposal_id)
      -- 单事务，四步
      1. SELECT * FROM change_proposals
          WHERE id = $1 AND owner_id = $2 AND status = 'pending'
          FOR UPDATE                       -- 锁提案，防重复接受
      2. 无行 → NotFound（不存在/非本人）或 Conflict（状态不是 pending）
      3. payload::validate(proposal_type, payload)?     -- 不能绕过领域校验
      4. 执行业务变更（由对应领域规则裁决，**不是**直接 UPDATE）：
           - roadmap_change → 走路线/阶段的状态机校验
           - schedule_change → 走调度冲突检测
           - mastery_change → 走 M06 的确认流程
      5. UPDATE change_proposals
            SET status = 'applied', applied_at = now()
      6. 写审计（proposal.apply）
      COMMIT
```

**关键：第 4 步不能跳过**。ERD §5.5 明文：「`payload` 不能绕过领域校验。接受提案后仍由对应领域服务执行命令」。这意味着 `plan_change` 不能写「直接按 payload UPDATE 表」，必须调用（或在同事务内实现）目标领域的校验逻辑。

**跨模块调用的事务陷阱**：若第 4 步调用 M04 的 service，它会自己 `begin()`，事务边界立刻失效。正确做法有两种：

| 方案 | 形态 | 适用 |
|---|---|---|
| **A** | `plan_change` 在同事务内直接执行目标领域的 SQL + 复用 `rules.rs` 纯函数做校验 | v1 推荐：提案类型少（4 类），SQL 简单 |
| B | 目标模块暴露 `apply_in_tx(&mut Transaction, …)` 函数，接受外部事务 | 提案类型增多后 |

A 的代价与 M02 的 `purge` 级联同构（`README.md` §2 依赖规则 2 已约定）。

## 5. 数据与不变量

**本阶段无任何新表**。ERD 没有「AI 分析结果」表，§10 也明确「不要为将来建空表」，因此分析结果**不落库**：响应即全部产物，用户要留存就手动写进 `learning_sessions` 的四段式。

这个决定同时消掉三类风险：

| 风险 | 不落库后 |
|---|---|
| AI 结论被当成事实数据 | 不可能——没有存放位置 |
| 分析结果与业务数据不一致（改了记录，旧分析还在） | 不可能——分析永远反映生成那一刻的数据 |
| 需要设计分析结果的保留期与清理策略 | 不需要 |

代价是「历史分析不可回看」。这是**有意的取舍**：三天前的 AI 建议，价值低于「用当前数据重新分析一次」的成本。

**LLM 配置（仅 ai-service 读取）**：

| 变量 | 必填 | 说明 |
|---|---|---|
| `LLM_BASE_URL` | ✅ | OpenAI 兼容端点，末尾斜杠自动归一 |
| `LLM_API_KEY` | ✅ | 只在服务端 `.env`；不进前端产物、不进日志、不进 Git |
| `LLM_MODEL` | ✅ | 模型名，原样透传 |
| `LLM_TIMEOUT_SECONDS` | — | 默认 60；**必须小于** Rust `AiClient` 的 90s，否则出现「模型还在生成、Rust 已放弃」 |
| `LLM_MAX_OUTPUT_TOKENS` | — | 默认 2048 |

三项缺一即视为「未配置」：`/internal/status` 返回 `llm_configured: false`，分析端点 503 且 message 明说缺哪三项。

**数据最小化（送进模型的内容）**：

| 维度 | 上限 | 理由 |
|---|---|---|
| 学习活动 | 30 条（按 `started_at` 倒序） | 超上下文窗口；且越久远的活动对当前建议贡献越小 |
| 学习内容 | 40 条（仅 `status='active'`） | 归档内容不该参与分析 |
| 学习证据 | 20 条 | 证据是补充材料，不是主体 |
| 任务 | 20 条（未完成优先，`blocked` 排最前） | 「下一步建议」最需要这部分 |
| 单段文本 | 300 字符（按字符不按字节） | 按字节切会把中文切成乱码 |
| 窗口 | 1–365 天 | 越界 422，不静默 clamp |

**唯一相关表：`change_proposals`（ERD §5.5，本阶段未建）**：

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | UUID | PK |
| `owner_id` | UUID | FK → `User` |
| `proposal_type` | VARCHAR(40) | `content_create / roadmap_change / schedule_change / mastery_change` |
| `target_type` | VARCHAR(40) | 目标实体类型 |
| `target_id` | UUID | 目标实体 ID，可空（新建类提案无目标） |
| `payload` | JSONB | 提议变更（结构未定，见 §3 决策 4） |
| `reason` | TEXT | 提议理由（可解释性，PRD §16.4） |
| `status` | VARCHAR(20) | `pending / accepted / rejected / expired / applied` |
| `created_at` / `reviewed_at` / `applied_at` | TIMESTAMPTZ | |

**`ai_tasks` 表不存在**。v1 同步调用不需要它；若将来改异步，需新建（ERD 无此表）。

**必须保证的不变量**：

| 不变量 | 依据 |
|---|---|
| 提案必属一个用户，且记录提出者（`ai`）与提出时间 | ERD §5.5 |
| **`accepted` 与 `applied` 必须区分**：用户接受 ≠ 系统已执行，中间可能失败 | ERD §5.5 |
| `expired` 需有时间依据，不能「查的时候判断」 | 否则同一提案今天可接受、明天不可，行为不可预测 |
| 一条提案被接受后，产生的变更必须可追溯（写审计） | PRD §14.1、`README.md` §6.4 |
| AI 产物落库时一律 `created_source = 'ai'`（或 `ai_confirmed`） | ERD §5.1 已有该列；便于统计与回溯 |
| 提案不得直接改 `importance_level` | PRD §5.1 |

**最后一条的实现位置**：写进 `payload.rs` 的白名单校验——`roadmap_change` 的 payload 里出现 `importance_level` 字段直接拒绝，而不是指望「业务逻辑不会这么做」。

## 6. 状态与副作用

**`change_proposals` 状态机**：

| 当前 | 动作 | 目标 | 副作用 |
|---|---|---|---|
| （无） | AI 生成建议 | `pending` | `created_at`；`reason` 必填 |
| `pending` | 用户接受且应用成功 | `applied` | `reviewed_at` + `applied_at`；执行业务变更；写审计 |
| `pending` | 用户接受但应用失败 | `accepted`（或新增 `failed`） | `reviewed_at`；业务变更已回滚；**需决策 6** |
| `accepted` | 重试应用 | `applied` | `applied_at` |
| `pending` | 用户拒绝 | `rejected` | `reviewed_at` |
| `pending` | 超时 | `expired` | 需定时任务或写入时计算过期标记 |

**`expired` 的实现陷阱**：若靠「查询时判断 `created_at + 7d < now()`」，则数据库里的 `status` 永远是 `pending`，而 API 返回 `expired`——两处不一致，统计与排查都会出错。正确做法是**定时任务批量置 `expired`**（个人工具可接受每天一次），或干脆**不做 `expired` 状态**、只保留 `pending` 并在响应里返回 `is_expired: true`。**推荐后者**：v1 提案量小，少一个状态机分支就少一类 bug。

**副作用红线**：

| 动作 | 写入 |
|---|---|
| AI 生成路线草案 | `roadmaps`（`status=draft`）+ `stages`；`created_source='ai_confirmed'` 仅在用户确认后改 |
| AI 生成任务建议 | 不直接写 `learning_tasks`，落 `change_proposals`（`proposal_type=roadmap_change`） |
| 接受提案 | 业务变更 + `status=applied` + 审计，**同一事务** |
| AI 调用失败 | 不写任何业务行；`Upstream` 错误带 detail 供排查 |

## 7. 错误映射

| 场景 | 变体 | HTTP | 备注 |
|---|---|---|---|
| ai-service 不可达 / 超时 / 5xx | `Upstream` | 502 | detail 保留（便于定位），但截断 200 字符 |
| AI 返回结构不合预期 | `Upstream` | 502 | **不要映射为 500**——这是上游问题，不是本站 bug |
| 内部 token 不匹配（Python 侧） | — | 401 | body 为 Python 的 `ApiResponse.error("40101", …)` |
| 内部 token 未配置（Python 侧） | — | 503 | `code=INTERNAL_AUTH_UNCONFIGURED`；启动期已拦，此处是纵深防御 |
| 提案不存在 / 非本人 | `NotFound` | 404 | |
| 提案已处理（非 `pending`）再接受 | `Conflict` | 409 | |
| 提案已过期 | `Conflict` | 409 | 若保留 `expired` 状态 |
| `payload` 结构非法 / 含禁止字段 | `Validation` | 422 | `payload.rs` 白名单 |
| `payload` 合法但违反领域规则（如把 `superseded` 路线改为 active） | `Conflict` | 409 | 由目标领域裁决 |
| AI 能力未配置（无 provider key） | `Unavailable` | 503 | ✅ 已实现；message 必须明说缺哪几项，不得伪装成通用错误 |

**两层错误码（实现现状）**：

Python 侧（内部信封；Rust 只读 HTTP 状态，不解析 `code`）：

| code | HTTP | 触发 | Rust 映射为 |
|---|---|---|---|
| `AI_NOT_CONFIGURED` | 503 | LLM 三要素缺任一 | 503 `SERVICE_UNAVAILABLE` |
| `AI_UPSTREAM_TIMEOUT` | 504 | 模型侧超时 | 502 `UPSTREAM_ERROR` |
| `AI_UPSTREAM_ERROR` | 502 | 连接失败 / 非 2xx（401、403 时 message 附「密钥无效或权限不足」） | 502 |
| `AI_OUTPUT_INVALID` | 502 | 非 JSON / 顶层非对象 / 结构不合约定（message 带字段级原因） | 502 |
| `40101` | 401 | 内部 token 缺失或不匹配 | 502 |
| `INTERNAL_AUTH_UNCONFIGURED` | 503 | 内部 token 未配置（启动期已拦，此处为纵深防御） | 503 |

Rust 侧（对外信封）：

| 场景 | 变体 | HTTP | code |
|---|---|---|---|
| ai-service 非 2xx / 不可达 / 反序列化失败 | `Upstream` | 502 | `UPSTREAM_ERROR` |
| ai-service 503（能力未就绪） | `Unavailable` | 503 | `SERVICE_UNAVAILABLE` |
| 分析类型非法 / 窗口越界 / 空数据 | `Validation` | 422 | `VALIDATION_ERROR` |
| `project_id` 不存在或非本人 | `NotFound` | 404 | `NOT_FOUND` |

**为什么新增 `Unavailable` 而不复用 `Upstream`**：502 的语义是「上游返回了坏响应」，503 是「上游在线但能力没开」。混用会让「模型没配」看起来像网关故障，排查方向直接错一层。

**`GET /ai/status` 是唯一的例外**：它从不返回 5xx——能力不可用时仍回 200，只是 `available=false` 带 `reason`。状态查询若自己也抛错，前端就只能显示通用错误，无法告诉用户「是模型没配」还是「服务挂了」。

## 8. 事务边界

| 操作 | 事务 |
|---|---|
| **调用 ai-service** | **绝不进事务**。长事务会持锁数十秒 |
| 写 AI 草稿产物 | 单事务：路线 + 阶段一起写（否则会出现「有路线没阶段」的空壳） |
| **接受提案** | **必须单事务**：锁提案 → 校验 payload → 执行业务变更 → 更新提案状态 → 写审计。五步任一失败整体回滚，否则会出现「提案标记已应用但数据没变」 |
| 拒绝提案 | 单语句 |
| 生成提案（AI 返回后落库） | 单语句（只写 `change_proposals` 一行） |

**正确的三段式**：

```text
事务1（可选）：写入 pending 提案（若 AI 是异步的）
  ↓
事务外：调 AI
  ↓
事务2：校验结果 → 写草稿资源 / 更新提案
```

## 9. 测试策略

| 层 | 现状 |
|---|---|
| Rust `rules.rs` | ✅ 7 个单测：类型解析与候选项文案、窗口边界、中文字符截断、空串转 `None`、空数据拦截 |
| Rust 集成 `tests/ai_analysis_flow.rs` | ✅ 12 个用例，起本地 axum 桩走真实 HTTP |
| Python `tests/` | ✅ 53 个用例；LLM 用 `httpx.MockTransport` 拦截，不连真实模型 |
| 端到端 `scripts/dev/m12_e2e.py` | ✅ 真实 HTTP 打本地后端 + 真实业务数据，按 LLM 配置状态分两档断言 |
| **LLM 真实调用** | ✅ 手工验证通过（2026-11-28，DeepSeek `deepseek-chat`）：五类分析各跑一次，输出结构与数据溯源均符合约定（结论见 §10）。**不进自动化测试**：桩能覆盖结构解析与错误映射，模型输出质量不属于回归范畴 |

**Rust 集成测试覆盖的 12 条**：

| 用例 | 断言 |
|---|---|
| 只送本人数据 | 桩捕获的请求体含本人项目/内容/活动/证据，**不含**他人任何字段 |
| 越权项目筛选 | 他人 `project_id` → 404，且不触达桩 |
| 空数据 | 422 且桩调用次数为 0（不白烧一次模型调用） |
| AI 不可达 | 502，且 `/projects`、`/learning-sessions` 仍 200（PRD §14.3） |
| 输出多字段 | 502（`deny_unknown_fields` 作为第二道闸） |
| 类型回显不一致 | 502（防端点错配导致用户拿到别的结论） |
| 模型未配置 | **503** 而非 502，message 含 `LLM_BASE_URL` |
| 非法类型 / 窗口越界 | 422，message 列出可选项 |
| 响应结构 | `context` 计数与 `generated_at` 正确 |
| 软删活动 | 不进上下文，同时保留的内容仍在 |
| status 三态 | 已配置 / 未配置 / 不可达，均 200 |
| 未认证 | 401 且带 `request_id` |

**Python 侧覆盖**：正常结构化返回、真实业务字段确实进提示词、密钥只出现在 `Authorization` 而不进 prompt、未配置 503、超时 504、不可达 502、provider 401 时原文不外泄、非 JSON 502、多字段/缺字段/非法枚举 502、超量列表截断到上限、模板缺失启动失败、模板占位符完整性。

**本阶段没有的三条**（属提案流程，`plan_change` 未实现）：「AI 路线必须是 `draft`」「接受提案违反领域规则 → 409 且仍 `pending`」「提案应用写审计」。

## 10. 实现状态与缺口

**已实现（2026-11-28）**：

| 项 | 状态 |
|---|---|
| `AiClient` | ✅ 90s 超时、`get_internal` / `post_internal`、错误截断 200 字符、未配 token 时省略 header |
| Rust `ai_task` | ✅ 取数（5 条 SQL：owner 过滤 + 软删排除 + 限量）、编排、结构二次校验、不写业务表 |
| Rust `router/ai.rs` | ✅ `/api/v1/ai/analysis`、`/api/v1/ai/status`，随业务路由统一过 auth |
| Python LLM 抽象 | ✅ OpenAI 兼容、`response_format=json_object`、四类错误分类 |
| Python Prompt 管理 | ✅ 6 个模板文件 + registry + 启动期完整性检查 |
| Python 严格 Schema | ✅ `extra="forbid"`；超量/超长规范化，缺失/类型/枚举报错 |
| Python 内部鉴权 | ✅ 双闸 fail-closed（启动期 + 请求期） |
| 前端 | ✅ `/ai` 页面、状态横幅、五类选择、结构化结果、确认入口跳转 |
| 端到端 | ✅ `scripts/dev/m12_e2e.py`（真实 HTTP + 真实业务数据） |
| **真实模型调用** | ✅ 2026-11-28 实测 DeepSeek `deepseek-chat`：五类分析全部返回合约定结构；`context` 计数与库内数据逐项吻合；分析前后活动条数与时长不变 |

**真实模型实测记录（2026-11-28）**：以 1 个项目 / 2 条内容 / 1 次 80 分钟练习 / 1 条错题证据
为输入，五类分析各调用一次，全部通过。质量侧有两点值得记住：

1. **溯源到位**：`findings[].evidence` 会回引具体数据行（如「第 3 题卡了 15 分钟」），
   `data_note` 会主动声明「30 天窗口内仅 1 次记录，无法给出频次或排期类结论」——
   这正是 §5 要求「数据局限必须显式说明」想要的效果，不是靠提示词硬约束出来的漂亮话。
2. **上游返回的 `model` 可能与请求值不同**（请求 `deepseek-chat`，响应里是 `deepseek-flash`），
   因为 provider 会回填实际服务的模型别名。因此契约里 `model` 定义为「上游返回的原值，便于复现与对账」，
   **前端只展示不校验**；不要去断言它等于 `LLM_MODEL`。

**缺口（按阻塞程度）**：

| # | 缺口 | 影响 |
|---|---|---|
| 1 | **`change_proposals` 无 Migration** | `plan_change` 无从下手，AI 建议无法转成可执行的变更 |
| 2 | **无效输出不重试** | 结构不合直接 502，一次失败即一次付费调用浪费；重试需把校验错误回喂模型；实测五类各一次未触发 |
| 3 | **无成本上限** | 已有 token 用量日志，但无日限额或熔断 |
| 4 | **分析结果不可回看** | 有意取舍，见 §5 |
| 5 | **真实模型未进 CI** | `.env` 里没有密钥就无法回归；`m12_e2e.py` 会自动降级到「未配置」档位而不是失败，因此 CI 里它只能证明链路通，不能证明模型通 |
| 6 | 其余 4 个子路由仍 501 | roadmaps / plans / reports / documents |

**下一阶段建议顺序**：

1. ~~先跑通真实模型~~ **已完成（2026-11-28）**：五类分析实测通过，输出质量足以支撑下一步；
2. 再决定要不要做**输出修复重试**——这是提升可用性性价比最高的一步（当前实测未遇到无效输出，可先观察真实使用中的失败率再决定）；
3. 然后才是 `change_proposals` + 「把建议转成学习任务」：**这一步才开始产生业务写入**，必须同时配审计与用户确认流；
4. `plan_change` 落地前不要动 `roadmaps` 的 AI 生成，两条路会争同一张表。

**一条已经落实的工程约束**：Python 侧的结构化校验是**严格模式**（`extra="forbid"`）。若放宽，LLM 多返回一个字段就会被 Rust 的 `serde` 静默忽略——表现为「AI 说要改 3 个阶段，实际只改了 1 个」，比 502 难排查得多。Rust 侧再用 `deny_unknown_fields` 兜一层，两侧都不依赖「模型会守规矩」。
