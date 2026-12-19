## 摘要

<!-- 这个 PR 解决了什么问题？有哪些关键实现选择？ -->

## 关联 Issue

<!-- 使用 Fixes #123 / Closes #123 让合并后自动关闭。 -->

Fixes #

## 改动类型

- [ ] Bug 修复
- [ ] 新功能
- [ ] 测试或开发基础设施
- [ ] 文档 / Agent 适配
- [ ] 依赖或构建更新

## 验证

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets --all-features --locked -- -D warnings`
- [ ] `cargo test --all-features --locked`
- [ ] `cargo +1.85.0 check --all-targets --all-features --locked`
- [ ] `cargo +1.85.0 test --all-features --locked`

补充验证或无法运行的项目：

## 兼容性与文档

- [ ] 已说明公共 API、CLI、下载源行为或 MSRV 兼容性的影响
- [ ] 已同步相关 README / rustdoc / `CHANGELOG.md`
- [ ] 没有提交真实歌单、`.env`、token、下载产物或其他生成物 / 私人数据
