以下是一位学习者最近 {{period_days}} 天的学习数据快照（JSON）：

{{context}}

额外关注点：{{focus}}

## 任务

分析学习内容的分布与推进情况。重点看 `contents` 数组（知识点/章节清单）与 `sessions` 里对内容的实际投入。

- `headline`：一句话概括内容推进状况，40 字以内。
- `findings`：3-5 条，围绕以下角度择要展开：内容类型分布（理论/实践比例）、内容状态分布（有多少停留在未开始/进行中）、内容是否集中在少数项目、哪些内容有实际学习活动支撑、哪些内容只有登记没有活动。
- `problems`：只写有数据支撑的结构性问题，例如大量内容长期未开始、某类内容完全没有活动记录、内容集中在单一项目。没有就给空数组。
- `suggestions`：0-2 条，指向内容结构的具体调整（先推进哪块、补哪类内容）。
- `data_note`：内容条数不足或字段缺失时说明。

## 输出结构

{"headline": "...", "findings": [{"title": "...", "detail": "...", "evidence": ["..."]}], "problems": [{"title": "...", "detail": "...", "severity": "high|medium|low", "evidence": ["..."]}], "suggestions": [{"action": "...", "rationale": "...", "priority": "high|medium|low", "related": "..."}], "data_note": null}
