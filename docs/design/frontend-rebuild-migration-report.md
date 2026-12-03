# Learna 前端重构迁移报告

> 日期：2026-12-03
> 状态：旧前端已下线，新前端为唯一入口

## 1. 路由迁移

| 旧路由 | 新路由 |
|---|---|
| `/login` | `/login`（新登录页） |
| `/dashboard` | `/dashboard` |
| `/projects` | `/projects` |
| `/projects/:projectId` 及旧项目子页 | `/projects/:projectId`（概览 / goals / tasks / mastery / reviews / ai-drafts / execute） |
| `/reviews` | `/reviews` |
| `/ai`、`/proposals` | `/ai-drafts` |
| `/settings` | `/settings` 及 `/settings/mastery`、`/settings/ai`、`/settings/data` |

`/app/*` 已不再注册，访问会进入“页面不存在”。

## 2. 删除的旧架构

- 旧 `views/*.vue` 页面 36 个。
- 旧 `components/*.vue` 组件 87 个。
- 旧 `layouts/ProjectWorkspaceLayout.vue`。
- 旧 `LoginView.vue`、旧 `App.vue` 侧栏/顶栏布局。
- 依赖旧 Vue 组件的 6 个旧测试文件。
- 旧设计令牌 `styles/tokens.css`、`styles/forms.css`。

共删除：146 个文件，约 -40,242 行。

保留：API Client、Pinia Store、业务规则、日期/时区、领域类型、仍被新架构复用的纯 TypeScript 逻辑。

## 3. 新前端页面

- 登录/注册
- 工作台
- 项目列表
- 项目详情：概览、目标与阶段、任务、掌握度、复习、AI 建议
- 学习项详情与自评
- 学习执行专注页
- 复习中心
- AI 建议收件箱
- 设置

## 4. 验证结果

- `vue-tsc`：通过
- `eslint src tests`：0 问题
- `vitest`：46 文件 / 292 用例通过
- `vite build`：通过
- Docker 前端已重建
- `http://localhost/`：新登录页
- 登录后：`http://localhost/dashboard`
- `/dashboard`、`/projects`、`/reviews`、`/ai-drafts`、`/settings` 及项目各 Tab：0 控制台错误、0 横向溢出
- `/app/dashboard`：页面不存在

## 5. 仍需后端能力的页面

- 设置·掌握度规则配置。
- 设置·AI 服务写入配置。
- 数据备份恢复与审计日志。
- 统一 AIDraft 跨领域聚合与版本历史。
- 登出 token 吊销。

以上页面当前只展示只读状态或明确说明“接口未开放”，不伪造成功。
