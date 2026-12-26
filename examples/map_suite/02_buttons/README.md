# 02 · 双人领取与胜利

顶部第 1 格为矿车。原版 Portrait_SovietHarvester_big 来自 WBStatic_12.big 的 PackedImagesPortraits_029，裁切位置 (104,157)，尺寸 101×76。直接运行 Viewer 未传图标目录时可能显示数字。EventSys 接管 TOP_BUTTON_CLICK 和 DIALOG_CHOICE_CLICK。领取增加 250，并弹出选择框 8。只有本地玩家一选第 1 项才执行 VICTORY。

以下为 VM 的输入帧，观察帧末状态。手动复现时暂停并逐帧推进，分别操作两个玩家视角。若界面无法同帧连点或点击禁用按钮，由验证器注入这些输入。

| 帧 | 输入 | 预期 |
|---|---|---|
| 0 | 无 | 两人各 10000，按钮可用 |
| 1 | 玩家一连点两次 | 只领取一次，10250，按钮禁用 |
| 2 | 玩家一选继续（2） | 关闭对话，继续运行 |
| 3 | 玩家二点击 | 玩家二 10250，独立进入冷却 |
| 4 | 玩家二选确认（1） | 关闭对话，无胜利 |
| 15 | 玩家一点击 | 输入时仍禁用，帧末重新可用 |
| 16 | 玩家一点击 | 玩家一 10500，保留对话 |
| 17 | 玩家二点击 | 无奖励，帧末重新可用 |
| 18 | 玩家二点击 | 玩家二 10500 |
| 19 | 玩家一选确认（1） | gameOver 为 VICTORY，玩家一胜利 |

输入先于周期脚本，故领取后第 14 帧末启用，间隔满 15 帧即可再次领取。验证器逐帧检查余额和可用状态，并检查贴图键、对话开关和终局。

## 构建与复测

在 TS 仓库根目录用 PowerShell 执行。验证器自动读取本图的 lobby.json。两个真人槽各有 10000 初始资金，不自动出生，均在第 75 帧前结束验证。

```powershell
$config = Get-Content "$env:LOCALAPPDATA/RA3SuperWB/dev-tools.json" -Raw -Encoding UTF8 | ConvertFrom-Json
$tools = Join-Path (Split-Path $config.editor) tools/ra3
$src = "examples/map_suite/02_buttons"
$out = "target/map_suite/02_buttons"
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
