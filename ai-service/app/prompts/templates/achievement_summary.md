以下是一位学习者最近 {{period_days}} 天的学习数据快照（JSON）：

{{context}}

额外关注点：{{focus}}

## 任务

总结这段时间的实际产出与成果。只统计数据里能证明的成果，不做鼓励式评价。

- `headline`：一句话概括产出，40 字以内，尽量带数量（时长合计、活动条数、证据条数）。
- `findings`：3-5 条，覆盖：累计投入时长与分布、完成的活动类型构成、产出的证据（笔记/链接/测试结果）、涉及的项目与内容范围、投入的连续性（是否集中在少数几天）。
- `problems`：0-2 条，只写「产出与投入不匹配」或「有投入无产出记录」这类可量化的问题；没有就给空数组。
- `suggestions`：0-2 条，指向如何把已有投入转化为可复用的成果（如补记证据、把练习结果落成记录）。
- `data_note`：证据数量为 0 或时长远小于活动条数时说明。

## 输出结构

{"headline": "...", "findings": [{"title": "...", "detail": "...", "evidence": ["..."]}], "problems": [{"title": "...", "detail": "...", "severity": "high|medium|low", "evidence": ["..."]}], "suggestions": [{"action": "...", "rationale": "...", "priority": "high|medium|low", "related": "..."}], "data_note": null}
