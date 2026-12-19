# Releasing

本仓库通过 `.github/workflows/release.yml` 构建并发布 GitHub Release 二进制，不自动发布 crates.io 包，也不存在 npm 包。

## 发布前

1. 确认 `master` 上最新 CI（`quality` 与 `msrv`）为绿色，工作区干净且与 `origin/master` 同步。
2. 手动更新 `Cargo.toml` 的 `version`，运行 `cargo check` 让 `Cargo.lock` 同步，并新增带日期的 `CHANGELOG.md` 版本段落。
3. 提交版本变更并合并到 `master`。

## 打 tag 与触发

```bash
git switch master
git pull --ff-only origin master
git tag -a vX.Y.Z -m "vX.Y.Z"
git push origin vX.Y.Z
```

- 推送 `v*` tag 会触发 Release 工作流，构建 Linux musl、Windows MSVC 与 macOS x86_64 三个目标并创建 GitHub Release。
- 也可以在 GitHub Actions 页面手动 `workflow_dispatch` 触发同一工作流；它使用当前所选 ref 的代码，不会修改版本号。
- 若构建失败，修复后删除并重新创建尚未发布的 tag；已经生成 GitHub Release 的 tag 不要静默移动。
- 这是仓库现有的手工发布流程，不存在审批 Environment 或 OIDC 发布配置；不要据此宣称 npm/crates.io 已发布。
