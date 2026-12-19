# Contributing to Osynic Downloader

感谢你愿意改进这个项目。本文覆盖开发环境、质量门禁与提交要求；使用编码 Agent 时也请先读
[AGENTS.md](AGENTS.md)。

## 开发环境

- Rust 1.85.0 或更高版本（项目 MSRV 为 1.85.0，edition 2024）。
- 不需要 Node.js 或 WASM 工具链；本项目没有 WebAssembly 绑定。
- 下载示例需要网络，单元测试与 CLI 测试不需要。

```bash
git clone https://github.com/Osynicite/osynic_downloader.git
cd osynic_downloader
git switch -c fix/short-description
```

## 提交前检查

在仓库根目录执行，CI 使用同一组命令：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo +1.85.0 check --all-targets --all-features --locked
cargo +1.85.0 test --all-features --locked
```

只改文档时至少运行 `cargo test --doc --all-features --locked`，并确认相对链接与 YAML 可解析。

## 测试与夹具

- 新功能或 bug 修复必须带测试；优先在 `src/*.rs` 的 `#[cfg(test)]` 模块中构造最小合成样本。
- 不依赖真实数据库、网络、当前日期或游戏安装；`tests/cli.rs` 只验证参数解析和错误退出。
- 真实数据可能包含个人信息，**不要**把它作为 Issue 附件、测试夹具或提交内容。
- `json/sets.json` 与 `json/songs.json` 是合成示例，新增字段前先确认 CLI 的反序列化结构。
- URL/模板相关改动要覆盖特殊字符、空值、占位符缺失/重复/混用。

## 报告 Issue

使用仓库的 Issue 表单，尽量包含：版本/commit、环境、最小复现、预期与实际结果。
不要提供包含个人信息的原始数据、密码、token 或含凭据的下载 URL。

## Pull Request

- 一个 PR 聚焦一个主题，并在描述中写 `Fixes #<issue>` / `Closes #<issue>`。
- 说明行为变化、兼容性影响以及你执行过的验证命令。
- 保持公共 API 兼容；如必须破坏兼容，明确写在 PR 描述和 `CHANGELOG.md` 中。
- 等待 CI 的 `quality` 与 `msrv` 任务通过后再合并。

## 发布版本

见 [RELEASING.md](RELEASING.md)。普通 PR 不会发布；不要本地手动推送未经检查的 tag。

## 代码风格

- 运行 `cargo fmt`；保持 `clippy -D warnings` 通过，不加全局 allow。
- 面向不可信输入返回 `Error`，避免 panic 和未约束的大额预分配。
- 新增公开类型/函数应有简洁 rustdoc；注释解释原因。
- 不提交性能数字，除非附带可复现的基准方法和环境说明。

## License

提交贡献即表示你同意按仓库的 [MIT License](LICENSE) 授权你的贡献。
