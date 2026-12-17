# Learna

以个人学习目标为中心，以学习路线为执行依据，以真实学习记录为数据来源，以 AI 为分析和规划辅助的个人学习管理系统。

## 项目状态

- 阶段：PoC **P2 核心规则与 API 已实现**（P0 骨架 + P1 认证 + P2 项目/目标/任务/计划/记录/档案/统计；H2、H3、H4 自动化测试通过，真实浏览器手测待 PoC 验收），下一步是 P3 最小 Web 与契约。
- 当前基线：V0.1 MVP 冻结范围 + V0.1 实施设计 + P0 骨架 + P1 认证实现 + P2 核心 API 实现。
- 技术栈：Rust（Axum + Tokio + SQLx）· PostgreSQL · React + TypeScript + Vite。
- 当前实现：后端已实现会话/CSRF 认证、项目/目标/任务、每日计划、多项目学习记录与每日档案、学习日与统计口径（周、近 30 天、近 7 天活跃、计划完成率、目标进度、项目时长分摊）；Web 目前只有登录/注册、路由守卫与会话恢复；知识库、AI 与 V0.1 其余页面待 P3–P4 接入，现有代码不是完整 V0.1。
- 验证：17 个后端单元测试、4 个认证集成测试、4 个 P2 核心规则集成测试（真实 PostgreSQL）与 1 个健康检查测试通过（合计 26）；`cargo fmt --check`、`cargo clippy --all-targets -D warnings` 通过；`npm run build` 通过，P1 阶段 Vite 代理认证流程冒烟（21 项断言）通过。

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
- 启动后访问 `/login` 或 `/register` 登录；认证 API 位于 `/api/v1/auth/*`。

## 验证命令

```bash
# 后端
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 认证与 P2 集成测试需要真实 PostgreSQL 测试库；先创建：
# docker compose exec postgres createdb -U learna learna_test
# 未设置 TEST_DATABASE_URL 时集成测试自动跳过
TEST_DATABASE_URL=postgres://learna:learna@127.0.0.1:5432/learna_test cargo test --workspace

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

1. **P3 最小 Web 与契约**：页面、Vite 代理、TanStack Query 数据绑定、OpenAPI 生成与 TS 类型接入。
2. **P4 KB 与 AI**：最小知识库、mock SSE、引用与 P0 过滤、排除开关、解析候选。
3. **P5 验证与决策**：重启持久性、种子性能数据集、`poc-report.md`，再形成正式落地开发计划。
