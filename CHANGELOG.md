# Changelog

本项目遵循语义化版本。没有真实发布时只维护 `[Unreleased]`，不虚增版本号或日期。

## [Unreleased]

### Added

- 为 URL 构造、下载源解析、resolver 参数分支与 CLI 参数校验补充离线单元测试，并新增真实子进程 CLI 测试（[#1](https://github.com/Osynicite/osynic_downloader/issues/1)）。
- 新增 `.github/workflows/ci.yml`，覆盖 fmt、Clippy、测试与 Rust 1.85.0 MSRV；补齐 AGENTS、CONTRIBUTING、RELEASING、Issue 表单与 PR 模板（[#5](https://github.com/Osynicite/osynic_downloader/issues/5)、[#7](https://github.com/Osynicite/osynic_downloader/issues/7)）。
- `DownloadSourceType::from_name` 提供严格来源解析，`parse_beatmapset_id` 提供公开 ID 校验（[#3](https://github.com/Osynicite/osynic_downloader/issues/3)）。
- 新增 `CHANGELOG.md`，并把 `json/` 中的真实歌单替换为合成示例（[#7](https://github.com/Osynicite/osynic_downloader/issues/7)）。

### Changed

- CLI 的 `--source` 只接受 `SayoApi`、`OsuDirect`、`ChimuApi`；`--concurrency` 限制为 1–16，`--single` 在解析阶段校验 ID（[#4](https://github.com/Osynicite/osynic_downloader/issues/4)）。
- CLI 在全部下载任务进入终态后退出，失败任务返回非零退出码；交互式密码输入改用不回显的 `Password` 提示（[#4](https://github.com/Osynicite/osynic_downloader/issues/4)）。
- `DownloadSource::default()` 现在与 `sayo_api()` 完全一致（`support_range = true`），消除字段漂移（[#3](https://github.com/Osynicite/osynic_downloader/issues/3)）。
- `form_osu_direct_url` 与 `DownloadSource::osu_direct()` 共享同一 URL 模板常量；用户名会被百分号编码（[#2](https://github.com/Osynicite/osynic_downloader/issues/2)）。
- 发布工作流改用仍在维护的 Action，并增加 `workflow_dispatch`，构建使用 `--locked`（[#5](https://github.com/Osynicite/osynic_downloader/issues/5)）。
- README / README_EN 按组织文档规范重写，如实描述支持范围与限制（[#7](https://github.com/Osynicite/osynic_downloader/issues/7)）。

### Fixed

- 修复 `base_url` 校验允许 `{}` 与命名占位符混用、从而生成残留占位符 URL 的问题（[#2](https://github.com/Osynicite/osynic_downloader/issues/2)）。
- 修复 resolver 对未知下载源名称静默回退到 SayoApi 的问题；`Params` 与 `HashMap` 分支共享同一解析逻辑（[#3](https://github.com/Osynicite/osynic_downloader/issues/3)）。
- 修复 `examples/boardcast_mpsc.rs` 引用不存在的 `CliReporterBoardcastMpsc`、过期示例触发 Clippy 失败的问题（[#1](https://github.com/Osynicite/osynic_downloader/issues/1)）。
- 修复 CLI 下载完成后无限等待、`--concurrency 0` 挂起与并发值截断的问题（[#4](https://github.com/Osynicite/osynic_downloader/issues/4)）。

### Security

- 升级 `Cargo.lock` 中受 Dependabot 告警影响的传递依赖：`rustls` 0.23.46、`rustls-webpki` 0.103.17、`quinn-proto` 0.11.15、`rand` 0.9.3 / 0.10.1，并连同升级 `aws-lc-rs` / `aws-lc-sys`。`Default` 下载源不含任何凭据（[#6](https://github.com/Osynicite/osynic_downloader/issues/6)）。
- 交互式密码输入不再明文回显；含特殊字符的用户名不再能改变 OsuDirect 查询串结构（[#2](https://github.com/Osynicite/osynic_downloader/issues/2)、[#4](https://github.com/Osynicite/osynic_downloader/issues/4)）。

### Removed

- 删除双重编码、含本机路径与无证据结论的 `docs/` 调试报告、`TODO.md`、`test_report.ps1`（[#7](https://github.com/Osynicite/osynic_downloader/issues/7)）。
