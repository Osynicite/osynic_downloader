# 🔄 交互式 CLI 改进说明

## 问题分析

### 原问题
```
$ cargo run
# 程序输出:
> 📥 Select download source: SayoApi
> 📁 Output directory: beatmapsets
Error: "Either beatmapsets, osynic_songs, or single must be provided"
```

**问题根源**：当用户不指定任何下载模式参数（-i/-b/-n）时，程序不应该直接让用户选择"源"和"输出目录"，而应该首先让用户选择**操作模式**。

---

## 解决方案

### 改进的交互流程

#### 步骤 1: 检查是否指定了操作模式

```rust
// 检查是否提供了 -i, -b, 或 -n
let has_mode = args.single.is_some() 
            || args.beatmapsets.is_some() 
            || args.osynic_songs.is_some();
```

#### 步骤 2: 如果没有指定模式，显示欢迎菜单

```rust
if !has_mode {
    println!("\n🎉 Welcome to osynic-downloader!\n");
    
    // 显示操作模式选择菜单
    match prompt_operation_mode() {
        Ok("single") => {
            // 让用户输入谱面 ID
            let id = Text::new("🎯 Enter beatmapset ID:").prompt()?;
            args.single = Some(id);
        },
        Ok("batch") => {
            // 让用户输入 JSON 文件路径
            let path = Text::new("📂 Enter JSON file path:").prompt()?;
            args.beatmapsets = Some(PathBuf::from(path));
        },
        Ok("help") => {
            // 显示帮助并退出
            println!("\n🎉 osynic-downloader v0.1.3");
            // ... 显示帮助信息
            return Ok(());
        }
        Err(_) => return Err("User cancelled operation".into()),
    }
}
```

#### 步骤 3: 指定模式后，再交互式提示参数

```rust
let needs_param_input = args.source.is_none() || args.output.is_none();

// 只有在已指定操作模式的情况下，才提示源和输出
if needs_param_input && (is_single_mode || args.beatmapsets.is_some() || ...) {
    source = prompt_source(None)?;  // 选择源
    output = prompt_output(None)?;  // 选择输出目录
}
```

---

## 新的交互流程示意

### 场景：用户直接运行 `osynic-dl`（无参数）

```
$ osynic-dl

🎉 Welcome to osynic-downloader!

? What would you like to do? (Use arrow keys)
❯ 📥 Single beatmapset (-i)
  📦 Batch download (-b)
  📋 Show help

# 用户选择 "Single beatmapset" ↓

? Enter beatmapset ID: 1449491

# 用户输入谱面 ID ↓

? Select download source:
❯ SayoApi
  OsuDirect
  ChimuApi

# 用户选择源 ↓

? Output directory: [beatmapsets]

# 用户选择/确认输出目录 ↓

🚀 Starting download | Source: SayoApi | Output: beatmapsets | Concurrency: 1
Downloading 1 resources
...
```

### 场景：用户指定模式但其他参数缺失

```
$ osynic-dl -i 1449491

? Select download source:
❯ SayoApi
  OsuDirect
  ChimuApi

? Output directory: [beatmapsets]

🚀 Starting download...
```

### 场景：用户完全指定所有参数

```
$ osynic-dl -i 1449491 -s SayoApi -o ./beatmaps

🚀 Starting download | Source: SayoApi | Output: ./beatmaps | Concurrency: 1
...
```

---

## 代码修改详解

### 新增函数: `prompt_operation_mode()`

```rust
#[cfg(feature = "inquire")]
fn prompt_operation_mode() -> Result<String, Box<dyn std::error::Error>> {
    let options = vec![
        "📥 Single beatmapset (-i)",
        "📦 Batch download (-b)",
        "📋 Show help"
    ];
    let selected = Select::new("Welcome! What would you like to do?", options).prompt()?;
    
    // 返回对应的模式标识
    let mode = if selected.contains("single") || selected.contains("Single") {
        "single"
    } else if selected.contains("batch") || selected.contains("Batch") {
        "batch"
    } else {
        "help"
    };
    
    Ok(mode.to_string())
}
```

### 修改主函数的初始逻辑

**变化1**: 参数可变化
```rust
// 之前:
let args = CliArgs::parse();

// 现在:
let mut args = CliArgs::parse();  // 可变，以便更新参数
```

**变化2**: 检查操作模式
```rust
// 检查是否有任何模式指定
let has_mode = args.single.is_some() 
            || args.beatmapsets.is_some() 
            || args.osynic_songs.is_some();

// 如果没有，显示菜单
if !has_mode {
    // ... 交互式菜单
}
```

**变化3**: 改进交互判断
```rust
// 之前:
let needs_interactive = !is_single_mode 
                     && args.beatmapsets.is_none() 
                     && args.osynic_songs.is_none();

// 现在:
let needs_param_input = args.source.is_none() || args.output.is_none();

// 只在已指定操作模式时才提示参数
if needs_param_input && (is_single_mode || args.beatmapsets.is_some() || args.osynic_songs.is_some()) {
    // 提示源和输出
}
```

---

## 优势对比

### 之前 ❌
- **问题**: 直接让用户选源，导致混淆
- **结果**: 选完后报错找不到操作模式
- **用户体验**: 差，容易出错

### 之后 ✅
- **清晰**: 首先引导用户选择操作模式
- **逻辑**: 基于模式提示相应参数
- **友好**: 提供帮助选项和清晰的流程
- **无错**: 完成流程即可下载，无歧义

---

## 编译状态

```
✅ 编译成功
✅ 代码通过 Rust 检查
✅ 新增 prompt_operation_mode() 函数
✅ 改进主函数逻辑
✅ 保持向后兼容性
```

---

## 使用场景总结

| 场景           | 命令                                   | 行为                   |
| -------------- | -------------------------------------- | ---------------------- |
| 完全新手       | `osynic-dl`                            | 显示欢迎菜单，指导用户 |
| 知道要下什么   | `osynic-dl -i 123`                     | 提示源和输出目录       |
| 全参数指定     | `osynic-dl -i 123 -s SayoApi -o ./out` | 直接开始下载           |
| 查看帮助       | `osynic-dl --help`                     | 显示详细帮助           |
| 交互式菜单选择 | `osynic-dl` 然后选 "Show help"         | 显示友好的帮助菜单     |

---

**改进完成日期**: 2026-04-05
**改进状态**: ✅ 已实现
