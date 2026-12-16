# Learna

以个人学习目标为中心，以学习路线为执行依据，以真实学习记录为数据来源，以 AI 为分析和规划辅助的个人学习管理系统。

## 项目状态

- 阶段：PoC **P0 骨架已完成**，下一步是 P1 认证闭环。
- 当前基线：V0.1 MVP 冻结范围 + V0.1 实施设计 + P0 代码骨架。
- 技术栈：Rust（Axum + Tokio + SQLx）· PostgreSQL · React + TypeScript + Vite。
- 当前实现：API 健康检查、数据库迁移与模块化骨架；Web 应用壳（路由、布局、API 请求封装与健康状态）。业务功能按 PoC 阶段接入，现有代码不是完整 V0.1。

## 快速开始

前置条件：Rust stable、Node.js 24+、Docker（或本机 PostgreSQL 18）。

```bash
# 仓库根目录
cp .env.example .env
docker compose up -d postgres
cargo run --bin migrate
cargo run --bin learna-api
```

另开一个终端启动 Web：

```bash
cd apps/web
npm install
npm run dev
```

- Web：http://127.0.0.1:5173
- API 健康检查：http://127.0.0.1:8080/healthz
- Vite 开发服务器将 `/api` 与 `/healthz` 代理到 `http://127.0.0.1:8080`；如修改了 `API_BIND`，启动 Web 前设置 `VITE_API_PROXY_TARGET`。
- 不使用 Docker 时，可先准备与 `.env.example` 对应的 PostgreSQL 角色和数据库（`learna` / `learna` / `learna`，端口 5432），再执行上述迁移与启动命令。

## 验证命令

```bash
# 后端
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 前端
cd apps/web
npm run build
```

## 文档

- [总体系统设计](docs/design.md)
- [V0.1 MVP 冻结范围](docs/mvp.md)
- [版本路线](docs/versions.md)
- [V0.1 实施设计索引](docs/v0.1/README.md)
  - [实现架构与模块设计](docs/v0.1/architecture.md)
  - [数据模型](docs/v0.1/data-model.md)
  - [API 契约](docs/v0.1/api.md)
  - [页面与数据流](docs/v0.1/pages.md)
  - [最小 PoC 计划](docs/v0.1/poc.md)

## 目录

```text
apps/
  api/    Rust API（模块化单体，Axum + SQLx）
  web/    React + TypeScript + Vite SPA
docs/     产品设计、版本路线与 V0.1 实施设计
```

## 下一步

按 [PoC 计划](docs/v0.1/poc.md) 推进：

1. P1 认证闭环：会话、Cookie、CSRF、注册/登录/退出/`me`、账户隔离。
2. P2 核心规则与 API：项目、目标、任务、计划、记录、档案与统计。
3. P3 最小 Web：页面、Vite 代理与 TanStack Query 数据绑定。
4. P4 KB 与 AI：最小知识库、mock SSE、引用与 P0 过滤。
5. P5 验证与决策：完成 `poc-report.md`，再形成正式落地开发计划。
