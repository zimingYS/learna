# 贡献指南

Learna 是一个以“项目—阶段—目标—任务—计划—记录—档案—统计—知识库—AI”为核心的个人学习规划与复盘系统。参与开发前建议先阅读：

- [docs/v0.1/README.md](docs/v0.1/README.md)：V0.1 实施设计索引
- [docs/v0.1/architecture.md](docs/v0.1/architecture.md)：实现架构与模块边界
- [docs/v0.1/poc.md](docs/v0.1/poc.md)：PoC 范围与验收
- [docs/versions.md](docs/versions.md)：版本路线

## 环境准备

- Rust 1.100.0：由 [rust-toolchain.toml](rust-toolchain.toml) 指定，rustup 会自动安装；
- Node.js 24+：见 [.nvmrc](.nvmrc)；
- Docker 与 Docker Compose；
- 或本机 PostgreSQL 18。

最简启动方式：

```bash
cp .env.example .env
docker compose up -d --build
# Web: http://127.0.0.1:18080
```

后端测试需要真实的 PostgreSQL 测试库（测试会自动执行迁移）：

```bash
TEST_DATABASE_URL=postgres://learna:learna@127.0.0.1:5432/learna_test cargo test --workspace --locked
```

Linux/macOS 下可通过 `docker compose up -d postgres` 启动数据库，再创建测试库：

```bash
docker compose exec -T postgres createdb -U learna learna_test
```

## 分支与提交

- `main` 为受保护分支，所有改动通过 Pull Request 合并；
- 分支命名：`feat/...`、`fix/...`、`docs/...`、`chore/...`、`refactor/...`；
- 提交信息使用 Conventional Commits，例如 `feat(web): add project creation dialog`、`fix(api): reject cross-account access`；
- 保持一个 PR 聚焦一件事，避免混合大范围重构与功能变更；
- 历史使用线性合并（squash 或 rebase），不要强推受保护分支。

## 本地质量门禁

在提交 PR 前请至少运行：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked

cd apps/web
npm ci
npm run build

cd ../..
docker compose config --quiet
```

涉及 API 变更时，还需要更新并提交 OpenAPI 产物：

```bash
cd apps/web
npm run build
npm run openapi:types
```

`apps/web/src/shared/api/generated/schema.d.ts` 由 `scripts/generate-openapi.mjs` 输出的 OpenAPI 规格生成，不要手工编辑。若运行环境无法联网，可使用本地镜像配置或离线依赖缓存，但提交的 lockfile 与生成物必须一致。

## 架构与模块边界

- 后端是 Rust 单体 API 进程，唯一后端 crate 为 `apps/api`；
- 业务模块位于 `apps/api/src/modules/{accounts,projects,planning,records,stats,kb,ai}`，每个模块按 `model / repo / service / routes` 分层；
- 模块只能读写自己的表，跨模块能力通过公开的 service 函数访问；`stats` 是唯一只读跨表例外；
- 前端按 `app / pages / features / shared` 组织，feature 之间通过 `shared` 复用，不要把业务逻辑堆到页面组件里；
- 新增功能时优先在既有模块边界内扩展；确需新模块或跨模块依赖时，先更新 [architecture.md](docs/v0.1/architecture.md) 并说明理由；
- 避免单一文件承担过多职责：超过约 300–400 行的组件/服务应拆分。

## 数据库迁移

- 迁移位于 `apps/api/migrations/`，按序号新增，不要修改已应用的迁移；
- 迁移由 `migrate` 二进制在启动前显式执行；Docker 部署中由 API 容器入口执行；
- 涉及迁移的 PR 应验证：空库迁移、重复执行（幂等）以及测试库通过；
- 数据库访问默认使用 `sqlx` 运行时查询；新增查询请保持参数绑定，禁止拼接触发注入的字符串。

## API 与 AI 约定

- 所有接口在 `/api/v1` 下，受保护接口需要会话 Cookie 与 CSRF Token；
- 所有跨账户访问统一返回 404，不泄露资源是否存在；
- AI 上下文在进入模型前必须执行 P0 过滤与项目/条目/文档级 AI 排除；
- 真实 AI provider 的密钥只能服务端注入，不得写入前端、日志或测试夹具；
- 变更请求/响应结构时同步更新 `scripts/generate-openapi.mjs`、生成类型、前端调用与文档。

## 文档

- 行为、范围或接口发生变化时同步更新相关文档；
- 设计讨论确认后的结论应写入 `docs/design.md` 的对应章节；
- 文档使用中文撰写，保留既有术语：项目、阶段、目标、任务、计划项、档案、知识库、掌握度等。

## 报告问题与安全问题

- 普通缺陷与需求请使用仓库的 Issue 模板；
- 安全漏洞请按 [SECURITY.md](.github/SECURITY.md) 私密报告，不要创建公开 Issue；
- 参与贡献即表示同意遵守仓库的协作规范与行为准则（待补充）。
