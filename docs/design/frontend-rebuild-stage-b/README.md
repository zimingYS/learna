# Learna 前端完全重构 · 阶段 B

> 状态：已完成
> 日期：2026-12-03
> 对应指令：`docs/产品需求/Learna前端完全重构指令.md` §3 阶段 B、§5、§13

## 1. 交付范围

已建立独立于旧前端的重构前端骨架，入口挂在 `/app` 下，旧前端保持原路由可用。

- 设计令牌：暖纸张背景、白色表面、墨绿主色、信息蓝/风险琥珀/危险红；4/8 间距、8/12 圆角、轻阴影。
- 基础组件：`LrButton`、`LrInput`、`LrSelect`、`LrCard`、`LrPanel`、`LrTabs`、`LrBadge`、`LrDialog`、`LrToastHost`、`LrEmptyState`、`LrErrorState`、`LrSkeleton`、`LrTimeline`、`LrDiffView`、`LrStatCard`、`LrPageHeader`、`LrSearchField`。
- 应用骨架：桌面 224px 侧栏 + 64px 顶栏 + 1320px 内容区；移动端固定底部导航。
- 顶栏：全局搜索入口、AI 在线/离线/未知状态、通知入口、用户菜单。
- 未保存保护：`useUnsavedGuard` 组合式函数。
- 设计系统预览：`/app/design`，不进入正式主导航。

## 2. 新路由骨架

| 路由 | 状态 |
|---|---|
| `/app/dashboard` | 阶段 C 实现 |
| `/app/projects` | 阶段 C 实现 |
| `/app/projects/:projectId` 及六个 Tab | 阶段 C 实现 |
| `/app/reviews` | 阶段 C 实现 |
| `/app/ai-drafts` | 阶段 C 实现 |
| `/app/settings` | 阶段 C 实现 |
| `/app/design` | ✅ 设计系统预览 |

所有未实现路由使用显式“阶段 C 实现”空态，不伪造业务数据。

## 3. 验证

- `vue-tsc`：通过
- `eslint`：通过
- 设计预览桌面 1440×1000 / 移动 390×844 截图：0 控制台错误、0 横向溢出
- 预览截图：`.codeartsdoer/uitest/shots-rebuild`
