# ADR-028: AI 生成题入口与待审核落库口径

**状态：** 已落定（2026-12-02，M08 Phase 3 / M12）
**影响范围：** M08 `question`、M12 `ai_task`、ai-service 内部端点、前端题库页
**依据：** PRD §9.4（AI 生成题目）；M08 模块设计 §6、§10；ADR-013 D-56；ADR-024（AI 路线生成的落库边界）

## 背景

M08 Phase 1/2 已落地审核状态机、`source` 字段与审核留痕，但 AI 生成入口一直未实现；拍照录题与 OCR 仍被「图片规格 / OCR 提供方未定」阻塞（PRD §18 第 10/11 项）。本阶段只做 AI 生成题，不触碰图片链路。

PRD §9.4 的硬要求：AI 生成的题目必须经过内容、答案、解析校验，并由用户确认后才能进入正式题库；未确认题可作临时练习，但不得进入掌握统计。

## 决策

### D-155：接口归 M12 编排，落库归 M08

- 对外 `POST /api/v1/ai/questions/generate`，与 `/ai/roadmaps/generate` 同级；
- Rust 侧 `ai_task::question` 负责归属校验、上下文组装与调用模型；
- 落库由题库域公开入口 `question::ai::create_pending` 完成，`ai_task` 不直接写 `questions` / `question_versions`；
- Python 侧 `POST /internal/questions/generate` 只做「提示词 + 模型 + 严格结构校验」，不访问业务库。

### D-156：首版支持五类题型

`single_choice / multiple_choice / true_false / fill_blank / short_answer`。计算题、编程题、论述题、翻译题的答案结构更强，生成质量与校验成本更高，后续按题型逐个开放；未开放题型返回 422，不静默降级。

请求约束：

- `count` 1–10（缺省 3）；
- `difficulty` 可空，1–5；
- `topic` ≤ 500 字，`reference_text` ≤ 8000 字；
- `topic` / `reference_text` / `content_id` / `project_id` 至少提供一项作为上下文；
- `content_id` 校验归属后同时作为知识点关联；`project_id` 只提供上下文，不写 `practice_sessions`。

### D-157：候选题固定为待审核态

- `questions.source = 'ai_generated'`、`review_status = 'pending_review'`；
- `question_versions.created_by = 'ai'`；
- 每题写一条 `question_review_histories`：`from_status = null → pending_review`、`actor = ai`、`reason = "ai-generated: <model>"`；
- 整批写入在单事务内完成，任一题失败整批回滚；
- **绝不自动 approve**，也不因生成成功而写 `approved_at` / 掌握度。

### D-158：双重校验，失败即 502 且不落库

1. Python Pydantic 严格模式（`extra="forbid"`）校验输出结构、题型白名单、选项数量、答案与 `is_correct` 一致性；
2. Rust `ai_task::question_rules` 再用题库的 `normalize_stem` / `normalize_options` / `validate_answer_payload` 复核题型、选项与答案；
3. 任一层失败返回 502 `UPSTREAM_ERROR`，不写任何题目行。

校验复用题库规则而不是在 AI 侧另写一套，避免「AI 入口能写入、人工入口写不进」的双口径。

### D-159：OCR / 图片仍不做

本阶段不建 `question_assets`、不提供 multipart 端点、不实现 OCR。图片规格与 OCR 提供方未定，按 AGENTS「禁止空实现伪装完成」处理。

### D-160：前端入口与提示

- 题库页提供「AI 生成题」入口；生成成功后刷新列表并自动选中第一道候选；
- 页面明确提示「候选题处于待审核状态，逐题确认后才进入正式统计」；
- 前端请求超时放宽到 100 秒（与 AI 分析、路线生成一致）。

## 后果

- AI 生成题进入主流程，但必须经过现有 `POST /questions/{id}/review` 审核；
- 未确认候选题可被 `custom` 练习使用，但 M06 统计仍只认 `approved`（既有规则，无需改动）；
- 后续开放更多题型时，只需扩展 Python 白名单与 Rust `SUPPORTED_TYPES`，落库结构不变；
- OCR、图片压缩、原始图保留仍为已知阻塞项，需先完成图片规格评审。
