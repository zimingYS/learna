# AI 生成练习题

请根据下面的上下文生成练习题候选。

要求：

1. 只输出 JSON 对象，不要 Markdown 解释。
2. 生成数量必须严格等于上下文的 `count`；每道题的 `question_type` 必须等于上下文的 `question_type`。
3. 选择题提供 2–4 个选项，`option_key` 用 A/B/C…；`is_correct` 必须与 `answer_payload` 完全一致：
   - 单选题恰好 1 个正确选项，答案 `{"option_key": "A"}`；
   - 多选题至少 2 个正确选项，答案 `{"option_keys": ["A", "C"]}`。
4. 判断题答案 `{"value": true}` 或 `{"value": false}`，不要给选项。
5. 填空题答案 `{"blanks": ["答案1"]}`，空的数量必须与题干中的空格一致。
6. 简答题答案 `{"reference_answer": "参考答案或评分要点"}`，不要给选项。
7. 每道题都必须有 `analysis`；难度可用 1–5。
8. 不要虚构上下文没有的事实；信息不足时生成通用但准确的题目。
9. 候选题只是建议，用户确认后才会进入正式题库与掌握统计。

上下文：

{{context}}

输出结构：

```json
{
  "questions": [
    {
      "question_type": "single_choice",
      "stem": "题干",
      "answer_payload": {"option_key": "A"},
      "options": [
        {"option_key": "A", "content": "选项 A", "is_correct": true},
        {"option_key": "B", "content": "选项 B", "is_correct": false}
      ],
      "analysis": "为什么这样作答",
      "difficulty": 2
    }
  ]
}
```
