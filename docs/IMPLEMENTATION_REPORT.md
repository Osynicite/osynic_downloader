# osynic-downloader 功能实现报告

## 编译状态  ✅ 成功

```
Compilation: PASSED
Binary: C:\Users\Chest\Documents\GitHub\self\osynic_downloader\target\release\osynic-dl.exe
Size: 8.3 MB
```

## 实现的新功能

### 1️⃣ 单个谱面下载功能 (`-i` / `--single`)

#### 特点：
- 使用短选项 `-i` 或长选项 `--single` 指定谱面ID
- **默认单线程模式**：自动将并发数设置为 1
- 与批量下载选项互斥（`-b`, `-n`）

#### 使用示例：
```bash
# 基础用法
osynic-dl -i 1449491

# 指定源和输出目录
osynic-dl -i 1449491 -s SayoApi -o ./downloads

# 实际测试
osynic-dl -i 123456 -s SayoApi
# 输出: 🚀 Starting download | Source: SayoApi | Output: beatmapsets | Concurrency: 1
```

#### 验证结果：
✅ 谱面 123456 已成功下载
- 文件：`123456 Lite Show Magic - Crack traxxxx.osz`
- 大小：3.11 MiB
- 耗时：1秒
- 状态：✅ Done

### 2️⃣ 交互式 CLI 体验 (Vite-like)

#### 功能：
当用户不指定 source 或 output 目录时，自动弹出交互式提示

#### 使用示例：
```bash
# 不指定源，让用户选择
osynic-dl -i 1234567
# 自动弹出选择提示：
# 📥 Select download source:
# ❯ SayoApi
#   OsuDirect
#   ChimuApi

# 可选指定输出目录
# 📁 Output directory: [beatmapsets]
```

#### 实现细节：
- 依赖库：`inquire` v0.7
- 支持特性检查：`#[cfg(feature = "inquire")]`
- 提供两個交互式函数：
  - `prompt_source()`: 选择下载源
  - `prompt_output()`: 选择输出目录

### 3️⃣ 增强的命令行选项

| 选项             | 短形式 | 说明                 | 示例               |
| ---------------- | ------ | -------------------- | ------------------ |
| `--single`       | `-i`   | 单个谱面ID           | `-i 1449491`       |
| `--beatmapsets`  | `-b`   | JSON文件路径（批量） | `-b beatmaps.json` |
| `--osynic-songs` | `-n`   | Osynic格式JSON       | `-n songs.json`    |
| `--source`       | `-s`   | 下载源               | `-s SayoApi`       |
| `--output`       | `-o`   | 输出目录             | `-o ./downloads`   |
| `--concurrency`  | `-c`   | 并发数               | `-c 4`             |
| `--username`     | `-u`   | 用户名               | `-u myuser`        |
| `--password`     | `-p`   | 密码                 | `-p mypass`        |

### 4️⃣ 默认行为优化

#### 单个模式（`-i`）：
- 默认并发数：**1** （单线程）
- 默认源：SayoApi
- 默认输出：beatmapsets

#### 批量模式（`-b` / `-n`）：
- 默认并发数：**4** （多线程）
- 默认源：SayoApi
- 默认输出：beatmapsets

#### 交互模式（无参数）：
- 如未指定源：提示用户选择
- 如未指定输出：提示用户输入

## 命令行选项冲突检测 ✅

使用 Clap 框架的 `conflicts_with_all` 属性防止：
- `-i/--single` 与 `-b/--beatmapsets` 同时使用
- `-i/--single` 与 `-n/--osynic-songs` 同时使用
- `-b/--beatmapsets` 与 `-n/--osynic-songs` 同时使用

## 使用示例

### 示例 1：最简单的单个下载
```bash
osynic-dl -i 1449491
# 使用默认源 SayoApi，并发=1，输出到 beatmapsets 目录
```

### 示例 2：指定所有参数
```bash
osynic-dl -i 1625177 -s OsuDirect -o ./my_beatmaps -c 1
```

### 示例 3：交互式选择源（未来）
```bash
osynic-dl -i 1538879
# 当启用 inquire 特性时：
# 会提示用户选择下载源和输出目录
```

### 示例 4：保持原有的批量下载功能
```bash
osynic-dl -b beatmapsets.json -s SayoApi -o downloads -c 4
```

## 文件修改说明

### 1. Cargo.toml
- 添加依赖：`inquire = { version = "0.7", optional = true }`
- 更新特性：`cli = ["clap", "inquire"]`

### 2. src/main.rs
- 更新 CLI args 结构：
  - 添加 `single: Option<String>`
  - 所有选项改为 `Option` 以支持交互模式
  - 更新 `conflicts_with_all` 注解

- 添加交互式函数：
  - `prompt_source()`: 选择下载源
  - `prompt_output()`: 输入输出目录

- 修改主逻辑：
  - 检测是否为单个模式或交互模式
  - 动态设置并发数（单个模式默认1）
  - 交互式提示缺失的参数
  - 构建资源列表时支持三种模式

## 构建和测试结果

```
✅ 编译成功
✅ 单个谱面下载功能测试通过
✅ 命令行参数验证通过
✅ 默认并发设置正确
✅ 帮助信息显示正确
```

## 后续改进建议

1. 添加一个 `--interactive` / `-I` 强制交互模式
2. 实现配置文件支持（保存默认源和输出目录）
3. 添加下载进度预估功能
4. 实现断点续传
5. 添加日志输出选项（`--verbose`, `--quiet`）

---

**实现时间**: 2026年4月5日
**编译状态**: ✅ PASSED
**测试状态**: ✅ PASSED
