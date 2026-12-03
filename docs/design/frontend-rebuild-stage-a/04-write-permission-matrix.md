# 04 业务写入权限矩阵

> Rust Backend 是唯一业务数据写入权威；前端所有写入必须经统一动作层，禁止直接改状态或伪造成功。
> 说明：`确认` 指用户需要看到的二次确认；`反馈` 指提交后 toast/行内结果。

| 操作 | 作用域 | 写入权威 | 是否需要确认 | 结果反馈 | 后端能力 |
|---|---|---|---|---|---|
| 创建项目 | 用户 | 用户 | 否 | Toast + 跳转/当前筛选提示 | `POST /projects` |
| 编辑项目资料 | 项目 | 用户 | 否 | Toast + 行内更新 | `PATCH /projects/{id}` |
| 调整项目截止日期 | 项目 | 用户 | 是（展示原/新日期） | Toast | `POST /projects/{id}/extend-deadline` |
| 暂停/恢复项目 | 项目 | 用户 | 恢复否，暂停是（影响范围） | Toast | `POST /projects/{id}/{action}` |
| 完成项目 | 项目 | 用户 | 是（说明历史保留） | Toast | `POST /projects/{id}/complete` |
| 归档项目 | 项目 | 用户 | 是（退出活跃列表，历史保留） | Toast | `POST /projects/{id}/archive` |
| 永久删除项目 | 项目 | 用户 | 是，输入项目名 | Toast + 离开页面 | `POST /projects/{id}/purge` |
| 创建/编辑目标 | 项目 | 用户 | 否 | Toast | `/projects/{id}/goals` |
| 创建/确认路线版本 | 项目 | 用户 | 确认路线是（旧版本废弃） | Toast | `/projects/{id}/roadmaps` |
| 阶段状态流转 | 项目 | 用户 | 否（展示动作含义） | 行内状态更新 | `.../stages/{id}/{action}` |
| 创建/编辑任务 | 项目 | 用户 | 否 | Toast | `/projects/{id}/tasks` |
| 任务依赖变更 | 项目 | 用户 | 否 | 行内更新 | `/projects/{id}/tasks/{id}/dependencies` |
| 将内容加入项目 | 项目内容 | 用户 | 否 | Toast | `POST /project-contents` |
| 调整项目内容状态/目标/优先级 | 项目内容 | 用户 | 否 | 行内更新 | `PATCH /project-contents/{id}` |
| 新增自评 | 项目内容 | 用户 | 否（只追加事件） | Toast + 历史新增 | `POST /mastery-assessments` |
| 系统评价 | 项目内容 | 规则引擎 | 否（不改变认定） | 行内结果 | `POST /mastery-assessments/system-evaluations` |
| 生成 AI 掌握度建议 | 项目内容 | AI/规则引擎 | 否（只生成草案） | 草案入收件箱 | `POST /mastery-assessments/ai-suggestions` |
| 确认评价建议 | 项目内容 | 用户确认 | 是（展示当前值/建议值/理由/影响） | Toast + 认定更新 | `POST /mastery-assessments/{id}/confirm` |
| 拒绝评价建议 | 项目内容 | 用户 | 否（可填理由） | Toast + 草案状态 | `POST /mastery-assessments/{id}/reject` |
| 手动变更当前认定 | 项目内容 | 用户确认 | 是（新增认定事件，不覆盖历史） | Toast + Timeline 新增 | 后端能力缺口（见 API-01） |
| 完成复习 | 复习项 | 用户 | 是（反馈表单确认） | Toast + 下次时间 | `POST /reviews/{id}/records` |
| 手动改期 | 复习项 | 用户 | 是（原时间→新时间） | Toast + 历史 | `POST /reviews/{id}/reschedule` |
| 接受重排建议 | 复习项 | 用户确认 | 是（逐条原/新时间与影响项目） | Toast + 改期事件 | `POST /reviews/{id}/accept-proposal` |
| 暂停/恢复/归档复习项 | 复习项 | 用户 | 归档需确认 | Toast | `/reviews/{id}/pause|resume|archive` |
| 新增复习项 | 项目内容 | 用户 | 否 | Toast | `POST /reviews` |
| 创建/修改复习策略 | 用户/项目 | 用户 | 高风险变更需确认 | Toast | `/review-policies` |
| 生成计划调整提案 | 项目/用户 | AI | 否（只生成提案） | 草案入收件箱 | `POST /ai/plans/propose` |
| 接受 AI 提案 | 项目/用户 | 用户确认 | 是（当前值/建议值/影响范围） | Toast + 业务变更 | `POST /proposals/{id}/accept` |
| 拒绝 AI 提案 | 项目/用户 | 用户 | 否 | Toast + 只读状态 | `POST /proposals/{id}/reject` |
| 生成路线草案 | 项目 | AI | 否（草稿） | 草稿路线展示 | `POST /ai/roadmaps/generate` |
| 确认 AI 路线 | 项目 | 用户确认 | 是（版本与阶段影响） | Toast + 路线生效 | 现有路线确认接口 + AI 草稿 |
| 生成 AI 题目 | 题库 | AI | 否（待审核） | 候选题目 | `POST /ai/questions/generate` |
| 审核题目 | 题库 | 用户 | 否 | 行内状态 | `POST /questions/{id}/review` |
| 创建学习记录 | 学习执行 | 用户 | 否 | 保存结果 + 后续选择 | `POST /learning-sessions` |
| 记录学习证据 | 学习记录 | 用户 | 否 | 行内新增 | `POST /evidence` |
| 删除证据 | 学习记录 | 用户 | 是（物理删除） | Toast | `DELETE /evidence/{id}` |
| 创建成果 | 项目 | 用户 | 否 | Toast | `POST /artifacts` |
| 删除成果/附件 | 项目 | 用户 | 是 | Toast | `DELETE /artifacts/...` |
| 保存掌握度规则 | 用户 | 用户 | 是（影响评价上限） | Toast | 后端能力缺口（见 API-02） |
| AI 服务配置 | 用户 | 用户 | 是（地址/密钥/保留策略） | Toast + 状态刷新 | 后端能力缺口（见 API-03） |
| 导出数据 | 用户 | 用户 | 是（展示导出范围） | 下载 | `GET /users/me/export` |
| 恢复备份 | 用户 | 用户 | 是（影响范围/覆盖策略） | Toast + 刷新 | 后端能力缺口（见 API-04） |
| 删除账号 | 用户 | 用户 | 是，输入确认文本 | 离开登录态 | `DELETE /users/me` |

## 禁止操作

- 前端不得直接修改 `current_level` / `recognized_level` 作为“编辑当前认定”。
- 前端不得将 AI 输出直接当系统评价展示。
- 前端不得在逾期时调用改期接口；只能展示建议，等待用户确认。
- 前端不得在 AI 离线时禁用任务、自评、复习、历史草案确认等手动能力。
- 前端不得用本地状态模拟后端成功；所有写入必须等待服务端响应。
- 前端不得批量跨项目改期而不展示项目分组与影响范围。
