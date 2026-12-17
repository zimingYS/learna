# Learna V0.1 PoC 执行报告

> 执行结论：**有条件通过**（2026-12-17）。  
> H1–H4、H6 通过；H5 的 Mock 路径通过，真实 OpenAI 兼容 provider 因无可用凭证未验证。按 [poc.md](poc.md) 第 7 节决策规则 2，可进入落地开发计划并保留 PoC 代码；V0.1 首次上线前必须完成真实 provider 集成验证和成本/速率限制确认。  
> 验收清单中仅 E4、E6 两项（均与真实 provider 相关）保持未勾选，其余项已通过；详见第 4 节。

## 1. 执行范围与结果

本次 PoC 覆盖 P0–P5 全部阶段：项目骨架、认证闭环、核心数据规则与 API、最小 Web 与契约、知识库与 AI 最小切片、验证与决策。实际实现超过了 PoC 的最小界面要求，完整交付了 V0.1 的 Web 页面；没有加入 V0.1 冻结范围外的能力。

| 编号 | 假设 | 结果 | 主要证据 |
|---|---|---|---|
| H1 | Rust 栈可支撑 V0.1 后端开发 | 通过 | 6 个迁移可从空库重复应用（16 张表）；种子与 API 可运行；Rust 测试通过；Docker PostgreSQL 重启后数据仍可读取 |
| H2 | Cookie 会话 + CSRF 在同一来源浏览器环境可靠 | 通过 | 4 个认证集成测试；最终浏览器 E2E 覆盖注册、登录、刷新恢复、退出和旧会话失效 |
| H3 | 学习日与统计规则由服务端统一实现 | 通过 | 单元测试覆盖 03:59/04:00 分界、账户时区、周口径、计划完成率排除取消项等；浏览器统计页与 API 数据一致 |
| H4 | 多项目记录、档案与账户隔离约束成立 | 通过 | P2/P4 集成测试与浏览器 E2E 验证时长合计约束、每项目唯一、修订保存、编辑不重复累计和跨账户 404 |
| H5 | 最小 AI 切片能在安全边界内工作 | 部分通过 | Mock SSE、来源引用、项目/条目/文档级排除、P0 过滤、409、解析候选不落库与跨账户隔离均通过；真实 provider 未验证 |
| H6 | API 契约、最小 UI 与生成工具链可联通 | 通过 | OpenAPI 3.1 规格生成成功（30 paths / 67 schemas）；`openapi-typescript` 类型被 Web 编译使用；浏览器经 Vite 代理走通主路径 |

验收区域结果：A（启动与可复现）、B（认证/CSRF/隔离）、C（核心数据规则）、D（浏览器主流程）、F（契约与质量门）全部通过；E（AI 与安全边界）中 E1/E2/E3/E5 通过，E4/E6 待真实 provider 验证。

## 2. 环境与版本

检查日期：2026-12-17。执行环境为 Windows 主机；数据库和前端通过本机 Docker、Node 运行，未做生产部署。

| 组件 | 版本 / 说明 |
|---|---|
| Rust | rustc 1.100.0、cargo 1.100.0 |
| Node.js / npm | Node v24.12.0 / npm 11.12.1 |
| Docker / Compose | Docker 29.9.2 / Docker Compose v5.6.1 |
| PostgreSQL | 18（Docker 容器 `learna-postgres-1`） |
| 浏览器 | 系统 Chrome，headless 模式；`playwright-core` 1.66.0（临时验证目录，不在仓库内） |
| 后端关键依赖 | axum 0.8.9、tokio 1.54.1、sqlx 0.9.1（runtime-tokio、postgres、uuid、chrono、json、macros、migrate）、reqwest 0.13.5（native-tls、json）、futures-util 0.3.34、regex 1 |
| 前端关键依赖 | react 19.3.1、react-router-dom 7.18.7、@tanstack/react-query 5.108.7、vite 8.4.4、typescript 5.9.3、openapi-typescript 7.13.0、echarts 6.1.0、tailwindcss 4.3.5 |
| 契约产物 | `apps/api/openapi.json`：OpenAPI 3.1.0，30 paths / 67 schemas；生成类型在 `apps/web/src/shared/api/generated/schema.d.ts` |

## 3. 执行方法

- 按 [README](../../README.md) 使用 Docker Compose 启动 PostgreSQL、执行迁移、启动 API 与 Web；AI 使用 `AI_PROVIDER=mock`，不依赖外部密钥。
- 使用 6 个 SQLx 迁移建立 16 张表；在新建数据库上重复执行迁移成功。
- 通过脚本 `scripts/poc-seed.mjs` 生成合成数据集，通过 `scripts/poc-perf.mjs` 采集性能数据；结果文件 `.seed-data.json`、`.perf-results.json` 已加入 `.gitignore`，不属于交付代码。
- 集成测试需要真实 PostgreSQL，通过 `TEST_DATABASE_URL` 指向独立测试库；未设置时相关测试按设计跳过。
- 浏览器验证使用临时目录中的 `e2e-p5.mjs` 驱动 headless Chrome，覆盖注册、项目/目标/任务、今日计划、计时器、多项目记录、档案、编辑、首页、项目页、统计、知识库、AI 对话、刷新、退出与重新登录。临时脚本、截图与结果 JSON 不在仓库内。

## 4. 验证结果

### 4.1 自动化测试与构建

测试使用 Docker PostgreSQL 的真实测试库执行，最终结果：

| 类别 | 数量 | 结果 |
|---|---:|---|
| 后端单元测试 | 32 | 通过 |
| 认证集成测试（H2） | 4 | 通过 |
| 健康检查 | 1 | 通过 |
| P2 核心规则集成测试（H3/H4） | 4 | 通过 |
| P4 知识库/AI 集成测试（H5/H6） | 3 | 通过 |
| **合计** | **44** | **全部通过** |

- `cargo fmt --check` 通过；`cargo clippy --workspace --all-targets -- -D warnings` 通过。
- `npm run build` 通过：717 modules；产物 JS 单个 chunk 约 952.88 kB，Vite 提示超过 500 kB（ECharts 为主要来源）。
- 浏览器 E2E 最终运行：29 项检查全部通过；仅出现预期的 401（未登录 `/auth/me`）与 404（favicon）资源错误，无非预期 console/page 错误。截图共 14 张，覆盖注册、项目/目标/任务、今日计划、记录校验、档案、记录编辑、统计、知识库编辑与搜索、AI 对话、重新登录。
- 重启持久性：Docker PostgreSQL 重启后，2 个账户、4 个项目、50 篇文档和 220 条记录（含 20 条性能测试记录）仍可访问；种子档案核对为 13,495 分钟、3 个项目分区。

### 4.2 性能测量

先写入种子数据，再保留数据库连接预热 3 次，随后对每个读接口采样 50 次、写接口采样 20 次。测量目标是本地参考目标：非 AI 接口 P95 ≤ 500 ms。结果（毫秒）：

| 接口 | 样本 | P50 | P95 | 最大 |
|---|---:|---:|---:|---:|
| GET /auth/me | 50 | 2.86 | 3.88 | 4.22 |
| GET /projects | 50 | 4.61 | 5.68 | 6.53 |
| GET /projects/{id} | 50 | 7.73 | 9.29 | 11.15 |
| GET /plan | 50 | 54.41 | 64.95 | 67.94 |
| GET /archives/{date} | 50 | 20.79 | 22.62 | 24.52 |
| GET /stats/overview | 50 | 16.56 | 18.49 | 19.50 |
| GET /projects/{id}/stats | 50 | 13.49 | 14.66 | 15.02 |
| GET /projects/{id}/kb/tree | 50 | 7.40 | 8.24 | 8.60 |
| GET /projects/{id}/kb/search | 50 | 6.29 | 7.27 | 7.32 |
| GET /projects/{id}/ai/chat/sessions | 50 | 6.22 | 9.70 | 17.07 |
| POST /records | 20 | 15.25 | 17.66 | 20.12 |

所有指标均低于 500 ms；最慢读接口为 `GET /plan`（P95 64.95 ms），相对其余接口更接近目标，但仍有一个数量级的余量。数据集为 2 个账户、4 个项目、6 个目标、32 个任务、18 个计划项（9 个已完成）、6 个文件夹、50 篇文档、200 条记录。说明：以上为同一主机上的开发态单进程参考数据，数据库、API 与测量脚本共用本机；未测 AI 供应商延迟，不能作为生产容量规划依据。

## 5. 偏差与遗留风险

| 项目 | 偏差 / 风险 | 分类与建议 |
|---|---|---|
| OpenAPI 生成方式 | 规格由 `scripts/generate-openapi.mjs` 手工定义后生成，不是从 Rust 处理函数/类型自动派生 | 可留待后续；建议开发早期增加契约测试，防止规格与实现漂移 |
| SQLx 查询策略 | 使用运行时查询而非编译期校验宏 | 需在开发前修正质量门：CI 强制运行迁移与真实数据库集成测试，避免 `TEST_DATABASE_URL` 缺失时只跑跳过路径 |
| TypeScript 版本 | 项目原为 TypeScript 7.0.2；`openapi-typescript` 7.13.0 依赖 TS 5.x，已固定为 5.9.3 | 已处理；后续升级工具链时需一并复核 |
| 真实 AI provider | 无可用凭证；仅验证 Mock 与 OpenAI 兼容适配代码路径 | 阻塞上线前项；V0.1 首次上线前完成真实集成、失败/超时、成本与速率限制验证 |
| 前端包体积 | ECharts 使主 JS chunk 约 952.88 kB，超过 Vite 500 kB 提示 | 可留待后续；上线前做路由级懒加载或按需引入 |
| 浏览器自动化 | E2E 脚本与截图位于临时目录，未纳入仓库/CI | 可留待后续；开发阶段迁移为正式 Playwright 用例 |
| 验收范围 | 未做真实用户视觉/无障碍走查；5–10 位目标用户约 2 周试用不在 PoC 内 | 列入落地开发计划与 V0.1 试用阶段 |
| 实现范围 | 实际实现了超出 PoC 最小切面的 V0.1 Web 页面（仍属于冻结的 V0.1 范围） | 无范围蔓延；保留为 V0.1 起点 |

没有发现必须推翻技术栈、认证方案、数据模型或核心 API 契约的问题。PoC 发现的主要风险集中在测试门禁、契约漂移和真实 provider 验证，均可在进入 V0.1 正式开发/上线前处理。

## 6. 决策与下一步

1. **决策**：有条件通过，保留当前 PoC 代码作为 V0.1 起点，进入**落地开发计划**阶段（[poc.md](poc.md) §8 第 2 项）；在该计划完成前不开始 V0.2+ 功能。
2. **V0.1 首次上线前**：完成真实 OpenAI 兼容 provider 集成验证、超时/失败处理和成本/速率限制确认；补齐 CI（数据库迁移、集成测试、契约校验）、路由懒加载和正式 E2E。
3. **V0.1 交付后**：安排 5–10 位目标用户约 2 周试用，再决定是否进入 V0.2；版本边界见 [versions.md](../versions.md)。

## 7. 证据索引

- 计划与验收标准：[poc.md](poc.md)
- 实现文档：[architecture.md](architecture.md)、[data-model.md](data-model.md)、[api.md](api.md)、[pages.md](pages.md)
- 源代码：`apps/api/`、`apps/web/`
- 数据库迁移：`apps/api/migrations/`（6 个迁移，16 张表）
- 契约规格：[../../apps/api/openapi.json](../../apps/api/openapi.json)；生成类型：[../../apps/web/src/shared/api/generated/schema.d.ts](../../apps/web/src/shared/api/generated/schema.d.ts)
- 辅助脚本：[../../scripts/poc-seed.mjs](../../scripts/poc-seed.mjs)、[../../scripts/poc-perf.mjs](../../scripts/poc-perf.mjs)、[../../scripts/generate-openapi.mjs](../../scripts/generate-openapi.mjs)
- 复现命令：见 [README](../../README.md) 的“快速开始”与“验证命令”。
- 本地证据文件（已 gitignore）：`.perf-results.json`；浏览器截图与 `e2e-results.json` 位于系统临时目录的本地验证文件夹，不随仓库分发。
