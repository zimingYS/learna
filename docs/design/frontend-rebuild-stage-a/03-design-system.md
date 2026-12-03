# 03 设计系统与基础组件

## 1. 设计令牌

### 1.1 色彩

| Token | 值 | 用途 |
|---|---|---|
| `--color-canvas` | `#F1EFE8` | 页面背景（暖灰白） |
| `--color-surface` | `#FFFFFF` | 内容表面 |
| `--color-brand` | `#0F6E56` | 主色（墨绿） |
| `--color-brand-soft` | `#E1F5EE` | 主色浅底 |
| `--color-ink` | `#2C2C2A` | 正文 |
| `--color-ink-secondary` | `#5F5E5A` | 次要文字 |
| `--color-border` | `#D3D1C7` | 默认边框 |
| `--color-info` | `#185FA5` | 信息蓝 |
| `--color-warning` | `#BA7517` | 风险琥珀 |
| `--color-danger` | `#A32D2D` | 危险红 |

补充派生：
- `--color-success` 使用 `#2E7D5B`，不与主色混用。
- `--color-focus-ring` 使用 `rgb(15 110 86 / 28%)`。
- 不引入紫色 AI 渐变、玻璃拟态、强霓虹、大范围渐变、厚重阴影。

### 1.2 字体

- 字体族：系统无衬线（`-apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif`）。
- 页面标题：20–24px，字重 500。
- 区块标题：16px，字重 500。
- 卡片标题：14–16px，字重 500。
- 正文：13–14px，字重 400。
- 辅助文字：11–12px，字重 400。
- 禁止使用 600 以上字重作为默认强调；仅数据数字可用 500。

### 1.3 间距与尺寸

- 4/8 网格：4、8、12、16、24、32、48。
- 圆角：8px（控件）、12px（卡片/面板）。
- 边框：0.5–1px。
- 桌面内容最大宽度：1320px。
- 侧栏：224px；顶部栏：64px。
- 移动底部导航：56px + safe-area。
- 控件最小点击区域：40×40px（移动端）。

### 1.4 阴影与动效

- 仅使用轻阴影：`0 1px 2px rgb(44 44 42 / 5%)`、`0 8px 24px rgb(44 44 42 / 6%)`。
- 动效 120–200ms，使用 `ease-out`。
- 支持 `prefers-reduced-motion: reduce`，禁用非必要过渡。

## 2. 应用骨架

### 2.1 桌面 AppShell

```text
┌────────────┬─────────────────────────────────────────────┐
│ Sidebar    │ Topbar 64px                                 │
│ 224px      ├─────────────────────────────────────────────┤
│ Logo       │ Page container max 1320px                   │
│ Nav 5 项   │                                             │
│            │                                             │
│ 用户菜单   │                                             │
└────────────┴─────────────────────────────────────────────┘
```

导航仅五项：工作台、项目、复习中心、AI 建议收件箱、设置。全局搜索、AI 状态、通知、用户菜单在 Topbar。

### 2.2 移动 AppShell

- 单列内容。
- 底部导航固定五项：工作台 / 项目 / 复习 / AI / 设置。
- 学习执行页切 FocusLayout：隐藏底部导航，仅保留退出、计时、内容、完成操作。
- 页面底部预留底部导航高度与 safe-area。

### 2.3 ProjectLayout

- 项目头部：名称、目标、状态、当前阶段、项目操作。
- Tab：概览 / 目标与阶段 / 任务 / 掌握度 / 复习 / AI 建议。
- Tab 是路由级状态，刷新保持。
- 项目上下文在所有 Tab 中保留；学习项详情必须显示所属项目。

## 3. 基础组件清单

| 组件 | 职责 | 关键状态 | 无障碍要求 |
|---|---|---|---|
| `AppShell` | 桌面侧栏+顶栏+内容容器 | 正常/专注/空白 | 地标、跳转主内容链接 |
| `Sidebar` / `MobileBottomNav` | 五个主导航 | 当前路由、移动端固定 | `aria-current`、焦点可见 |
| `Topbar` | 全局搜索、AI 状态、通知、用户菜单 | 在线/降级/离线/未知 | 图标按钮 aria-label |
| `PageHeader` | 页面标题、说明、主操作 | 默认/紧凑 | 标题层级 |
| `Card` / `Panel` | 内容容器 | 默认/紧凑/危险 | 标题关联 |
| `Button` | 主/次/幽灵/危险 | 默认/hover/focus/disabled/loading | 键盘、aria-busy |
| `IconButton` | 图标操作 | 默认/激活/禁用 | aria-label 必填 |
| `Input` / `Textarea` / `Select` | 表单控件 | 默认/聚焦/错误/禁用 | label、aria-describedby |
| `FormField` | label + 错误 + 帮助文本 + 必填 | 默认/错误 | 错误与字段关联 |
| `Tabs` | 页面内分区 | 选中/键盘导航 | `role=tablist/tab/tabpanel` |
| `Badge` / `StatusPill` | 状态、等级、来源 | 中性/信息/警告/危险/成功 | 文案不依赖颜色 |
| `StatCard` | 指标与口径说明 | 加载/正常/错误 | 数字与说明结构 |
| `ProgressBar` | 阶段/任务进度 | 0–100/未知 | `aria-valuenow` |
| `FilterBar` | 搜索、筛选、排序 | 默认/有筛选 | 清除筛选可键盘操作 |
| `DataTable` | 高密度列表 | 加载/空/错误/分页 | 表头、键盘行操作 |
| `Dialog` | 模态对话框 | 打开/提交中 | 焦点陷阱、Esc、关闭后恢复 |
| `ConfirmDialog` | 高风险二次确认 | 默认/危险/提交中 | 影响范围文本、aria-describedby |
| `Toast` | 成功/失败/信息反馈 | 自动消失/手动关闭 | `role=status`/`alert` |
| `EmptyState` | 空状态与下一步 | 默认/紧凑/内联 | 标题+说明+操作 |
| `ErrorState` | 错误、重试、保留旧数据 | 默认/内联 | `role=alert` |
| `Skeleton` | 加载骨架 | 页面/卡片/表格 | `aria-hidden`，容器 `aria-busy` |
| `Timeline` | 只读历史事件 | 空/正常 | 时间顺序语义 |
| `DiffView` | AI 草案当前值→建议值差异 | 无差异/有差异/失效 | 文本差异可读 |
| `Drawer` | 任务/学习项上下文侧滑 | 打开/关闭 | 焦点管理 |
| `SegmentedControl` | 卡片/列表切换、时间范围 | 选中 | `aria-pressed` |
| `SearchInput` | 全局/页面搜索 | 默认/结果/无结果 | 输入 label |
| `Breadcrumb` | 项目上下文路径 | 默认 | `aria-label="面包屑"` |
| `Notice` | AI 离线、降级、风险提示 | 信息/警告/危险 | `role=status` |
| `FieldError` | 表单错误 | — | 与字段 id 关联 |

## 4. 组件使用规则

- 页面不得重复实现按钮、卡片、状态标签、空态和错误态。
- 颜色、字号、间距、圆角只能引用 token；禁止硬编码 #hex 或散落 font-size。
- 所有图标按钮必须有可读名称；仅图标不带文字的导航必须 aria-label。
- 弹窗必须有焦点陷阱、Esc 关闭、关闭后焦点恢复；提交中禁止关闭。
- 状态不能只靠颜色：Badge 必须有文字，风险提示必须有图标+文字。
- 所有列表必须具备 Loading / Empty / Error / Success 状态。
- 所有高影响操作使用 ConfirmDialog；表单保存使用行内 loading 防重复。
- 所有筛选、分页、Tab、选中项同步 URL。
- 禁止假成功：接口失败必须显示 ErrorState 或行内错误并保留旧数据。
