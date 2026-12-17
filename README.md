# Learna

以个人学习目标为中心，以学习路线为执行依据，以真实学习记录为数据来源，以 AI 为分析和规划辅助的个人学习管理系统。

## 项目状态

- 阶段：V0.1 PoC **已完成（有条件通过）**（2026-12-17）：P0–P5 已执行，H1–H4、H6 通过；H5 的 Mock 路径通过，真实 AI provider 因无凭证未验证。验收结果与偏差见 [PoC 执行报告](docs/v0.1/poc-report.md)。下一步是落地开发计划。
- 当前基线：V0.1 MVP 冻结范围 + V0.1 实施设计 + V0.1 PoC 代码（P0 骨架、P1 认证、P2 核心规则、P3 最小 Web/契约、P4 知识库/AI、P5 验证）。
- 技术栈：Rust（Axum + Tokio + SQLx）· PostgreSQL · React + TypeScript + Vite。
- 当前实现：账户、会话/CSRF 认证、项目/目标/任务、每日计划、多项目学习记录与每日档案、知识库、AI 对话（SSE + 引用 + 排除开关 + P0 过滤）与 AI 解析候选、统计与可视化、OpenAPI 3.1 契约与生成类型均已实现；可走通完整 V0.1 主路径。
- 验证：32 个后端单元测试、4 个认证集成测试、4 个 P2 核心规则集成测试、3 个 P4 知识库/AI 集成测试（真实 PostgreSQL）与 1 个健康检查测试通过（合计 44）；`cargo fmt --check`、`cargo clippy --workspace --all-targets -D warnings`、`npm run build` 通过；真实 Chrome E2E 29 项检查通过。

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

# 认证、P2 与 P4 集成测试需要真实 PostgreSQL 测试库；先创建：
# docker compose exec postgres createdb -U learna learna_test
# 未设置 TEST_DATABASE_URL 时集成测试自动跳过
TEST_DATABASE_URL=postgres://learna:learna@127.0.0.1:5432/learna_test cargo test --workspace

# 前端
cd apps/web
npm run build

# 可选：重新生成 OpenAPI TypeScript 类型
npm run openapi:types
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
  - [PoC 执行报告](docs/v0.1/poc-report.md)

## 目录

```text
apps/
  api/    Rust API（模块化单体，Axum + SQLx）
  web/    React + TypeScript + Vite SPA
docs/     产品设计、版本路线与 V0.1 实施设计
scripts/  PoC 种子、性能采集与 OpenAPI 规格生成脚本
```

## 下一步

PoC 已完成并有条件通过（见 [PoC 执行报告](docs/v0.1/poc-report.md)）：

1. 编写**落地开发计划**：任务拆分、顺序与依赖、测试策略、部署和 V0.1 用户试用安排。
2. V0.1 首次上线前补齐：真实 AI provider 集成验证与成本/速率限制、CI 质量的数据库与契约门禁、正式 E2E、前端包体积优化。
3. V0.1 完成 5–10 位目标用户试用并验证通过后，再启动 V0.2 细化；版本边界见 [版本路线](docs/versions.md)。
