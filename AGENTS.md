# AGENTS.md

本文件面向在该仓库中工作的编码 Agent 和自动维护工具。开始修改前先读完本文件；
面向人的贡献流程见 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 项目概览

- `src/lib.rs`：库入口，同时把 `README_EN.md` 作为 crate 文档引入。
- `src/url.rs`：`base_url` 模板校验、查询参数编码与 URL 构造。
- `src/sources.rs`：下载源枚举、`DownloadSourceType::from_name` 与各下载源配置常量。
- `src/resolver.rs`：`OsuBeatmapsetResolver`（实现 vielpork 的 `ResourceResolver`）与 beatmapset ID 解析。
- `src/cli.rs`：仅在 `cli` feature 下编译的 CLI 参数、校验函数与交互提示。
- `src/main.rs`：`osynic-dl` 入口，读取 JSON、构造资源并等待下载任务结束。
- `src/error.rs`：库错误类型。
- `examples/`：基于 vielpork 0.1.3 的联网示例，`--all-targets` 必须能编译。
- `tests/cli.rs`：真实子进程 CLI 测试（只覆盖参数解析与错误退出，不访问网络）。
- `json/`：最小合成输入示例，用于格式演示与单元测试夹具。
- `.github/workflows/ci.yml`、`release.yml`：质量门禁与 tag 发布。

## 必须遵守的不变量

1. `base_url` 模板只允许两种形态：恰好一个 `{}`（匿名），或 `{beatmapset_id}`、`{username}`、`{hashed_password}` 各一次（登录）。不得放宽为混合/重复占位符。
2. 用户名必须是查询参数值：用 `percent-encoding` 编码，不得直接字符串替换。不要打印或提交含密码、哈希或 token 的 URL。
3. 下载源名称用 `DownloadSourceType::from_name` 严格解析；`From<&str>` 的宽容回退仅为兼容保留，新代码不要使用。`Default` 必须与 `sayo_api()` 相同。
4. beatmapset ID 只接受非零、纯 ASCII 数字的 `u32`；公开入口不得因坏输入 panic。
5. CLI 并发限制为 1–16，由 `parse_concurrency` 统一校验；不要用 `as u32` 绕过校验。
6. `README_EN.md` 通过 `#![doc = include_str!("../README_EN.md")]` 成为 crate 文档，其中 Rust 示例必须是可编译的 `rust,no_run` doctest。
7. 测试使用合成数据、离线可复现；禁止提交真实歌单、`.env`、下载产物、`target/`、`fetch/`、`beatmapsets/`。

## 常用命令

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo +1.85.0 test --all-features --locked
```

- MSRV 为 1.85.0（edition 2024）。不要使用 1.85 不支持的语法（例如 let-chains）。
- 仓库提交 `Cargo.lock`；依赖变更用 `cargo update -p <crate> --precise <version>` 或 Cargo 自身维护，不手改锁文件，不随意升级无关依赖。
- 没有 WASM 绑定，不需要 wasm32 job。
- CI 还运行 `cargo +1.85.0 check --all-targets --all-features --locked`。

## 测试策略

- `src/url.rs`、`src/sources.rs`、`src/resolver.rs`、`src/cli.rs` 的单元测试覆盖 URL 编码、模板边界、来源解析、非法 ID、缺失凭据与参数冲突。
- `tests/cli.rs` 用 `CARGO_BIN_EXE_osynic-dl` 运行子进程，断言退出码 2 与错误文本，不触发下载。
- 修改 bug 先写能失败的测试再修实现。真实下载端点没有离线替代品时，不要为了让测试“绿”而联网，明确记录未覆盖部分。
- `json/sets.json` 与 `json/songs.json` 是合成夹具；不得换回真实用户数据。

## 工作方式

- 先检查 `git status`；不要覆盖用户未提交的改动；只 stage 本任务文件。
- 一个逻辑改动一个提交；提交与 PR 引用关联 Issue（`Refs: #N` / `Fixes #N`）。
- 提交前运行 `git diff --check`、完整质量命令并审阅 diff。
- 文档以实际 API 与可复现命令为准；不写没有基准的性能/兼容性结论，不新增装饰性 emoji。
- 发布只通过 `.github/workflows/release.yml` 的 tag/手动触发，见 [RELEASING.md](RELEASING.md)；普通 PR 不发布。
