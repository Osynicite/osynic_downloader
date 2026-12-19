# Osynic Downloader

[![CI](https://github.com/Osynicite/osynic_downloader/actions/workflows/ci.yml/badge.svg)](https://github.com/Osynicite/osynic_downloader/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/osynic_downloader)](https://crates.io/crates/osynic_downloader)
[![docs.rs](https://img.shields.io/docsrs/osynic_downloader)](https://docs.rs/osynic_downloader)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

[English](README_EN.md) · 中文

`osynic_downloader` 是一个用于解析 osu! 谱面集下载请求的 Rust 库，并提供命令行工具 `osynic-dl`。下载队列、并发与终端进度显示由 [vielpork](https://github.com/islatri/vielpork) 提供。本项目不是 osu! 官方产品，也不包含 osu! 客户端功能。

## 支持范围

| 能力 | Rust 库 | `osynic-dl` | 说明 |
| --- | --- | --- | --- |
| 解析 beatmapset ID、`Params`、`HashMap` | 支持 | 支持（`-i` / `-b` / `-n`） | ID 必须是非零的纯 ASCII 数字 `u32` |
| 下载源 SayoApi、ChimuApi | 支持 | 支持 | 无需登录；地址来自 `src/sources.rs` 的配置常量 |
| 下载源 OsuDirect | 支持 | 支持（需要 `-u` / `-p`） | 用户名与密码 MD5 进入查询串 |
| 下载源 OsuApiV2 | 仅构造 Basic 认证请求 | 未接通（`-s` 会拒绝） | 该端点未验证，不建议依赖 |
| 批量 JSON 输入 | 由调用方构造资源 | 支持 | `songs.json` 只读取 `song_id`，`no_video` 被忽略 |
| WebAssembly | 不支持 | 不适用 | 没有 wasm 绑定或 wasm32 门禁 |

下载端点、服务端限速以及断点续传的实际行为取决于第三方服务和 vielpork 0.1.3；仓库没有联网回归测试，不承诺所有下载源长期可用或与某个 osu! 客户端完全兼容。

## 安装

```bash
cargo install osynic_downloader --locked
```

作为库依赖使用时，只需要 `lib` feature：

```toml
[dependencies]
osynic_downloader = { version = "0.1.3", default-features = false, features = ["lib"] }
vielpork = "0.1.3"
```

要求 Rust 1.85.0 及以上（edition 2024），`Cargo.lock` 随仓库提交，CI 使用 `--locked` 验证。

## Rust 快速开始

下面的例子构造一个谱面集下载任务并等待任务进入终态；它只编译、不运行（`no_run`）。实际下载需要网络。

```rust,no_run
use osynic_downloader::resolver::OsuBeatmapsetResolver;
use std::time::Duration;
use vielpork::base::enums::{DownloadResource, TaskState};
use vielpork::base::structs::DownloadOptions;
use vielpork::downloader::Downloader;
use vielpork::error::Result;
use vielpork::reporters::tui::TuiReporter;

#[tokio::main]
async fn main() -> Result<()> {
    let options = DownloadOptions::default()
        .with_save_path("beatmapsets")
        .with_concurrency(2);
    let downloader = Downloader::new(
        options,
        Box::new(OsuBeatmapsetResolver::new()),
        Box::new(TuiReporter::new()),
    );

    downloader
        .start(vec![DownloadResource::Params(vec![
            "1000001".to_string(),
            "SayoApi".to_string(),
        ])])
        .await?;

    // start() 在后台执行下载；这里轮询任务状态直到全部进入终态。
    loop {
        let tasks = downloader.get_tasks().await;
        let mut running = tasks.is_empty();
        for task in &tasks {
            let state = *task.state.read().await;
            if !matches!(
                state,
                TaskState::Completed | TaskState::Failed | TaskState::Canceled
            ) {
                running = true;
            }
        }
        if !running {
            break;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    Ok(())
}
```

仓库中的示例会访问网络，不纳入 CI：

```bash
cargo run --example boardcast_mpsc
```

## 命令行使用

```bash
osynic-dl -i 1000001 -s SayoApi -o ./beatmapsets -c 2
osynic-dl -b json/sets.json -o ./beatmapsets -c 4
osynic-dl -n json/songs.json -o ./beatmapsets
```

`json/sets.json` 的格式：

```json
{
  "beatmapset_ids": ["1000001", "1000002"]
}
```

`json/songs.json` 的格式（只需 `song_id`）：

```json
[
  { "song_id": 1000001, "no_video": true }
]
```

| 参数 | 默认值 | 说明 |
| --- | --- | --- |
| `-i, --single <ID>` | 无 | 下载单个谱面集；与 `-b` / `-n` 互斥 |
| `-b, --beatmapsets <FILE>` | 无 | 原生 `beatmapset_ids` JSON |
| `-n, --osynic-songs <FILE>` | 无 | osynic songs JSON |
| `-s, --source <SOURCE>` | SayoApi | SayoApi、OsuDirect、ChimuApi |
| `-u, --username <USER>`、`-p, --password <PASS>` | 无 | OsuDirect 凭据 |
| `-o, --output <DIR>` | beatmapsets | 输出目录 |
| `-c, --concurrency <N>` | 单条 1，批量 4 | 取值 1–16 |
| `-h, --help`、`-V, --version` | 不适用 | 帮助与版本 |

`json/` 中的 ID 仅用于演示格式，不保证对应真实谱面。

## 使用约定

- `--concurrency` 在参数解析阶段限制为 1–16；越界值以用法错误退出，不再发生整数截断。
- `--source` 大小写敏感，只接受 SayoApi、OsuDirect、ChimuApi。OsuApiV2 只存在于库的枚举与配置中，CLI 会明确拒绝。
- 库层用 `DownloadSourceType::from_name` 严格解析来源；旧的 `From<&str>` 对未知值仍回退到 `Default`（SayoApi），仅为兼容保留。
- OsuDirect 用户名在做查询串编码后填入 `u`，`h` 是小写十六进制 MD5 密码。`--password` 会出现在进程参数中；交互式输入不回显。不要把含凭据的 URL 或 token 贴到 Issue。
- `base_url` 模板只能恰好有一个 `{}`，或恰好各有一个 `{beatmapset_id}`、`{username}`、`{hashed_password}`；混用或重复占位符会被拒绝。
- CLI 等待后台任务进入终态后退出，有任务失败时返回非零退出码；如果启动阶段没有创建任何任务，则报错而不是无限挂起。

## 开发

以下命令与 CI 一致：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo +1.85.0 test --all-features --locked
```

- 贡献流程：[CONTRIBUTING.md](CONTRIBUTING.md)
- 编码 Agent 指引：[AGENTS.md](AGENTS.md)
- 发布流程：[RELEASING.md](RELEASING.md)
- 变更记录：[CHANGELOG.md](CHANGELOG.md)
- Rust API：[docs.rs/osynic_downloader](https://docs.rs/osynic_downloader)

## 致谢与许可

下载器接口基于 [vielpork](https://github.com/islatri/vielpork)，上游以 MIT License 发布；osu! 是 ppy Pty Ltd 的商标，本项目与 osu! 官方无关。

本项目以 [MIT License](LICENSE) 开源。
