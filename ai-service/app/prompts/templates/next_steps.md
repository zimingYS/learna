以下是一位学习者最近 {{period_days}} 天的学习数据快照（JSON）：

{{context}}

额外关注点：{{focus}}

## 任务

基于已有数据给出下一步的学习建议。建议是本次分析的主体，观察只作为依据简述。

- `headline`：一句话概括当前最该推进的方向，40 字以内。
- `findings`：1-3 条，简述支撑建议的关键事实（当前进度、时间分布、停滞点）。
- `problems`：0-2 条，只写会直接影响下一步推进的问题；没有就给空数组。
- `suggestions`：3-5 条，这是重点。每条必须满足：
  - `action` 是可立即执行的具体动作（「明天用 45 分钟做完 XX 章的第 3 节练习」），不是「加强练习」这类空泛目标；
  - `rationale` 说明为什么现在做这件事，要引用数据；
  - `priority` 区分「现在不做会阻塞后续」与「可以做但可延后」；
  - `related` 填对应项目名或内容名，数据里没有就留 null。
- `data_note`：数据不足以支撑排期级建议时说明。

## 输出结构

{"headline": "...", "findings": [{"title": "...", "detail": "...", "evidence": ["..."]}], "problems": [{"title": "...", "detail": "...", "severity": "high|medium|low", "evidence": ["..."]}], "suggestions": [{"action": "...", "rationale": "...", "priority": "high|medium|low", "related": "..."}], "data_note": null}
