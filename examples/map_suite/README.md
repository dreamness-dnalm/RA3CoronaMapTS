# RA3 跨工具测试地图

交付目录为 `E:\ai_workspace\ra3_nw_workspace\RA3VM测试地图`。在超级地编打开同名子目录中的 `.ra3msln`。用独立 Viewer 时选用对应的 `lobby.json`。截图见交付目录的 `截图` 文件夹。

本机复测请在本文件旁运行 `python recheck.py`。需要已安装的超级地编工具包和本地 Debug 版地编 CLI，可用 `--cli` 指定其他构建。脚本按顺序重新编译交付目录中的 source，再从工程与 .map 分别导出到临时目录并验证。仅用于可信地图，会运行随图的验证脚本。它检查各入口的预期行为，不比较产物是否逐字相同，也不启动图形窗口。

按编号运行。每张图用自己的 `lobby.json`，每轮从第 0 帧重新加载。暂停后按单帧观察边界。下表列出预期，实际结果以本轮验证输出为准。

| 工程 | 操作 | 观察点 |
| --- | --- | --- |
| 01_clock | 连续播放 30 帧，再重置 | 玩家一从 500 开始，每 15 帧增加 100。重置后回到 500 |
| 02_buttons | 分别点击两侧首个按钮。玩家二先确认，玩家一最后确认 | 每次领取 250，各自冷却 15 帧。仅玩家一确认触发胜利，终局后不能继续推进 |
| 03_units | 选中 Scout 和 Target，观察第 1、15、30、45、60 帧 | Scout 到达 (1100, 500)。Target 生命依次降到 60、20，最后死亡 |
| 04_alliance | 检查八个基地，切到玩家八，再从第 74 帧单步 | 第 8 帧玩家八资金 8888。第 74 帧尚未结算，第 75 帧奇数方获胜。回退重演应一致 |

## 分层定位

1. 用超级地编配套的 ra3ts 对各目录的 main.ts 运行 check 和 build，输出到仓库的 `target/map_suite/<ID>/build`。保留原清单顺序、禁用项和运行周期。
2. 各目录运行 `python verify.py --vm <ra3vm.exe> --input <manifest.json>`。记录脚本逻辑、回调与状态断言。单独的清单不带地图出生点，04 的自动胜负必须用完整地图验收。
3. 在超级地编工作树运行 `dotnet run --project tests/MapSuite -- 01_clock 02_buttons 03_units 04_alliance`。将第 2 步的输入替换为对应的 `target/map_suite/<ID>/map.ir.json`。若只有地图入口失败，先复核导出的 Lua 顺序、出生点类型和大厅配置。
4. 在 RA3VM 根目录运行 `python viewer/map_suite_accept.py --ts <ra3ts仓库>`，核对画面与同帧 VM 状态。检查按钮能否实际点击、文字是否可读、两侧玩家是否隔离，以及回退后画面能否恢复。

04 开局若缺少基地，检查导出文件中是否同时包含八个 Normal 出生点，以及 `playableFactions` 中盟军和苏联的 `startingBuilding`。两者分别应为 `AlliedConstructionYard` 和 `SovietConstructionYard`。应从原版资源重新导出，手动补入的临时数据只能用于定位问题。

这里验证本机模拟。实际游戏渲染、联网同步和不同 MOD 的资源需要单独验收。
