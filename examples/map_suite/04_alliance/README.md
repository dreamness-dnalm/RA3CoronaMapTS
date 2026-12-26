# 04 · 八人联盟与终局回放

使用同目录 lobby.json，八名人类玩家按奇偶分盟。地图需要八个 Normal 起点和提供 startingBuilding 的 playableFactions，偶数方不能有其他保命单位或建筑。仅有 manifest 时 VM 生成基地车，验证器检查全部玩家关系、独立资金和无意外终局，跳过基地、淘汰和终局回放。

在独立 Viewer 中载入地编导出的 map.ir.json 和大厅，暂停后按帧检查。

- 第 7 帧应有八座 BASE_FLAG 基地，八人资金均为 10000。第 8 帧仅玩家 8 变为 8888。
- 第 59 帧基地仍完整。第 60 帧移除 2、4、6 号基地，玩家 8 的基地保留到第 73 帧。
- 第 74 帧移除 8 号基地，尚无人结算。第 75 帧触发 lastAlliance，奇数胜，偶数负。回退到 74 再前进一步，验证器比较两次完整世界状态。

反测可在临时 IR 副本中将 Player_8_Start 改为 Portal，验证器应报告缺少 BASE_FLAG_8。

## 在 TS 仓库根目录复跑

```powershell
$c = Get-Content "$env:LOCALAPPDATA/RA3SuperWB/dev-tools.json" -Raw -Encoding UTF8 | ConvertFrom-Json
$t = Join-Path (Split-Path $c.editor) tools/ra3
$d = "examples/map_suite/04_alliance"
$o = "target/map_suite/04_alliance"
& "$t/ra3ts.exe" check "$d/main.ts"
& "$t/ra3ts.exe" build "$d/main.ts" "$o/build"
& "$t/ra3ts.exe" build "$d/main.ts" "$o/build" --check-build
python "$d/verify.py" --vm "$t/ra3vm.exe" --input "$o/build/manifest.json"
python "$d/verify.py" --vm "$t/ra3vm.exe" --input "$o/map.ir.json"
```

最后一条需要先在超级地编中导入最新清单并重新导出 MapIR。验证器自动读取自身目录下的大厅文件，失败返回非零退出码。
