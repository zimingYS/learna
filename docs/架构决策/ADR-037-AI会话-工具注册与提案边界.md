# ADR-037 AI 会话、工具注册与提案边界

**状态：** 已批准并实现（2026-12-04）
**依据：** `docs/product/PRODUCT_BASELINE_V2.md` §3、M12-B/B2/C/D/E 实现
**关系：** 不取代 ADR-020 的安全原则；扩展其能力范围需另行提交 ADR-039

## 决策

1. **AI Conversation 与 AI Task 分离**：对话保存会话与消息；AI Task 表示一次分析/生成任务，本阶段不新增持久化表。
2. **对话持久化**：`ai_conversations` + `ai_messages`；删除会话级联消息；删除项目只解除关联。
3. **流式**：`POST /ai/conversations/{id}/messages/stream` 使用 SSE；工具轮非流式，最终文本按块推送。
4. **工具注册**：Rust `ai_chat/tools.rs` 维护工具定义、JSON Schema 与权限；Python 只做 function calling，不访问数据库。
5. **只读工具**：只执行 SELECT，强制 `owner_id`；覆盖项目、今日计划、任务、复习、掌握度、待办、知识内容、学习记录、成果档案。
6. **写操作**：工具只能生成 `change_proposals(pending)`；用户确认后由 Rust 领域服务执行；禁止 AI 直接写业务表或生成 SQL。
7. **提案与对话分离**：提案在“提案中心”审批与追踪；对话只负责交互与上下文。
8. **工具调用明细默认不持久化**；失败以 `{"error": ...}` tool 结果回传，模型不得编造。

## 未覆盖（需 ADR-039）

- 扩展提案类型：内容创建、掌握度修改、路线结构变更、批量接受。
- 高风险操作二次认证。
- AI Task 持久化与异步任务队列。

## 验证

`ai_chat_flow.rs`、`ai_tools_flow.rs`、`test_chat.py`、`test_chat_tools.py`、`ai-chat-api.test.ts`、SSE 前端解析测试。
