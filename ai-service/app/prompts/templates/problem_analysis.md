以下是一位学习者最近 {{period_days}} 天的学习数据快照（JSON）：

{{context}}

额外关注点：{{focus}}

## 任务

分析学习中遇到的困难与瓶颈。主要依据：活动记录里的 `problems` 字段、停滞的任务、缺失的证据、时长波动。

- `headline`：一句话点出最值得注意的困难模式，40 字以内。
- `findings`：2-4 条，描述观察到的现象（不是猜测原因），每条要能被数据定位。
- `problems`：2-4 条，这是本次分析的主体。每条包含：现象、可能的影响、`severity` 分级（反复出现且阻塞进度为 high；偶发为 medium；一次性为 low）。`detail` 要写清「哪条数据说明了这一点」。
- `suggestions`：1-3 条，针对上面每个 high 级问题给一条可执行对策；对策必须是学习动作，不是「调整心态」这类空话。
- `data_note`：若 `problems` 字段普遍为空、或证据数据缺失，必须说明「困难主要来自推断而非直接记录」。

## 输出结构

{"headline": "...", "findings": [{"title": "...", "detail": "...", "evidence": ["..."]}], "problems": [{"title": "...", "detail": "...", "severity": "high|medium|low", "evidence": ["..."]}], "suggestions": [{"action": "...", "rationale": "...", "priority": "high|medium|low", "related": "..."}], "data_note": null}
