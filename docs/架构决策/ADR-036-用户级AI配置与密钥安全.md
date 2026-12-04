# ADR-036 用户级 AI 配置与密钥安全

**状态：** 已批准并实现（2026-12-04）
**取代：** PRD §3.2 “个人 LLM API Key 属后续版本”、PRD §14.2 “首版仅管理员全局密钥”
**依据：** `docs/product/PRODUCT_BASELINE_V2.md` §2、M12-A 实现

## 决策

1. v1.0 支持每用户独立配置 AI 服务：provider / base_url / model / api_key。
2. 密钥由 Rust Backend 加密存储：
   - 算法 AES-256-GCM；
   - 主密钥来自 `ENCRYPTION_MASTER_KEY`，SHA-256 派生 32 字节；
   - 每条密文随机 nonce，存 `base64(nonce || ciphertext || tag)`；
   - 未配置主密钥时拒绝保存（fail-closed），不得降级为明文。
3. 数据库只存密文与末四位；API 只返回 `api_key_masked`（`••••••abcd`）。
4. 前端不得把密钥写入 `localStorage`；设置页只保存组件内存中的临时输入。
5. 调用模型时由 Rust 解密，并通过内部请求头 `X-LLM-Base-Url / X-LLM-Model / X-LLM-Api-Key` 传给 ai-service；ai-service 仅在本次请求使用，不落库、不写日志。
6. 用户配置优先；未配置时回退 ai-service 全局 `LLM_*` 配置，保证旧部署可用。
7. 连接测试由后端代理一次真实最小模型往返，错误信息脱敏。

## 后果

- 放宽原“密钥只在 Python 侧”约束；Rust 成为用户密钥的加密存储与调用权威。
- 明文仅在“解密 → 内部请求头”瞬间存在于 Rust 内存。
- 主密钥轮换会使旧密文失效，需要用户重新保存密钥；不得静默覆盖历史。

## 验证

`ai_config_flow.rs`（加密、脱敏、跨用户隔离、缺主密钥 503、连接测试）、`test_llm_test_and_override.py`、`ai-config-api.test.ts`。
