# ADR-029: 统一 JSON 请求体错误信封

**状态：** 已落定（2026-12-02，横切收尾）
**影响范围：** 所有接收 JSON 请求体的 handler、前端错误展示、接口契约错误响应
**依据：** M01 模块设计 §7、§10 缺口 1；全局响应规范（失败时 `data` 为 null 且必须带 `request_id`）

## 背景

项目所有业务错误都已经通过 `ApiReply` 返回统一信封 `{code, message, data, request_id}`，但 axum 自带的 `Json<T>` 提取器在请求体不是合法 JSON、字段类型错误或缺少 Content-Type 时，会在进入 handler 之前直接返回纯文本响应。前端因此拿到与业务错误完全不同的结构，无法统一展示，也无法从响应中取得 `request_id` 排查问题。

## 决策

### D-161：新增 `shared::ApiJson<T>`，替换全部 handler 的 `Json<T>`

- `ApiJson<T>` 实现 `FromRequest`；
- 同时实现 `OptionalFromRequest`，保持 `Option<Json<T>>` 的「空请求体」语义（无 Content-Type 视为 None）；
- 拒绝路径在提取器内部解析为 `Response`，直接返回统一信封；
- `request_id` 从请求 extensions 读取（由最外层 `request_id_middleware` 注入），保证解析失败也能追踪。

### D-162：状态码口径

| 场景 | HTTP | code |
|---|---|---|
| JSON 语法错误 | 422 | `VALIDATION_ERROR` |
| 字段类型 / 结构不符 | 422 | `VALIDATION_ERROR` |
| 缺少 `Content-Type: application/json` | 415 | `VALIDATION_ERROR` |
| 请求体读取失败等其它情况 | 400 | `VALIDATION_ERROR` |

选择 422 而不是 400：项目已把所有可修复的入参问题统一映射为 422，语法错误与字段错误对调用方而言都是「请求体不符合契约」，分开状态码只会让前端多一个分支。

### D-163：不改变业务校验与 `AppError` 映射

`ApiJson` 只处理提取阶段的拒绝；进入 handler 后的字段语义校验、归属校验、状态冲突仍由现有 `AppError` 映射，行为不变。

## 后果

- 所有 handler 的 JSON 解析失败都返回 `{code, message, data: null, request_id}`；
- 前端 `request()` 的 `ApiError` 路径可以统一处理；
- 新增 `tests/json_envelope_flow.rs` 覆盖语法错误、字段类型错误、缺少 Content-Type 与可选请求体；
- 新 handler 必须使用 `ApiJson` 而不是 `axum::Json`，代码审查时检查。
