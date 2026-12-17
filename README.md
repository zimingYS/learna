# Learna

[![CI](https://github.com/zimingYS/learna/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/zimingYS/learna/actions/workflows/ci.yml)
[![Docker Smoke](https://github.com/zimingYS/learna/actions/workflows/docker-smoke.yml/badge.svg?branch=main)](https://github.com/zimingYS/learna/actions/workflows/docker-smoke.yml)

以个人学习目标为中心，以学习路线为执行依据，以真实学习记录为数据来源，以 AI 为分析和规划辅助的个人学习管理系统。

## 项目状态

- 阶段：V0.2「规划与组织」**已完成**（2026-12-17）：在 V0.1 个人学习闭环之上，实现完整项目结构与目标标准、规划约束与时间管理、模板与冷启动、搜索与标签、规划类指标。V0.1 PoC 仍为有条件通过（真实 AI provider 因无凭证未验证，见 [PoC 执行报告](docs/v0.1/poc-report.md)）；V0.2 明确不扩展 AI。
- 当前开发：V0.3「AI 共决与反馈闭环」**开发中**（2026-12-18）：隐私分级、AI 变更集与预授权、提醒/假期/通知、规则分析报告等核心后端与部分前端已落地；剩余项见 [V0.3 范围与进度](docs/v0.3/README.md)。
- 当前基线： [V0.3 范围与进度](docs/v0.3/README.md) + [V0.2 范围与实现](docs/v0.2/README.md) + V0.1 MVP 主路径 + V0.2/V0.3 后端/前端/迁移/测试。
- 技术栈：Rust（Axum + Tokio + SQLx）· PostgreSQL · React + TypeScript + Vite。
- 当前实现：V0.1 主路径（账户、会话/CSRF 认证、每日计划、多项目学习记录与每日档案、知识库、AI 对话与解析候选、基础统计）保持可用；V0.2 新增项目类型/子项目/阶段、目标与子目标、六类目标标准（清单/数量/考试/产出物计算进度，掌握度/AI 判定为后续版本占位）、优先级继承、每周可用时间与容量超载提示、任务依赖/估时/缓冲、番茄钟专注并写入记录、逾期/顺延/拆分、项目模板与三入口冷启动、搜索与标签、计划调整率与估时偏差统计。OpenAPI 3.1（0.2.0）与前端生成类型已同步。
- 验证：48 个后端测试通过（32 单元 + 4 认证 + 1 健康检查 + 4 P2 + 3 P4 + 4 V0.2，使用真实 PostgreSQL）；`cargo fmt --check`、`cargo clippy --workspace --all-targets --offline -- -D warnings`、`npm run build` 通过；Docker Compose 重建后健康，扩展部署冒烟（模板/可用时间/搜索）通过。V0.1 曾有 Chrome E2E 29 项检查通过；V0.2 未执行自动化浏览器 E2E。
- 部署：Docker Compose 完整栈（Nginx + API + PostgreSQL）已构建并验证；现有数据库已应用 0007 迁移，默认 Web 入口 http://127.0.0.1:18080。

## 工程质量与协作

- **CI**（[.github/workflows/ci.yml](.github/workflows/ci.yml)）：PR 与 `main` 推送会运行后端（rustfmt、Clippy `-D warnings`、PostgreSQL 集成测试）、前端（`npm ci`、生产构建、OpenAPI 类型一致性）和 Compose 配置校验。
- **Docker Smoke**（[.github/workflows/docker-smoke.yml](.github/workflows/docker-smoke.yml)）：构建并启动完整 Docker Compose 栈，执行部署冒烟测试。
- **main 分支保护**：所有变更通过 PR 合并，必须通过上述检查；保持线性历史，禁止强推与删除分支。
- **依赖与安全**：Dependabot 每周检查 Cargo、npm、GitHub Actions 与 Docker 基础镜像；启用 Dependabot 安全更新、密钥扫描推送保护和私密漏洞报告。
- 开发流程与提交规范见 [CONTRIBUTING.md](CONTRIBUTING.md)；漏洞报告见 [SECURITY.md](.github/SECURITY.md)；Issue/PR 模板位于 `.github/`。

## Docker 部署（完整栈）

仓库提供完整的 Docker Compose 部署栈：Nginx（静态 Web + 反向代理）、Rust API、PostgreSQL。

前置条件：Docker 24+（包含 Docker Compose v2）。首次构建需要拉取基础镜像与依赖，耗时数分钟。完整栈已在本地验证：镜像构建、服务健康检查与部署冒烟测试均通过。

```bash
cp .env.example .env        # 可选；默认值即可在本机运行
docker compose up -d --build
docker compose ps
node scripts/compose-smoke.mjs
# 打开 http://127.0.0.1:18080
```

- `web`：Nginx 提供 SPA 静态资源，将 `/api/` 与 `/healthz` 代理到 `api:8080`；SSE 已关闭代理缓冲与压缩。
- `api`：容器启动时先执行 `migrate` 应用数据库迁移，再启动 `learna-api`；API 不直接映射到宿主端口，只通过 Web 反向代理访问。
- `postgres`：仅绑定 `127.0.0.1:5432`，数据保存在卷 `learna_postgres_data`。
- 常用运维：

```bash
docker compose logs -f api     # API 日志
docker compose ps              # 服务健康状态
docker compose down            # 停止（保留数据卷）
docker compose down -v         # 停止并删除数据卷（清空数据库）
```

- 可在 `.env` 中调整 `WEB_PORT`、`POSTGRES_DB`、`POSTGRES_USER`、`POSTGRES_PASSWORD`、`COOKIE_SECURE`、`AI_PROVIDER` 等。PostgreSQL 凭据只在首次创建数据卷时生效。
- 生产注意事项：首次启动前修改数据库密码（使用 URL 安全字符或对特殊字符做 URL 编码）；启用 HTTPS 后设置 `COOKIE_SECURE=true`；使用真实 AI 时设置 `AI_PROVIDER=openai` 与 `AI_BASE_URL`/`AI_API_KEY`/`AI_MODEL`；单机部署对外提供服务时，请在 Web 前配置 TLS 反向代理或防火墙策略。
- Docker 部署与本地开发同时使用时，避免宿主端口冲突：Docker Web 默认占用宿主端口 18080（本地 API 默认端口为 8080），可调整 `WEB_PORT` 或本地 `API_BIND`。如 18080 已被占用，修改 `.env` 中的 `WEB_PORT` 即可。

## 本地开发快速开始

前置条件：Rust 1.100.0（由 [rust-toolchain.toml](rust-toolchain.toml) 指定，rustup 会自动安装）、Node.js 24+（见 [.nvmrc](.nvmrc)）、Docker（或本机 PostgreSQL 18）。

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

# Docker Compose 配置校验与部署冒烟（冒烟需先 docker compose up -d）
docker compose config --quiet
node scripts/compose-smoke.mjs

# 前端
cd apps/web
npm run build

# 重新生成 OpenAPI 规格与 TypeScript 类型
node scripts/generate-openapi.mjs
npm run openapi:types
```

## 文档

- [总体系统设计](docs/design.md)
- [V0.2 规划与组织：范围、实现与验证](docs/v0.2/README.md)
- [V0.3 AI 共决与反馈闭环：范围、进度与待办](docs/v0.3/README.md)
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
docs/     产品设计、版本路线与 V0.1/V0.2/V0.3 实施设计
scripts/  PoC 种子、性能采集、部署冒烟与 OpenAPI 规格生成脚本
```

## 下一步

V0.2 已完成，范围、实现与验证记录见 [V0.2 规划与组织](docs/v0.2/README.md)：

1. 启动 V0.3「AI 共决与反馈闭环」前，先冻结 V0.3 范围（隐私实现、分级预授权、AI 规划与评估、回顾分析、提醒与假期）；V0.2 不含这些能力。
2. 补齐上线前质量项：真实 AI provider 集成验证与成本/速率限制、V0.2 浏览器 E2E、前端包体积优化。
3. 保持 PR 工作流；合并后确认 main 的 CI 四项 required checks 与 Docker Smoke 通过。
