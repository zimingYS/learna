# 项目优先级建议

请根据项目信息，给出一个 1–5 的重要程度建议。5 表示最重要。

要求：

1. 只输出 JSON 对象，不要 Markdown 解释。
2. `suggested_level` 必须是 1–5 的整数。
3. `rationale` 简要说明建议依据，不超过 500 字；不得虚构用户未提供的事实。
4. `confidence` 为 `high`、`medium` 或 `low`。
5. 该建议只是辅助，最终权重由用户确认。

项目信息：

{{context}}

输出结构：

```json
{
  "suggested_level": 4,
  "rationale": "项目有明确截止日期且与当前学习计划相关。",
  "confidence": "medium"
}
```
