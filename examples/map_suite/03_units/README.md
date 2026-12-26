# 03 · 有名单位的生命周期

同目录 lobby.json 关闭自动出生。地编地图用 Normal 起点 Player_1_Start 和 Player_2_Start。仅有 manifest 时 VM 可以创建具名单位，但缺少起点坐标，验证器会明确跳过初始坐标检查。

在独立 Viewer 中载入地编导出的 map.ir.json 和大厅，暂停后按帧检查。

- 第 1 帧 Scout 在 (500, 500)，Target 在 (1500, 500)。脚本按名字、ID 和 unit_table 回查目标，验证器比对具名索引与 ID 索引。
- 第 15 帧 Scout 瞬移到 (1100, 500)。第 30、45 帧脚本把 Target 血量设为 60、20。这些变化由脚本直接执行，不依赖寻路或武器模拟。
- 第 59 帧 Target 仍在，第 60 帧死亡并从两个索引消失。回退第 45 帧再走 15 帧，核对 Scout 和目标状态。

反测可在临时 IR 副本中将 Player_1_Start 的 x 改成 777，验证器应报告 Scout 坐标错误。

## 在 TS 仓库根目录复跑

```powershell
$c = Get-Content "$env:LOCALAPPDATA/RA3SuperWB/dev-tools.json" -Raw -Encoding UTF8 | ConvertFrom-Json
$t = Join-Path (Split-Path $c.editor) tools/ra3
$d = "examples/map_suite/03_units"
$o = "target/map_suite/03_units"
& "$t/ra3ts.exe" check "$d/main.ts"
& "$t/ra3ts.exe" build "$d/main.ts" "$o/build"
& "$t/ra3ts.exe" build "$d/main.ts" "$o/build" --check-build
python "$d/verify.py" --vm "$t/ra3vm.exe" --input "$o/build/manifest.json"
python "$d/verify.py" --vm "$t/ra3vm.exe" --input "$o/map.ir.json"
```

最后一条需要先在超级地编中导入最新清单并重新导出 MapIR。验证器自动读取自身目录下的大厅文件，失败返回非零退出码。
