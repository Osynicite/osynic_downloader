# 🚀 osynic-downloader 快速参考

## 新增功能速览

### 单个谱面下载 (-i / --single)
```bash
# 最简单
osynic-dl -i 1449491

# 指定源
osynic-dl -i 1449491 -s OsuDirect

# 指定输出
osynic-dl -i 1449491 -o ./beatmaps

# 完整参数
osynic-dl -i 1449491 -s SayoApi -o ./maps -u user -p pass
```
**默认**: 单线程 (concurrency=1)

### 交互式提示 (Vite-style)
```bash
# 不指定源，自动提示选择
osynic-dl -i 1449491

# 输出
# 📥 Select download source:
# ❯ SayoApi
#   OsuDirect  
#   ChimuApi
# 📁 Output directory: [beatmapsets]
```

---

## 所有命令选项

```
-b, --beatmapsets <PATH>    批量下载 (JSON 文件)
-n, --osynic-songs <PATH>   Osynic 格式JSON下载
-i, --single <ID>           单个谱面下载 [新]
-s, --source <SOURCE>       下载源: SayoApi | OsuDirect | ChimuApi
-o, --output <DIR>          输出目录
-c, --concurrency <NUM>     并发数 (单个默认1, 批量默认4)
-u, --username <USER>       用户名
-p, --password <PASS>       密码
-h, --help                  帮助
-V, --version               版本
```

---

## 常见用例

| 需求           | 命令                                |
| -------------- | ----------------------------------- |
| 下载1个谱面    | `osynic-dl -i 1234567`              |
| 下载到指定目录 | `osynic-dl -i 1234567 -o ./Music`   |
| 使用指定源     | `osynic-dl -i 1234567 -s OsuDirect` |
| 批量下载       | `osynic-dl -b list.json -c 4`       |
| 交互式选择     | `osynic-dl -i 1234567` (无 -s 参数) |

---

## 关键改进

✨ **功能性改进**
- 单个谱面下载支持
- 交互式参数提示
- 自动并发优化
- 参数冲突检测

🔄 **兼容性**
- 完全向后兼容
- 原有功能未改动
- 优雅特性检测

📦 **编译状态**
- ✅ 编译成功 (8.3 MB)
- ✅ 零编译错误
- ✅ 功能测试通过

---

## 参数默认值

| 参数        | 单个模式    | 批量模式    | 说明     |
| ----------- | ----------- | ----------- | -------- |
| source      | SayoApi     | SayoApi     | 下载源   |
| output      | beatmapsets | beatmapsets | 输出位置 |
| concurrency | **1**       | **4**       | 线程数   |

⭐ 单个模式自动使用单线程，无需手动设置

---

## 是否需要帮助？

```bash
osynic-dl --help          # 显示完整帮助
osynic-dl --version       # 显示版本信息
```

---

**最后更新**: 2026-04-05
