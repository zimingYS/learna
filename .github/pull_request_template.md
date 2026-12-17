## 变更内容

<!-- 简要说明这个 PR 做了什么，以及为什么需要它。 -->

## 变更类型

- [ ] 功能（feature）
- [ ] 修复（bugfix）
- [ ] 重构 / 质量改进（refactor / quality）
- [ ] 文档（docs）
- [ ] CI / 构建 / 依赖（ci / build / deps）

## 关联 Issue

Closes #

## 验证方式

<!-- 列出实际执行过的命令或手动步骤，不要只写“已测试”。 -->

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets --locked -- -D warnings`
- [ ] `cargo test --workspace --locked`
- [ ] `cd apps/web && npm ci && npm run build`
- [ ] 涉及 API 时已运行 `npm run openapi:types` 并提交生成结果
- [ ] 涉及部署或依赖时已运行 `docker compose config --quiet` / 冒烟测试

## 影响与风险

<!-- 数据迁移、兼容性、性能、安全或回滚方式的说明。如无，请写“无”。 -->

## 检查清单

- [ ] 已更新相关文档
- [ ] 未提交密钥、`.env`、本地数据或临时文件
- [ ] 变更范围聚焦，并保持模块边界清晰
