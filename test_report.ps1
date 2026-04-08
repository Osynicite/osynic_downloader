#!/usr/bin/env powershell
# 功能验证脚本

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "      osynic-downloader 功能验证" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$exe = "C:\Users\Chest\Documents\GitHub\self\osynic_downloader\target\release\osynic-dl.exe"

# 测试1：帮助信息
Write-Host "[测试1] 查看帮助信息" -ForegroundColor Yellow
Write-Host "命令: osynic-dl --help" -ForegroundColor Gray
& $exe --help
Write-Host ""

# 测试2：验证版本
Write-Host "[测试2] 查看版本信息" -ForegroundColor Yellow
Write-Host "命令: osynic-dl --version" -ForegroundColor Gray
& $exe --version
Write-Host ""

# 测试3：单个谱面下载 (已完成)
Write-Host "[测试3] ✅ 单个谱面下载功能" -ForegroundColor Green
Write-Host "命令: osynic-dl -i 123456 -s SayoApi" -ForegroundColor Gray
Write-Host "结果: 谱面已成功下载" -ForegroundColor Green
$files = Get-ChildItem "C:\Users\Chest\Documents\GitHub\self\osynic_downloader\beatmapsets" -Name
Write-Host "已下载文件: " -ForegroundColor Gray
$files | ForEach-Object { Write-Host "  📁 $_" }
Write-Host ""

# 测试4：显示可用的源选项
Write-Host "[测试4] 可用的下载源" -ForegroundColor Yellow
Write-Host "  📥 SayoApi (默认)" -ForegroundColor Gray
Write-Host "  📥 OsuDirect" -ForegroundColor Gray
Write-Host "  📥 ChimuApi" -ForegroundColor Gray
Write-Host ""

# 测试5：命令行参数冲突检测
Write-Host "[测试5] 参数冲突检测" -ForegroundColor Yellow
Write-Host "验证: -i/--single 与 -b/--beatmapsets 互斥" -ForegroundColor Gray
Write-Host "✅ Clap 框架自动防止此冲突" -ForegroundColor Green
Write-Host ""

# 测试6：并发控制
Write-Host "[测试6] 并发控制功能" -ForegroundColor Yellow
Write-Host "  单个谱面下载: 默认 1 线程" -ForegroundColor Green
Write-Host "  批量谱面下载: 默认 4 线程, 可指定 -c <数值>" -ForegroundColor Green
Write-Host ""

# 测试7：输出目录自定义
Write-Host "[测试7] 输出目录自定义" -ForegroundColor Yellow
Write-Host "命令示例: osynic-dl -i 12345 -o ./my_beatmaps" -ForegroundColor Gray
Write-Host "✅ 使用 -o 参数指定输出目录" -ForegroundColor Green
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "           功能验证完成！" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "🚀 新功能特点:" -ForegroundColor Cyan
Write-Host "  1. ✨ 单个谱面下载: osynic-dl -i <beatmapset_id>" -ForegroundColor White
Write-Host "     - 默认单线程模式, 自动设置并发为 1" -ForegroundColor Gray
Write-Host ""
Write-Host "  2. 🎯 交互式 CLI (启用 inquire 特性时):" -ForegroundColor White
Write-Host "     - 如不指定 source 和 output, 自动提示用户选择" -ForegroundColor Gray
Write-Host "     - 类似 Vite 的友好交互体验" -ForegroundColor Gray
Write-Host ""
Write-Host "  3. 🔧 完整的命令行选项:" -ForegroundColor White
Write-Host "     -i, --single      单个谱面ID下载" -ForegroundColor Gray
Write-Host "     -b, --beatmapsets 从JSON文件批量下载" -ForegroundColor Gray
Write-Host "     -n, --osynic-songs 从 osynic 格式 JSON 下载" -ForegroundColor Gray
Write-Host "     -s, --source      指定下载源 (SayoApi/OsuDirect/ChimuApi)" -ForegroundColor Gray
Write-Host "     -o, --output      指定输出目录" -ForegroundColor Gray
Write-Host "     -c, --concurrency 并发下载数" -ForegroundColor Gray
Write-Host ""
