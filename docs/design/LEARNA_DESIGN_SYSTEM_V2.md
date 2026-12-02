# Learna Design System V2（UX-01）

> 日期：2026-12-02
> 任务：UX-01 — Design System and Layout Specification
> 依据：`docs/audit/UX_AUDIT_V2.md`、`Learna_UX专项整改与交互重构_Agent指令包.md` §3.1 / UX-01、`docs/AGENTS.md`
> 状态：**待设计审核**。本文只是设计规范，**没有修改任何代码、样式或组件**；实施从 UX-03 开始，且需先通过审核。
> 页面容器、网格、Sidebar/Topbar/PageHeader 的尺寸与断点细节见配套文档 `docs/design/UX_LAYOUT_GUIDELINES.md`。

---

## 1. 范围与设计原则

### 1.1 范围

- 定义色彩、字体、字号、字重、行高、圆角、阴影、控件高度、动效、z-index 等 Design Token。
- 定义 Button / Input / Select / DatePicker / Badge / Status / Progress / Modal / Drawer / Popover 规范。
- 定义 Empty / Loading / Error / Disabled / Focus 状态规范与可访问性要求。
- 给出现有组件的复用、修复、合并、废弃清单（含文件路径）。

### 1.2 明确不做的事

- 不引入 Element Plus 或任何新 UI 框架。`frontend/package.json` 当前运行时依赖只有 `vue`、`vue-router`、`pinia`、`axios`，现有组件体系可以满足本轮整改。
- 不重写全部页面，不改变任何业务规则、API 契约、领域模型。
- 不用假数据、装饰性图表或“占位 KPI”掩盖空状态（UX_AUDIT_V2 §7、§10）。
- 不更换品牌蓝色，不做深色模式（本轮范围外）。

### 1.3 设计原则

1. **信息层级优先于装饰**：靠字重、字号、间距和边框建立层级，不靠渐变、投影和悬浮动效。
2. **真实数据分态**：`0`、`未知`、`未配置`、`加载失败` 是四种不同状态，界面必须能区分。
3. **主操作唯一**：每个视图最多一个 Primary Button；危险操作弱化但可识别，不与主操作同级并排。
4. **复用优先**：先修复并扩展 `components/ui/*` 与 `styles/forms.css` 的 `pf-*` 基元，再考虑新增组件。

---

## 2. 现状测量依据（实测，非模板）

### 2.1 样式与组件现状

| 事实 | 证据 |
|---|---|
| 全局样式入口 | `frontend/src/style.css`（`@import "./styles/tokens.css"`、`"./styles/forms.css"`；base 字号 14px、行高 1.5） |
| 现有 Token 只有颜色/圆角/阴影/ease | `frontend/src/styles/tokens.css:4-52`，无页面宽度、间距、字号、控件高度、断点 Token |
| 表单基元已存在 | `frontend/src/styles/forms.css`：`.pf-form/.pf-row/.pf-group/.pf-label/.pf-input/.pf-hint/.pf-error/.pf-actions/.pf-btn/.pf-spinner` |
| 通用组件很少 | `components/ui/` 仅 `GlobalSearch.vue`、`NotificationBell.vue`、`StatusPill.vue`、`ModalDialog.vue` |
| 页面级样式大量重复 | `.page-header` / `.error-banner` / `.panel-state` / `.panel` 在 Projects、Plans、Sessions、Review、Mastery、Reports、Contents、Questions、Artifacts、Proposals、Roadmaps、ProjectExecution、ProjectContents 等视图中各自重写（UX_AUDIT_V2 §6） |
| 无原生表格、无 Progress 语义 | 全仓 `frontend/src` 检索无 `<table>`、无 `role="progressbar"` / `aria-valuenow`；进度条为 `div`（`DashboardView.vue` `.stat-bar`、`.mastery-strip`，`CommitmentRuleCard.vue` `.progress-track`） |
| 无 Drawer 组件 | `frontend/src` 无 Drawer 实现；Popover 形态为 `GlobalSearch` `.search-pop`、`NotificationBell` `.notification-pop`、`App.vue` `.account-menu` |
| 粉色悬浮按钮 | 源码检索仅 `ModalDialog.vue` 命中 `position: fixed`，**未找到 Learna 实现该按钮的证据**（UX_AUDIT_V2 §2.3），见本文 §11 |

### 2.2 字号 / 字重 / 圆角实际分布（`frontend/src` 全量统计）

- 字号（出现次数降序）：`12.5px`(186)、`13px`(137)、`12px`(130)、`11.5px`(118)、`11px`(36)、`14px`(33)、`13.5px`(30)、`17px`(26)、`16px`(20)、`28px`(12)、`15px`(11)、`10.5px`(11)，另有 `12.8px`(6)、`10px`(4)、`9.5px`(2)、`9px`(1)、`27px`(2)、`30px`(2)、`34px`(1) 等。
- 字重：`600`(113)、`650`(72)、`700`(59)、`500`(12)、`400`(7)，以及 `680/660/620/550/720/740/750/760` 等碎值。
- 圆角：组件内硬编码 `8px`(30)、`10px`(21)、`999px`(15)、`9px`(8)、`6px`(8)、`5px`(7)、`4px`(6) 等；Token 另有 `--radius-sm:12px`、`--radius-md:16px`、`--radius-lg:20px`。

结论：字号的“主流刻度”已经存在（12 / 12.5 / 13 / 13.5 / 14 / 16 / 17），V2 在其上收敛，而不是换成一套陌生的 12/14/16/18/20 模板；字重与圆角需要归并。

### 2.3 对比度实测（WCAG 相对亮度公式，本次任务实际计算）

| 前景 / 背景 | 实测比值 | 判定（正文需 ≥4.5） |
|---|---:|---|
| `--ink-1 #1b2437` / `#fff` | 15.51 | 通过 |
| `--ink-2 #46536b` / `#fff` | 7.75 | 通过 |
| `--ink-3 #7c889c` / `#fff` | **3.58** | 不通过（当前却用于页面说明、指标标签、列表正文） |
| `--ink-3 #7c889c` / `--canvas #f4f7fc` | **3.34** | 不通过 |
| `--ink-4 #a4aec0` / `#fff` | **2.24** | 严重不通过（当前用于 `.pf-hint`、指标说明、时间戳、面包屑） |
| `--brand #3b82f6` / `--brand-soft #eaf2ff` | **3.27** | 不通过（StatusPill primary、激活 Tab 的文字色） |
| `--brand-strong #2563eb` / `--brand-soft` | 4.59 | 通过 |
| `#1d4ed8` / `--brand-soft` | 5.95 | 通过（候选 `--brand-ink`） |
| 白字 / `--brand #3b82f6`（主按钮） | **3.68** | 不通过 |
| 白字 / `--brand-strong #2563eb` | 5.17 | 通过 |
| 白字 / `--rose #e0484f`（危险按钮） | **4.03** | 不通过 |
| 白字 / `#c22f35`（现有 danger hover 色） | 5.60 | 通过 |
| `#12855a` / `#e9f9f1`（StatusPill success） | **4.26** | 略不达标 |
| `#0d7a3e` / `--green-soft #e7f8ee` | 4.92 | 通过 |
| `#b9761f` / `#fff5e8`（StatusPill warning） | **3.43** | 不通过 |
| `#8a5f08` / `--amber-soft #fff5e2` | 5.22 | 通过 |
| `#bf3a40` / `--rose-soft #fdeeee` | 4.79 | 通过 |
| `#6d4bd8` / `--violet-soft #f2ecff` | 4.99 | 通过 |
| `#949cab` / `#f2f4f8`（archived 徽标） | **2.51** | 不通过 |

> 以上为静态颜色计算，不等于完成整页可访问性验收；实际页面还需在 UX-03/UX-11 用浏览器复核。

---

## 3. 色彩 Token

### 3.1 画布与表面（沿用现值）

| Token | 值 | 用途 |
|---|---|---|
| `--canvas` | `#f4f7fc` | 页面背景，保持不变 |
| `--surface` | `#ffffff` | 卡片、面板、输入框、弹窗表面 |
| `--surface-muted` | `#f7f9fd` | hover 底、次级区块、表头底 |
| `--surface-sunken` | `#f1f5fb` | 禁用输入底、Progress 轨道、骨架屏底色 |
| `--line` | `#e9eef7` | 卡片/面板分隔线、次要边框 |
| `--line-strong` | `#dfe6f3` | 输入框、按钮边框；注意其对白底仅 1.25:1，**不能作为唯一的控件可识别边界**，输入框需配合背景与焦点环 |

`--canvas-grad`（`tokens.css:7-10` 的三层 radial + linear）在 V2 中**默认停用**，主区背景统一为 `--canvas` 纯色；是否保留一层极浅的顶部渐变留作品牌表达，标记为 **TBD-1**。无论审核结果如何，不允许再新增多光源 radial 渐变背景。

### 3.2 文字 Ink（提高辅助文字对比度，是本轮核心修正）

| Token | 当前值 | V2 目标值 | 实测对比度（白底） | 用途与限制 |
|---|---|---|---:|---|
| `--ink-1` | `#1b2437` | 不变 | 15.51 | 标题、正文主文字、关键数值 |
| `--ink-2` | `#46536b` | 不变 | 7.75 | 正文次要内容、表单 label、次级按钮文字 |
| `--ink-3` | `#7c889c` | **`#5c6879`** | 5.66（canvas 上 5.27） | 页面说明、指标标签、列表辅助行、`.pf-hint`、空态说明、时间戳、面包屑 |
| `--ink-4` | `#a4aec0` | **`#7d8899`** | 3.59 | **仅限** placeholder、装饰性图标、禁用态文字；不得承载说明、错误原因、统计口径、空态引导等实质信息 |

硬性规则：

1. 现有把 `--ink-4` 用于 `.pf-hint`（`forms.css:89-93`）、指标说明（`DashboardView.vue:1117-1122` `.stat-caption`）、`.meta`（`ProjectWorkspaceHeader.vue:122-130`）等关键说明的位置，迁移到 `--ink-3`。
2. 任何小于 18px 的说明文字，最终取色必须满足 ≥4.5:1；`--ink-4` 不满足，因此只能作为非信息性弱色。
3. placeholder 是否也强制 ≥4.5:1（即改用 `--ink-3`）涉及视觉重量取舍，标记 **TBD-2**；在未审核前，placeholder 不得用于替代 label。

### 3.3 品牌蓝（保留蓝色主色）

| Token | 值 | 用途 |
|---|---|---|
| `--brand` | `#3b82f6` | 品牌图形、图标、边框、焦点环、Progress 填充、链接 hover；**不再作为小号文字色或主按钮底色** |
| `--brand-strong` | `#2563eb` | 主按钮默认底色（白字 5.17:1）、文字链接、软底标签文字、激活导航文字 |
| `--brand-ink`（新增） | `#1d4ed8` | 软底（`--brand-soft`）上需要更强对比的文字/数字，如通知计数、激活统计 |
| `--brand-soft` | `#eaf2ff` | 激活态背景、信息提示背景、图标底 |
| `--brand-ring` | `rgb(59 130 246 / 18%)` | 输入框焦点光晕，配合 2px 实线 outline 使用 |
| `--brand-grad` | 现值 `linear-gradient(135deg,#5b9bff,#3b82f6)` | **V2 停用**：按钮、头像、进度条统一纯色 `--brand-strong` / `--brand` |

### 3.4 语义色（图形色与文字色分离）

每个语义色拆成三档：`底色 *-soft`、`图形色`（图标/进度/圆点）、`文字色 *-ink`（软底或白底上的文字）。

| 语义 | 图形色 | soft 底 | 文字色（V2 统一值） | 实测 |
|---|---|---|---|---|
| 成功 | `--green #22a95a` | `--green-soft #e7f8ee` | `--green-ink #0d7a3e` | 4.92（替代 `#12855a` 的 4.26） |
| 警告 | `--amber #e39a0b` | `--amber-soft #fff5e2` | `--amber-ink #8a5f08` | 5.22（替代 `#b9761f` 的 3.43） |
| 危险 | `--rose #e0484f` | `--rose-soft #fdeeee` | `--rose-ink #bf3a40` | 4.79（沿用现有错误文字色） |
| 危险主按钮底 | **`--rose-strong #c22f35`**（沿用现有 hover 色） | — | 白字 | 5.60 |
| 信息/领域强调 | `--violet #8b5cf6` | `--violet-soft #f2ecff` | `--violet-ink #6d4bd8` | 4.99 |
| 中性 | `--ink-3` | `--slate-soft #f1f4fa` | `--ink-3` | 5.5+（替代 `#949cab` 的 2.51） |

规则：

1. 状态不能只靠颜色表达：Status/Badge 必须带文字标签；Progress 必须有文本数值（见 §7.5）。
2. `window.confirm`、红色主按钮并列等“同级危险表达”不属于色彩问题，按 §7.6 与布局文档处理。
3. 新增语义色（如青色、粉色）需要单独审核，本轮不新增。

### 3.5 其他功能色

| 用途 | 规范 |
|---|---|
| 选区 `::selection` | 沿用 `rgb(59 130 246 / 18%)` |
| 滚动条 | 沿用 `#d7ddee` / hover `#c3cbe0` |
| Modal 遮罩 | `rgb(20 28 52 / 38%)`，**去掉 `backdrop-filter: blur(3px)`**（见 §9） |
| Topbar 背景 | 由 `rgb(244 247 252 / 82%) + blur(14px)` 改为 `var(--canvas)` 或 `rgb(244 247 252 / 96%)` 实色，**去掉毛玻璃**（见 §9） |
| 错误/成功提示条 | 统一 `--rose-soft + --rose-ink + 1px #f7dada`、`--green-soft + --green-ink + 1px #d7ecdf`；各页自写的 `.notice` / `.error-banner` 配色归并到这一组 |

---

## 4. 字体、字号、字重、行高

### 4.1 字体族（不变）

```css
font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI",
  "PingFang SC", "Hiragino Sans GB", "Microsoft YaHei", sans-serif;
```

- 代码、Markdown 源文、ID 展示：`ui-monospace, SFMono-Regular, Menlo, monospace`（现用于 `ContentDetailPanel.vue`、`ContentFormDialog.vue`）。
- 大数字、统计值、表格数字列：`font-variant-numeric: tabular-nums`（现 `LevelBadge` 已使用）。

### 4.2 字号层级（在现有主流刻度上收敛）

| Token | 值 | 字重 | 行高 | 用途 | 现状来源 |
|---|---|---|---|---|---|
| `--text-display` | 34px | 700 | 1.1 | Dashboard 大指标数值 | `.stat-value` 34px/760 |
| `--text-hero` | 30px | 700 | 1.25 | 首页问候语，仅首页 | `.greet-text h1` 30px/760 |
| `--text-page-title` | 27px | 700 | 1.3 | 页面 H1、项目工作空间标题 | `ProjectsView` 27px/720、`ProjectWorkspaceHeader` 27px/740；`ProjectDetailView` 25px 归并到此档 |
| `--text-page-title-sm` | 22px | 700 | 1.3 | ≤760px 的页面 H1 | `ProjectWorkspaceHeader` 640px 断点 22px |
| `--text-section` | 17px | 600 | 1.4 | 面板 H2、Modal 标题、空态标题 | `.panel-title h2`、`ModalDialog` 17px/650 |
| `--text-card-title` | 16px | 600 | 1.45 | 卡片标题、列表主行 | `ProjectCard` 16px/650 |
| `--text-body` | 14px | 400/500 | 1.6 | 页面正文、表单正文、首页说明 | `style.css` base 14px |
| `--text-body-sm` | 13.5px | 400/500/600 | 1.55 | 导航项、按钮、输入框、Tab | `.sidebar-nav a`、`.pf-btn`、`.pf-input` |
| `--text-list` | 13px | 400/500 | 1.6 | 列表正文、描述、通知、提示条 | 各页描述/`.notice` 13px |
| `--text-caption` | 12.5px | 400/500/600 | 1.6 | label、meta、辅助说明、徽标、Popover | `.pf-label`、`.project-nav-item` |
| `--text-micro` | 12px | 400/600 | 1.5 | hint、时间戳、StatusPill、角标组 | `.pf-hint`、`StatusPill` |
| 图表刻度专用 | 11.5px | 400 | 1.4 | **仅**图表坐标轴/密集刻度，不用于说明文字 | 现 118 处 11.5px 大多需上调到 12/12.5 |

归并规则（UX-03 起执行）：

- `12.8px → 12.5px`；`11px / 10.5px → 12px`（图表刻度除外）；`9.5px / 9px → 10px` 仅限纯数字角标且最小高度 18px，其余一律升到 12px；`15px / 15.5px → 14px 或 16px` 按语义选择；`28px → 27px`。
- 11.5px 是否全面退出图表以外的用途，标记 **TBD-3**（需逐页核对密度）。

### 4.3 字重

| Token | 值 | 用途 |
|---|---|---|
| `--weight-regular` | 400 | 正文 |
| `--weight-medium` | 500 | 导航、列表主行、强调正文 |
| `--weight-semibold` | 600 | 按钮、label、徽标、面板标题、卡片标题 |
| `--weight-bold` | 700 | H1、大数字、品牌名 |

归并：`550/620/650/660/680 → 600`（标题类 `650` 也可取 `700`，以不削弱层级为准）；`720/740/750/760 → 700`。不再新增中间字重。

### 4.4 行高与字距

- 正文/长文本：`1.6–1.7`（沿用 `.pf-hint 1.6`、`ProjectCard .project-desc 1.65`、`textarea 1.7`）。
- 标题：`1.25–1.4`；大数字 `1–1.1`。
- 负字距只保留在 ≥22px 的标题与大数字：`-0.4px ~ -1px`，正文与 12px 级文字不使用负字距。
- 长正文阅读列宽见布局文档 §4（不超过约 720px）。

---

## 5. 圆角、阴影、控件高度、动效、层级

### 5.1 圆角（语义化，替代散值）

| Token | 值 | 用途 |
|---|---|---|
| `--radius-xs` | 6px | kbd、极小标签、代码 chip |
| `--radius-control` | 8px | 输入框、Select、方形次按钮、分页按钮、列表项 hover、菜单项 |
| `--radius-card` | 16px | 卡片、面板、空态容器（沿用现 `--radius-md`） |
| `--radius-modal` | 16px | Modal、Drawer、Popover 容器（`GlobalSearch`/`NotificationBell` 已用 16） |
| `--radius-pill` | 999px | 主按钮、Tab、StatusPill、LevelBadge、搜索框、头像按钮 |

- 现有 `--radius-sm:12px / --radius-md:16px / --radius-lg:20px` 与组件内 `9/10/11/13px` 的映射关系在 UX-03 统一处理，映射表标记 **TBD-4**；新代码只使用上表语义 Token。
- 不再新增 `22px` 等一次性圆角。

### 5.2 阴影与边框

| Token | 用途 |
|---|---|
| `--shadow-xs` | 卡片、搜索框、图标按钮的默认静态层次（现值保留） |
| `--shadow-sm` | 仅用于需要浮起的主面板；普通卡片优先 `1px var(--line)` 边框 + `--shadow-xs` |
| `--shadow-md` | Popover、Dropdown、账号菜单 |
| `--shadow-pop` | Modal、Drawer |

- 禁止卡片 hover 上浮 `translateY(-2px)` + 大投影的组合（现 `ProjectCard.vue:114-118`）；hover 只改边框色与 `--shadow-xs → --shadow-sm`。
- 禁止 `stat-card::after` 一类 radial 渐变装饰（`DashboardView.vue:971-983`）。

### 5.3 控件高度

| 档位 | 高度 | 用途 |
|---|---|---|
| 紧凑 | 32px | 面板内联操作、行内小按钮、`.empty-btn` |
| 次紧凑 | 36px | 分页按钮、账号菜单触发器、次级导航项 |
| 默认 | **40px** | 主/次/危险按钮、Input、Select、DatePicker、全局搜索框（现 40）、图标按钮（现 bell 38 → 40） |
| 触控 | 44px | ≤760px 时的主要按钮、输入框、导航项（WCAG 目标尺寸） |

- `.pf-input` 42px、`.create-btn` 42px、`.pf-btn` 40px、`.primary-btn` 38px 统一向 40px 收敛；移动端关键控件 44px。
- 圆角主按钮 + 方形输入框是现有风格，保留；但同一表单项内的按钮与输入高度必须一致。

### 5.4 动效

- 仅保留功能反馈动效：颜色/背景/边框过渡 `0.18s var(--ease)`、Modal 淡入 `0.18s`、菜单 `0.14s`、spinner。
- 禁止：装饰性漂浮、视差、卡片上浮、无限 shimmer 之外的循环动画、图标无意义跳动。
- 骨架屏 shimmer（`DashboardView.vue:1972-1987`、`ProjectGridSkeleton.vue`）保留，但必须响应 `prefers-reduced-motion: reduce`：关闭 shimmer 与所有过渡动画。

### 5.5 z-index 层级（把现有散值固化）

| Token | 值 | 现状对应 |
|---|---:|---|
| `--z-sticky` | 20 | `.topbar` |
| `--z-dropdown` | 30 | `.account-menu` |
| `--z-popover` | 40 | `.search-pop`、`.notification-pop` |
| `--z-modal` | 60 | `.modal-backdrop` |
| `--z-toast` | 80 | 预留（当前无 Toast 组件，见 §12 TBD-7） |

---

## 6. 表单与输入控件规范

### 6.1 Input / Textarea

- 基元：`forms.css .pf-input`，高度 40px、padding `0 13px`、`--radius-control`、边框 `1px var(--line-strong)`、字号 13.5px、文字 `--ink-1`。
- Textarea：`min-height:92px`、`line-height:1.7`、`resize:vertical`（沿用现值）。
- hover：边框加深到 `#cfdcf3`（现 `.pf-btn--ghost:hover` 已使用该色）；focus：`border-color: var(--brand)` + `box-shadow: 0 0 0 3px var(--brand-ring)`，**同时保留全局 `:focus-visible` 的 2px outline**。
- 错误：输入框 `border-color: var(--rose)`，下方 `--text-micro` 错误文字使用 `--rose-ink`，并用 `aria-describedby` 关联；不允许只用 `.pf-error` 顶部横幅代替字段级错误。
- label：`.pf-label`（12.5px/600/`--ink-2`）始终可见；必填标记 `.pf-required`（`--rose`）、可选标记 `.pf-optional` 改用 `--ink-3`。

### 6.2 Select / DatePicker

- 不引入第三方组件，原生 `<select>` 复用 `.pf-input` 外观：同高 40px、同圆角、同焦点环；自定义下拉箭头用 16px 线性图标，颜色 `--ink-3`。
- DatePicker 当前未封装组件，各表单使用原生日期/时间输入；V2 要求：统一 `type="date" / "datetime-local"` 的外观与高度，明确时区展示口径（UTC+8 / 浏览器本地的差异属于 UX_AUDIT_V2 T-04、S-06、L-02 的功能修复，不靠样式解决）。
- 下拉选项面板遵循 Popover 规范（§7.7），支持键盘上下键与 Enter 选择。

### 6.3 表单布局

- `.pf-form` gap 18px → 20px；`.pf-group` gap 8px 保留；`.pf-row` 双列 `1fr 1fr`、gap 16px，≤600px 折单列（现值保留）。
- `.pf-actions` 右对齐、gap 10px，主按钮在最右；危险操作不得与“保存”并排同级，放入独立危险区（参见布局文档 §7.5）。
- 提交中：主按钮 disabled + `.pf-spinner`，禁止重复提交；错误显示在 Dialog/表单内部（对应 UX_AUDIT_V2 S-04 的交互要求）。

---

## 7. 组件规范

### 7.1 Button

| 类型 | 外观 | 用途 |
|---|---|---|
| Primary | 底 `--brand-strong`、白字、`--radius-pill`、默认 40px、padding `0 20px`、13.5px/600 | 每视图唯一主操作；hover 用 `#1d4ed8`，不加投影、不上浮 |
| Secondary（Ghost） | 白底、`1px var(--line-strong)`、文字 `--ink-2`；hover 底 `--brand-soft`、文字 `--brand-strong` | 次要操作、取消 |
| Danger | 默认呈现为 Secondary 外观 + `--rose-ink` 文字；只有最终确认按钮使用 `--rose-strong` 实底白字 | 删除、归档、彻底删除的确认 |
| Link / 文字按钮 | `--brand-strong` 文字，无底无边框 | 低优先级跳转 |
| Icon Button | 40×40（移动 44）、圆形或 `--radius-control`、图标 18px、`--ink-2` | 通知、关闭、更多菜单；必须有 `aria-label` |

状态：`hover / active / focus-visible / disabled / loading` 五态齐全。disabled 使用 `opacity:.55` + `cursor:not-allowed`（现 `.pf-btn` 做法）并保留可读文字色，不得把 disabled 文字降到 `--ink-4` 以下对比度。

### 7.2 Badge / StatusPill / LevelBadge

- 统一基元：`components/ui/StatusPill.vue`（`4px 10px`、pill、12px/600）。
- tone 扩展为 `neutral / primary / success / warning / danger / violet`，文字色一律使用 §3.4 的 `*-ink`。
- `ProjectStatusBadge.vue` 合并进 StatusPill：`draft→neutral`、`active→primary`、`paused→warning`、`completed→success`、`archived→neutral`（文字改 `--ink-3`，不再用 `#949cab`）。
- `LevelBadge.vue` 保留为掌握等级专用组件（L0–L4、`tabular-nums`、带边框），不泛化为通用状态组件；其 `--brand-strong` / `#0d7a3e` / `#8a5f08` 与 V2 文字色一致，无需改色。
- 数字角标（通知）：白字 / `--rose`，最小高度 18px、字号 ≥10px；同一数字不得重复计数（G-07 属逻辑修复）。

### 7.3 Progress

- 形态：轨道高 **6px**（`CommitmentRuleCard` 现值）或 8px（大指标），二选一按场景固定；轨道 `--surface-sunken`、填充纯色 `--brand`，禁止 `--brand-grad` 与多色渐变（现 `.stat-bar`、`.mini-bar` 需改）。
- 必须带文本：已安排/目标分钟、完成百分比或“未设置目标”；`role="progressbar"` + `aria-valuenow/min/max`。
- 不以 100% 封顶真实进度（对应 D-01：超额完成不能被截断）；未配置目标、无数据时**不渲染进度条**，改显示对应状态文案。
- 相对条形（如项目投入对比）不得标注 `%`（D-03）。

### 7.4 Card / Panel / List / Table

尺寸、内边距与使用边界见 `UX_LAYOUT_GUIDELINES.md` §5；这里只定外观：白底、`--radius-card`、`1px var(--line)`、`--shadow-xs`，面板标题 `--text-section`/600，标题区与内容区间隔 16px，分隔用 `--line` 细线而非嵌套卡片。

### 7.5 Modal（修复现有 `ModalDialog.vue`）

- 宽度：默认 560px（现值）；复杂表单/详情可用 720px 宽档；移动端 ≤600px 时左右 padding 12px、接近全宽（现值保留）。
- 结构：header（标题 17px/600 + 可选描述 12.5px/`--ink-3`）/ body / footer（`.pf-actions`）。
- 必须补齐（UX_AUDIT_V2 G-05）：
  1. focus trap，打开时初始焦点落在第一个可交互元素或标题；
  2. 关闭后焦点恢复到触发元素；
  3. `role="dialog"`、`aria-modal="true"`、标题用 `aria-labelledby` 关联真实 `id`（当前用 `aria-label` 可保留作兜底）；
  4. 表单脏数据或 submitting 时，Esc/遮罩点击不直接关闭，需二次确认或禁用；
  5. 保留 Esc 关闭与滚动锁。
- 所有 `window.confirm`（Proposals、Life、Review 等）替换为 ModalDialog 危险确认模式，按钮文案写清动作对象。

### 7.6 Drawer（当前不存在）

- 是否引入 Drawer 承载“任务详情 / 内容详情 / 计划链接”等次级详情，标记 **TBD-5**；在审核前不得新增该组件。
- 若批准：右侧滑出、宽 480px（≤760px 全屏）、`--z-modal`、与 Modal 相同的焦点与 Esc 规则、遮罩同 Modal；详情为只读 + 明确主操作，编辑仍走 Modal。

### 7.7 Popover / Dropdown / Tooltip

- 复用现有三种 Popover 形态的统一外观：白底、`1px var(--line)`、`--radius-modal`、`--shadow-md`、padding 12px、z-index `--z-popover`。
- 全局搜索结果面板：`max-height:420px` 内部滚动（现值）；通知面板宽 280px（现值）；账号菜单宽 208px（现值）。
- 必须具备：外部点击关闭、Esc 关闭、`aria-expanded`、菜单项 `role="menuitem"`；键盘方向键导航在 UX-03 补齐。
- 关键入口不允许只有图标没有文字或可访问名称；Tooltip 只作补充说明，不能承载唯一信息。

---

## 8. 状态规范（Empty / Loading / Error / Disabled / Focus）

### 8.1 Empty

- 统一抽象 `EmptyState`（由 `ProjectsEmptyState.vue` 提升）：图标（54px 圆角块 + 26px 线性图标，现值）+ 标题 17px/600 + 说明（≤420px、`--ink-3`、13px/1.7）+ 1 个主操作或 1 主 1 次操作。
- 必须区分四种空：**从未有数据 / 筛选无结果 / 数据不足（图表）/ 加载失败被当成空**。最后一种属于 Error，不得显示 Empty 文案（对应 D-05、REP-03、PC-04、PP-04、Q-02）。
- 面板内局部空态用紧凑版（无大图标、padding 22px 0，沿用 `.panel-empty`），页面级空态用完整版（padding 56px 24px、1px dashed `#dde3ee`，沿用 `ProjectsEmptyState`）。
- 空态文案必须给出真实可执行的下一步，并说明数据如何产生（复习、掌握、报告等页面的具体要求见 UX_AUDIT_V2 R-01、M-03、REP-05）。

### 8.2 Loading

- 首屏/区块加载：骨架屏（合并 `ProjectGridSkeleton` 与 Dashboard `.skeleton-row` 为统一基元），高度接近真实内容，避免布局跳动。
- 操作进行中：按钮 spinner（`.pf-spinner`）+ disabled；行级操作用行内 pending，不只禁用单卡（PP-05）。
- 面板刷新：保留旧数据并标注“正在更新”，避免旧结果被误认为新范围结果（AI-03）。
- 加载容器使用 `aria-busy="true"`；超过约 10s 的等待给出文字提示（具体阈值 TBD-6）。

### 8.3 Error

- 三级呈现：字段级（§6.1）→ 区块级（面板内错误 + 局部重试）→ 页面级（错误说明 + 重试 + 返回）。
- 配色统一 §3.5 错误提示条；错误文字 `--rose-ink`。
- 多个并行请求必须分域报告错误，不允许共享一个 error 变量互相覆盖（REP-03、T-02），也不允许失败静默成空态（D-05）。
- 网络结果未知（超时/断网）时，文案区分“未提交 / 提交中 / 已保存 / 结果未知”，与 ADR-010 的客户端计时边界一致（UX_AUDIT_V2 §8.1）。

### 8.4 Disabled

- 仅用于“当前不可执行但存在”的操作；完全无意义的功能应隐藏或解释原因。
- 外观：`opacity:.55`、`cursor:not-allowed`、输入框底 `--surface-sunken`；文字仍须可读。
- 禁用原因需要就近说明（hint 或 Tooltip），例如未审核 AI 题、服务未配置。

### 8.5 Focus

- 全局 `:focus-visible { outline: 2px solid var(--brand); outline-offset: 2px; }` 保留，任何组件不得 `outline: none` 而不给替代。
- 输入类控件用品牌边框 + 3px `--brand-ring` 光晕作为焦点样式，与 outline 叠加不冲突。
- 焦点顺序与视觉顺序一致；Modal/Popover 打开后焦点必须进入其中，关闭后恢复。

---

## 9. 明确不采用的视觉手法

1. **大量渐变**：停用 `--canvas-grad` 多层径向渐变、`--brand-grad` 按钮/进度渐变、`.mini-bar` 渐变、`.stat-card::after` 径向装饰、`.quote-card` 渐变底；渐变是否保留单一顶部品牌浅底为 TBD-1。
2. **玻璃拟态**：移除 Topbar `backdrop-filter: blur(14px)` 与 Modal 遮罩 `blur(3px)`，改实色背景与常规遮罩。
3. **装饰动效**：不做卡片上浮、漂浮元素、视差、无限循环装饰动画；仅保留功能反馈过渡，并支持 `prefers-reduced-motion`。
4. **无意义图标**：图标只用于导航、状态、操作与类型识别；不为每个指标/标题强行加彩色图标底（`.panel-icon--*` 五色系统在本轮收敛为品牌蓝或中性色，具体保留范围 TBD-8）。
5. **不引入新 UI 框架 / 图标库 / 动效库**。

---

## 10. 组件复用、修复、合并、废弃清单

> 下表是设计建议，**尚未执行任何代码改动**。所有“合并/废弃”指后续 UX-03 起的重构方向，业务功能入口不删除。

### 10.1 复用并修复

| 文件 | 动作 |
|---|---|
| `frontend/src/components/ui/ModalDialog.vue` | 复用；补 focus trap、焦点恢复、dirty/submitting 关闭保护、危险确认模式 |
| `frontend/src/components/ui/StatusPill.vue` | 复用；文字色切换到 `*-ink`，扩展 violet/neutral tone |
| `frontend/src/components/mastery/LevelBadge.vue` | 复用；保持掌握等级专用 |
| `frontend/src/styles/forms.css`（`pf-*`） | 复用并扩展：尺寸档、Select、字段级错误、hint 改 `--ink-3` |
| `frontend/src/components/ui/GlobalSearch.vue` | 复用；样式符合规范，功能修复（请求代际、直达详情）另属 G-06 |
| `frontend/src/components/ui/NotificationBell.vue` | 复用；图标按钮 38→40、角标字号与计数去重（G-07） |
| `frontend/src/components/navigation/ProjectNavigation.vue` | 复用；激活态匹配深链（G-02），外观并入 Tab 规范 |
| `frontend/src/composables/useProjectContext.ts` | 唯一项目上下文来源，不新建项目 store |
| `frontend/src/components/projects/ProjectsEmptyState.vue` | 提升为通用 `components/ui/EmptyState.vue`，保留 filtered/非 filtered 双形态 |
| `frontend/src/components/projects/ProjectGridSkeleton.vue` | 与 Dashboard `.skeleton-row` 合并为通用骨架基元 |
| `frontend/src/components/projects/ProjectCard.vue` | 复用；去掉 hover 上浮，信息字段按 UX-04 补真实进度/最近学习 |

### 10.2 合并

| 现状重复 | 合并目标 |
|---|---|
| `components/projects/ProjectStatusBadge.vue` 与 `components/ui/StatusPill.vue`（配色两套） | 统一 StatusPill + 项目状态→tone 映射（`PlanStatusPill.vue` 的包装方式可沿用） |
| 各视图 `.page-header`（Projects、Plans、Sessions、Review、Mastery、Reports、Contents、Questions、Artifacts、Proposals、Roadmaps、ProjectExecution、ProjectContents 等） | 通用 `PageHeader`（标题/描述/主操作/面包屑槽位） |
| 各视图 `.error-banner` / `.notice` / `.state-block--error` | 通用 `ErrorBanner` / `InlineNotice` |
| 各面板 `.panel-state` / `.panel-empty` | `EmptyState` 紧凑版 + `AsyncState` 包装 |
| `ProjectWorkspaceHeader.vue` 与 `ProjectDetailView.vue` 的 `.detail-header` | 项目页统一头部（属 UX-05 概览/设置拆分的一部分） |
| `create-btn` / `primary-btn` / `ghost-btn` / `page-btn` / `empty-btn` 等按钮散实现 | `pf-btn` + 尺寸/类型修饰类 |
| `DashboardView.vue` 的 `PROJECT_ICON_PATHS` 与 `views/projects/project-rules.ts` 的 `PROJECT_TYPE_ICONS` | 项目域共享 icon 映射（UX_AUDIT_V2 §6） |
| schedule/session/report/ProjectOverviewMetrics 各自的 `formatMinutes` | 基础格式化合并，保留 `0 / 未知 / 未配置 / 负偏差` 的业务差异 |
| `DashboardView.vue` `.stat-bar` / `.mastery-strip`、`CommitmentRuleCard.vue` `.progress-track` | 通用 `ProgressBar` 基元（含语义与文本） |

### 10.3 废弃（样式/用法，不是删除功能）

| 对象 | 处理 |
|---|---|
| `--brand-grad`、`--canvas-grad`、`.mini-bar` 渐变、`.stat-card::after` 装饰、`.quote-card` 渐变 | 停用（TBD-1 审核后定最终背景） |
| `--ink-4` 承载关键说明文字的用法 | 禁止；迁移到 `--ink-3` |
| `.sidebar-nav-secondary` 的 `!important` 覆盖（`App.vue:356-360`） | 用导航层级样式取代 `!important` |
| 卡片 hover `translateY`、Topbar/Modal `backdrop-filter` | 移除 |
| `window.confirm` 确认交互 | 替换为 ModalDialog 危险确认 |
| 12.8 / 11 / 10.5 / 9.5 / 9px 等非刻度字号、650/720/760 等碎字重 | 按 §4 归并 |

---

## 11. 粉色悬浮快捷按钮的核实要求

- UX_AUDIT_V2 §2.3 已对 `frontend/src` 检索 `position: fixed`、`floating`、`fab`、“悬浮/快捷按钮”等，仅 `ModalDialog.vue` 遮罩命中；**源码层面未找到 Learna 实现该按钮的证据**。
- 因此本规范**不为其定义样式、不决定保留或移除**。后续（UX-03 及以后）必须先在运行时检查真实 DOM：元素归属、Shadow Root、浏览器扩展注入、第三方脚本，确认属于 Learna 代码后再评估功能、必要性与入口层级。
- 禁止仅凭截图推断其来源，也禁止以“清理截图”为目的添加全局隐藏规则。

---

## 12. TBD（需设计/产品审核后才能实施）

| ID | 待定项 |
|---|---|
| TBD-1 | 主区背景是否完全纯色，还是保留单层极浅品牌渐变 |
| TBD-2 | placeholder 是否强制 ≥4.5:1（改 `--ink-3`），还是允许 `--ink-4` 弱色 |
| TBD-3 | 11.5px 是否仅保留在图表刻度；通知角标 9px→10px 的视觉确认 |
| TBD-4 | 旧 `--radius-sm/md/lg` 到新语义圆角的逐组件映射表 |
| TBD-5 | 是否新增 Drawer 组件及其承载的详情场景 |
| TBD-6 | Loading 长等待提示的阈值与文案 |
| TBD-7 | 是否需要全局 Toast（当前只有横幅/行内状态，本规范不预设引入） |
| TBD-8 | 彩色面板图标（brand/green/amber/violet/rose）保留范围 |
| TBD-9 | 粉色悬浮按钮的运行时来源与处置（见 §11，未核实前不动） |

---

## 13. 实施与验收衔接

- 本规范由 UX-03 落地为 `tokens.css` / `forms.css` 与 `components/ui/*` 的改造；业务页面在 UX-04～UX-10 分批接入。
- 验收必须包含 1440×900、1920×1080、1024×768 与手机宽度截图，并核对：辅助文字对比度、主操作层级、五态完整性、键盘焦点路径。
- 本文不代表任何页面“已完成”整改；未运行的检查一律记为 Not Run。
