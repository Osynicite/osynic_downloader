# Osynic Downloader

[![CI](https://github.com/Osynicite/osynic_downloader/actions/workflows/ci.yml/badge.svg)](https://github.com/Osynicite/osynic_downloader/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/osynic_downloader)](https://crates.io/crates/osynic_downloader)
[![docs.rs](https://img.shields.io/docsrs/osynic_downloader)](https://docs.rs/osynic_downloader)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

English · [中文](README.md)

`osynic_downloader` is a Rust library that resolves osu! beatmapset download requests and ships the `osynic-dl` command-line tool. The download queue, concurrency and terminal progress display come from [vielpork](https://github.com/islatri/vielpork). This project is not an official osu! product and does not include osu! client features.

## Supported scope

| Capability | Rust library | `osynic-dl` | Notes |
| --- | --- | --- | --- |
| Resolve beatmapset IDs, `Params`, `HashMap` | Yes | Yes (`-i` / `-b` / `-n`) | IDs must be non-zero ASCII decimal `u32` |
| Sources SayoApi, ChimuApi | Yes | Yes | No login; URLs are constants in `src/sources.rs` |
| Source OsuDirect | Yes | Yes (requires `-u` / `-p`) | Username and MD5 password go into the query string |
| Source OsuApiV2 | Builds a Basic-auth request only | Not wired (`-s` rejects it) | Endpoint is unverified; do not rely on it |
| Batch JSON input | Caller builds the resources | Yes | `songs.json` only reads `song_id`; `no_video` is ignored |
| WebAssembly | No | Not applicable | No wasm binding or wasm32 gate |

Download endpoints, server-side rate limits and resume behaviour depend on third-party services and vielpork 0.1.3. The repository has no live network regression tests and makes no promise that every source stays available or that the tool is fully compatible with any osu! client.

## Installation

```bash
cargo install osynic_downloader --locked
```

For library use only the `lib` feature is needed:

```toml
[dependencies]
osynic_downloader = { version = "0.1.3", default-features = false, features = ["lib"] }
vielpork = "0.1.3"
```

Requires Rust 1.85.0 or newer (edition 2024). `Cargo.lock` is committed and CI verifies the build with `--locked`.

## Rust quick start

The following example builds a beatmapset download task and waits until the task reaches a terminal state. It is compiled but not run as a doctest (`no_run`); an actual download needs network access.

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

    // start() downloads in the background; poll task state until every task is terminal.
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

The repository examples access the network and are not part of CI:

```bash
cargo run --example boardcast_mpsc
```

## Command-line usage

```bash
osynic-dl -i 1000001 -s SayoApi -o ./beatmapsets -c 2
osynic-dl -b json/sets.json -o ./beatmapsets -c 4
osynic-dl -n json/songs.json -o ./beatmapsets
```

The shape of `json/sets.json`:

```json
{
  "beatmapset_ids": ["1000001", "1000002"]
}
```

The shape of `json/songs.json` (only `song_id` is required):

```json
[
  { "song_id": 1000001, "no_video": true }
]
```

| Option | Default | Description |
| --- | --- | --- |
| `-i, --single <ID>` | none | Download one beatmapset; conflicts with `-b` / `-n` |
| `-b, --beatmapsets <FILE>` | none | Native `beatmapset_ids` JSON |
| `-n, --osynic-songs <FILE>` | none | osynic songs JSON |
| `-s, --source <SOURCE>` | SayoApi | SayoApi, OsuDirect or ChimuApi |
| `-u, --username <USER>`, `-p, --password <PASS>` | none | OsuDirect credentials |
| `-o, --output <DIR>` | beatmapsets | Output directory |
| `-c, --concurrency <N>` | 1 for single, 4 for batch | Values 1–16 |
| `-h, --help`, `-V, --version` | not applicable | Help and version |

The IDs under `json/` only demonstrate the format; they are not guaranteed to map to real beatmapsets.

## Usage conventions

- `--concurrency` is validated during argument parsing and limited to 1–16; out-of-range values exit with a usage error instead of being truncated.
- `--source` is case-sensitive and accepts only SayoApi, OsuDirect and ChimuApi. OsuApiV2 exists in the library enum and configuration, but the CLI rejects it explicitly.
- The library parses source names strictly with `DownloadSourceType::from_name`. The legacy `From<&str>` still falls back to `Default` (SayoApi) for unknown names and is kept for compatibility only.
- OsuDirect percent-encodes the username into `u`; `h` is the lowercase hexadecimal MD5 of the password. `--password` is visible in process arguments, while interactive input is not echoed. Never paste credential-bearing URLs or tokens into an issue.
- A `base_url` template must contain either exactly one `{}` or exactly one each of `{beatmapset_id}`, `{username}` and `{hashed_password}`. Mixed or repeated placeholders are rejected.
- The CLI waits for background tasks to reach a terminal state and exits non-zero when any task failed. If no task is created during startup, it reports an error instead of hanging forever.

## Development

These commands match CI:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo +1.85.0 test --all-features --locked
```

- Contributing guide: [CONTRIBUTING.md](CONTRIBUTING.md)
- Coding agent guide: [AGENTS.md](AGENTS.md)
- Release process: [RELEASING.md](RELEASING.md)
- Changelog: [CHANGELOG.md](CHANGELOG.md)
- Rust API: [docs.rs/osynic_downloader](https://docs.rs/osynic_downloader)

## Credits and license

The downloader interfaces build on [vielpork](https://github.com/islatri/vielpork), released under the MIT License. osu! is a trademark of ppy Pty Ltd; this project is not affiliated with osu!.

This project is licensed under the [MIT License](LICENSE).
