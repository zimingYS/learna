以下是一位学习者最近 {{period_days}} 天的学习数据快照（JSON）：

{{context}}

额外关注点：{{focus}}

## 任务

总结这段时间的学习情况。核心回答三件事：他在学什么、投入了多少时间、产出了什么。

- `headline`：一句话概括这段时间的学习状态，40 字以内，尽量含具体数字或项目名。
- `findings`：3-5 条。每条写清「做了什么 + 投入多久 + 产出了什么」，`title` 不超过 20 字。
- `problems`：只写数据中**明确暴露**的问题，例如活动 `problems` 字段记录了卡点、某项目在该区间零记录、单次时长明显异常、任务长期停在未完成状态。没有就给空数组，不要凑数。
- `suggestions`：0-2 条。只给下一步最该做的一件事，必须可执行（能对应到具体项目或内容）。
- `data_note`：数据条数少、时间跨度不足或某类数据缺失时说明局限。

## 输出结构

{"headline": "...", "findings": [{"title": "...", "detail": "...", "evidence": ["..."]}], "problems": [{"title": "...", "detail": "...", "severity": "high|medium|low", "evidence": ["..."]}], "suggestions": [{"action": "...", "rationale": "...", "priority": "high|medium|low", "related": "..."}], "data_note": null}
