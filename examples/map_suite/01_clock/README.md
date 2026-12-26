# 01 · 周期收入

main.ts 和 income.ts 都导入 clock.ts。共享模块初始化时只给玩家二加一次 17，每帧先递增计数，入口断言计数等于 GetFrame()，每满 15 帧给玩家一加 100。

| 帧 | 玩家一 | 玩家二 |
|---|---:|---:|
| 0–14 | 500 | 10017 |
| 15–29 | 600 | 10017 |
| 30–44 | 700 | 10017 |
| 45–59 | 800 | 10017 |
| 60–61 | 900 | 10017 |

无需点击。验证器逐帧核对两人余额，并用 VM 同目录的 ra3ts.exe 在临时目录独立构建 negative/bad.ts。该文件故意把字符串赋给数字，要求 E203 定位第 1 行第 23 列且不产生清单。地图入口不导入它。

## 构建与复测

在 TS 仓库根目录用 PowerShell 执行。验证器自动读取本图的 lobby.json。两个真人槽各有 10000 初始资金，不自动出生，均在第 75 帧前结束验证。

```powershell
$config = Get-Content "$env:LOCALAPPDATA/RA3SuperWB/dev-tools.json" -Raw -Encoding UTF8 | ConvertFrom-Json
$tools = Join-Path (Split-Path $config.editor) tools/ra3
$src = "examples/map_suite/01_clock"
$out = "target/map_suite/01_clock"
& "$tools/ra3ts.exe" check "$src/main.ts"
if ($LASTEXITCODE) { throw "check failed" }
& "$tools/ra3ts.exe" build "$src/main.ts" "$out/build"
if ($LASTEXITCODE) { throw "build failed" }
python "$src/verify.py" --vm "$tools/ra3vm.exe" --input "$out/build/manifest.json"
if ($LASTEXITCODE) { throw "manifest verification failed" }
# 超级地编导入当前构建并导出 IR 后再执行
python "$src/verify.py" --vm "$tools/ra3vm.exe" --input "$out/map.ir.json"
```

验证器检查清单文件和入口顺序，运行正例，再把第 1 帧玩家一资金故意写成 -1，要求 VM 以退出码 1 报告对应路径的 VM_ASSERT。独立 Viewer 手动观察时使用同一大厅配置。
