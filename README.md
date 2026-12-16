# Learna

以个人学习目标为中心，以学习路线为执行依据，以真实学习记录为数据来源，以 AI 为分析和规划辅助的个人学习管理系统。

## 项目状态

- 阶段：V0.1 实施设计完成，PoC 尚未开始，暂无应用代码。
- 当前基线：V0.1 MVP 冻结范围 + V0.1 实施设计。
- 技术栈：Rust（Axum + Tokio + SQLx）· PostgreSQL · React + TypeScript + Vite。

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

## 下一步

按 [PoC 计划](docs/v0.1/poc.md) 从 P0 骨架开始：

1. 初始化 Rust workspace、Axum API 与 SQLx 迁移。
2. 搭建 React/Vite Web 骨架与 PostgreSQL Compose。
3. 跑通认证、核心数据规则、AI Mock 与契约生成，再形成落地开发计划。

> 当前仓库只有设计文档；代码尚未开始。
