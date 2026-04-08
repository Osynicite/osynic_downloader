# osynic-downloader 使用指南

## 快速开始

### 安装/编译
```bash
cargo build --release
# 可执行文件位置: target/release/osynic-dl.exe
```

## 命令用法

### 1. 单个谱面下载（新功能）

最简单的用法：
```bash
osynic-dl -i 1449491
```

完整选项：
```bash
osynic-dl -i 1449491 -s SayoApi -o ./beatmaps -c 1
```

参数说明：
- `-i 1449491`: 谱面ID（必需）
- `-s SayoApi`: 下载源（可选，默认 SayoApi）
- `-o ./beatmaps`: 输出目录（可选，默认 beatmapsets）
- `-c 1`: 并发数（单个模式自动设为1，可覆盖）

**特点**：
- ✅ 默认单线程模式
- ✅ 不加其他参数也能工作
- ✅ 支持交互式参数提示

---

### 2. 批量下载（原有功能）

从JSON文件批量下载：
```bash
osynic-dl -b beatmapsets.json
```

带完整选项：
```bash
osynic-dl -b beatmapsets.json -s SayoApi -o ./downloads -c 4 -u username -p password
```

JSON文件格式：
```json
{
  "beatmapset_ids": ["1449491", "1538879", "1625177"]
}
```

参数说明：
- `-b <file>`: JSON文件路径
- `-s <source>`: 下载源
- `-o <dir>`: 输出目录
- `-c <num>`: 并发数（默认4）
- `-u <user>`: 用户名（某些源需要）
- `-p <pass>`: 密码（某些源需要）

---

### 3. Osynic 格式下载（原有功能）

```bash
osynic-dl -n osynic_songs.json -s SayoApi -o ./songs
```

JSON文件格式：
```json
[
  { "song_id": 1449491 },
  { "song_id": 1538879 }
]
```

---

## 可用的下载源

| 源名称      | 说明               | 认证           |
| ----------- | ------------------ | -------------- |
| `SayoApi`   | 默认源，综合下载源 | 无需           |
| `OsuDirect` | osu! 官方源        | 需要 osu! 账号 |
| `ChimuApi`  | Chimu.moe 源       | 无需           |

**注意**：OsuApiV2 暂不支持

---

## 交互式模式（自动提示）

当不指定源或输出目录时，程序会自动提示：

```bash
# 不指定 -s 时会提示选择源
osynic-dl -i 1449491

# 输出
# 📥 Select download source:
# ❯ SayoApi
#   OsuDirect
#   ChimuApi

# 📁 Output directory: [beatmapsets]
```

---

## 完整选项参考

```bash
osynic-dl --help
```

输出：
```
A fast osu beatmapsets downloader

Usage: osynic-dl.exe [OPTIONS]

Options:
  -b, --beatmapsets <BEATMAPSETS>    Path to JSON file with beatmapset IDs array
  -n, --osynic-songs <OSYNIC_SONGS>  Path to JSON file with osynic song details
  -i, --single <SINGLE>              Single beatmapset ID to download
  -s, --source <SOURCE>              Source to use for downloading
  -u, --username <USERNAME>          Username for source authentication
  -p, --password <PASSWORD>          Password for source authentication
  -o, --output <OUTPUT>              Output directory for downloads
  -c, --concurrency <CONCURRENCY>    Number of concurrent downloads
  -h, --help                         Print help
  -V, --version                      Print version
```

---

## 常见用例

### 用例 1: 快速下载单个谱面，使用默认设置
```bash
osynic-dl -i 1449491
# 输出: 🚀 Starting download | Source: SayoApi | Output: beatmapsets | Concurrency: 1
```

### 用例 2: 下载到自定义目录
```bash
osynic-dl -i 1449491 -o C:/Music/Beatmaps
```

### 用例 3: 使用指定源
```bash
osynic-dl -i 1449491 -s OsuDirect -u myusername -p mypassword
```

### 用例 4: 批量下载，多线程
```bash
osynic-dl -b maps_list.json -c 8 -o ./all_beatmaps
```

### 用例 5: 交互式选择（推荐）
```bash
osynic-dl -i 1449491
# 程序会自动询问:
# 下载源选择?
# 输出目录位置?
```

---

## 性能提示

### 并发数选择
- **单个下载** (`-i`): 默认 1 线程（推荐）
- **少量下载** (2-5个): `-c 2` 或 `-c 3`
- **中等批量** (10-50个): `-c 4` 或 `-c 6`
- **大批量** (100+个): `-c 8` 到 `-c 16`

**注意**：过高的并发数可能被服务器限制，建议不超过 16

### 网络优化
- 首次下载可能较慢（DNS 解析等）
- 使用相同源的连续下载会更快
- 如遇到超时，尝试降低并发数

---

## 故障排除

### 问题: "Invalid source"
**解决**: 源名称拼写错误，检查是否为 SayoApi/OsuDirect/ChimuApi

### 问题: "Either beatmapsets, osynic_songs, or single must be provided"
**解决**: 必须指定 `-b`, `-n`, 或 `-i` 其中之一

### 问题: 下载缓慢
**解决**:
1. 尝试减少并发数 (`-c 2`)
2. 检查网络连接
3. 尝试更换下载源

### 问题: 认证失败
**解决**: 确保 `-u` 和 `-p` 参数正确传入

---

## 开发信息

### 项目结构
```
osynic_downloader/
├── src/
│   ├── main.rs           - CLI 入口点
│   ├── lib.rs
│   ├── resolver.rs       - osu 谱面解析
│   ├── sources.rs        - 下载源定义
│   ├── url.rs
│   └── error.rs
├── Cargo.toml
└── README.md
```

### 主要依赖
- `tokio`: 异步运行时
- `clap`: 命令行参数解析
- `inquire`: 交互式 CLI 提示
- `vielpork`: 多线程下载器
- `serde`: JSON 序列化

### 构建特性
- `full` (默认): 包含 CLI 和库功能
- `cli`: 仅 CLI 功能
- `lib`: 仅库功能

---

**最后更新**: 2026-04-05
**版本**: 0.1.2
