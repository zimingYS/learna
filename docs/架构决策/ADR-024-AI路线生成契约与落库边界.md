# ADR-024: AI 路线生成的契约与落库边界

**状态：** 已落定（2026-12-01，M12 Phase 2 前置）
**影响范围：** M12 `ai_task` / `ai-service`、M04 路线与阶段
**依据：** PRD §14.1、§14.3、§16.4；ERD §5.1、§5.5；M12 模块设计 §4、§10；ADR-020（提案边界）

## 背景

M12 已有学习分析与提案 Phase 1；路线生成 `POST /api/v1/ai/roadmaps/generate` 仍 501。
M12 §4 已给出推荐调用链：校验项目归属 → 构造项目上下文 → 事务外调 AI → 校验输出 →
事务写 `roadmaps(status=draft)` + `stages`，返回草案不 confirm。本 ADR 冻结该形态，
并明确它与 `plan_change` 提案的边界。

## 决策

### D-133：同步生成路线草案，保留 90s 上游超时

- `POST /api/v1/ai/roadmaps/generate`，请求 `{project_id, goal_description}`；
- 同步调用 ai-service `/internal/roadmaps/generate`；Rust `AiClient` 90s 超时；
- AI 输出只含 `summary` + `stages[]`（name/description），不生成任务、依赖、里程碑或完成条件；
- `goal_description` 1–2000 字，阶段 1–12 个（Python 与 Rust 双层校验）。

### D-134：AI 只写 draft，永不直接 confirm

- 单事务写入 `roadmaps(source='ai', status='draft', created_by=用户)` +
  `stages(status='pending', completion_method='user')`；
- `version = COALESCE(MAX(version),0)+1`，并发冲突重试一次后 409；
- 不写 `confirmed_at`，不触发 M04 active 路线降级；用户必须在规划工作台手动确认；
- 与 `plan_change` 的 `roadmap_change` 提案不同：后者是「创建单个任务」的变更提案，需用户接受；
  路线生成是「生成整份 draft 路线」，两者不可合并（M12 §10）。

### D-135：输出结构不合预期一律 502，不落库

- Python `RoadmapDraft` 使用 `extra="forbid"`，Rust `PythonRoadmapResponse` 再用
  `deny_unknown_fields` + 阶段数量/名称/重复名二次校验；
- 任一校验失败返回 `AppError::Upstream`（502），事务不开始；
- 不把非法输出截断成「能用的部分」——路线是结构，缺阶段比报错更难排查。

### D-136：项目归属与空项目拦截

- 生成前按 `project_id + owner_id` 查项目名；不存在/越权都 404；
- 生成前统计该项目已有阶段数，传给模型避免重复从零；不读取或修改其他项目；
- AI 服务未配置/不可达仍按既有 `Unavailable`(503) / `Upstream`(502) 映射，核心学习功能不受影响。

### D-137：reports / documents 仍保持 501

`/internal/reports/*` 与 `/internal/documents/*` 没有正式设计（文档解析涉及附件/OCR、报告涉及
统计口径），本阶段不实现、不开放对外端点；不得以空实现伪装完成。

### D-138：前端只提供「生成草案」入口

规划工作台新增按钮：用户输入目标描述 → 调生成端点 → 提示生成的路线版本与阶段数 →
刷新路线列表；确认动作仍走现有 `POST /projects/{pid}/roadmaps/{rid}/confirm`。

## 后果

- AI 路线生成从 501 变为可用，但只产生 draft；M04 的 confirm 事务仍是唯一激活路径；
- 路线生成不写 `change_proposals`，任务创建仍走提案路径；
- 后续若要生成知识点结构/练习题，沿用「AI 输出 → 严格校验 → draft/提案」模式，不复用路线表的 payload。
