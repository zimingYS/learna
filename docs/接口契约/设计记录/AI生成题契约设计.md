# AI 生成题契约设计（M08 Phase 3 / M12）

**范围：** `POST /api/v1/ai/questions/generate`、`POST /internal/questions/generate`
**依据：** PRD §9.4；M08 模块设计 §6、§10；ADR-013 D-56；ADR-028（D-155 ~ D-160）
**状态：** ✅ 已设计并实现（2026-12-02）。

---

## 1. 职责划分

| 层 | 负责 |
|---|---|
| Rust `ai_task` | 归属校验、上下文组装、调 ai-service、输出二次校验、错误映射 |
| Rust `question::ai` | 单事务写入题目 / 版本 / 选项 / 知识点 / 审核留痕 |
| Python | 提示词渲染、模型调用、Pydantic 严格结构校验 |
| 前端 | 生成入口、上下文表单、待审核提示 |

不新增表；复用 `questions` / `question_versions` / `question_options` / `question_knowledge_points` / `question_review_histories`。

---

## 2. 接口

### 2.1 请求

`POST /api/v1/ai/questions/generate`

```json
{
  "question_type": "single_choice",
  "count": 3,
  "difficulty": 2,
  "content_id": "…",
  "project_id": null,
  "topic": "Rust 所有权与借用",
  "reference_text": null
}
```

- `question_type` 必填，首版五类；
- `count` 1–10，缺省 3；
- `difficulty` 可空，1–5；
- `topic` / `reference_text` / `content_id` / `project_id` 至少一项；
- `content_id` 必须属于当前用户，否则 404；同时关联为知识点；
- `project_id` 必须属于当前用户，否则 404；仅用于模型上下文。

### 2.2 响应

```json
{
  "items": [
    {
      "id": "…",
      "question_type": "single_choice",
      "source": "ai_generated",
      "review_status": "pending_review",
      "difficulty": 2,
      "stem": "…",
      "version_no": 1,
      "answer_payload": {"option_key": "A"},
      "answer_schema_version": "v1",
      "analysis": "…",
      "options": [
        {"option_key": "A", "content": "…", "is_correct": true, "sequence_no": 1}
      ],
      "knowledge_points": [{"content_id": "…", "title": "…", "is_primary": true}],
      "attempt_count": 0,
      "correct_count": 0,
      "archived_at": null,
      "created_at": "…",
      "updated_at": "…"
    }
  ],
  "model": "…",
  "generated_at": "…"
}
```

`items` 复用题目详情结构，便于用户直接核对答案与解析；只返回给所有者。

---

## 3. Python 输出结构

```json
{
  "questions": [
    {
      "question_type": "single_choice",
      "stem": "…",
      "answer_payload": {"option_key": "A"},
      "options": [
        {"option_key": "A", "content": "…", "is_correct": true},
        {"option_key": "B", "content": "…", "is_correct": false}
      ],
      "analysis": "…",
      "difficulty": 2
    }
  ],
  "model": "…",
  "prompt_tokens": 100,
  "completion_tokens": 80
}
```

- 题型、数量、答案结构必须与请求 / 上下文一致；
- 选择题 2–10 个选项，`is_correct` 与 `answer_payload` 完全一致；
- 判断题、填空题、简答题不得带选项；
- 简答题必须有 `reference_answer`；
- `deny_unknown_fields` / `extra="forbid"` 两层都拒绝多余字段。

---

## 4. 错误映射

| 场景 | 变体 | HTTP |
|---|---|---|
| 未认证 | `Unauthorized` | 401 |
| `content_id` / `project_id` 非本人或不存在 | `NotFound` | 404 |
| 题型不支持、数量越界、上下文全空、文本超长 | `Validation` | 422 |
| 模型未配置 / ai-service 不可达 | `Upstream` / `Unavailable` | 502 / 503 |
| 模型输出结构、题型、答案不一致 | `Upstream` | 502，不落库 |

---

## 5. 事务与副作用

- 调模型在事务外；
- 全部候选题目在**单事务**内写入：`questions` + `question_versions` + `question_options` + `question_knowledge_points` + `question_review_histories`；
- 任一题失败整批回滚；
- 不写 `practice_sessions`、`mastery_assessments`、`question_assets`。

---

## 6. 测试

- 后端 `tests/question_generate_flow.rs`：
  1. 生成 2 道候选 → source/review_status/知识点/审核留痕正确，approve 后变为 approved；
  2. 模型答案与选项不一致 → 502，题库无新增；
  3. 越权 content_id → 404 且不调模型；不支持题型 → 422 且不调模型。
- Python `tests/test_question_generate.py`：成功、上下文进提示词、答案不一致、多余字段、空批次、未配置。
- 前端 `tests/ai-question-api.test.ts`：请求字段与超时；题库页入口与待审核提示。
