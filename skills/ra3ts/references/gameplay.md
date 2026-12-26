# 复用玩法模块

把所需 TS 文件放在项目源码的 gameplay 子目录。下面以 main.ts 与 gameplay 同级为例，导入必须位于文件开头。配方入口包含初始化或帧逻辑，直接使用模块时不要再导入对应配方。

```ts
import { claimReward } from "./gameplay/cooldown";
import { reinforce } from "./gameplay/reinforcement";
import { bindTopButton } from "./gameplay/top-button";

function clicked(event: MapEvent): void {
    print("slot 1");
}
bindTopButton(PlayerEnum.Player_1, 1, "ReplaceTexture", "Deploy", clicked);
const miner = reinforce("miner_01", ThingEnum.SovietMiner, TeamEnum.Player_1, "Entry");
if (miner === nil) {
    print("creation failed");
}
frame {
    claimReward(PlayerEnum.Player_1, 25, 30);
}
```

- [冷却奖励](../../../examples/gameplay/cooldown.ts)按玩家共享一个冷却槽。claimReward 返回是否实际发出加钱指令。金额须为正，间隔用正整数帧。首次可立即领取，到期帧可再次领取。两种奖励需要独立冷却时应再按奖励 ID 分组。
- [按队伍增援](../../../examples/gameplay/reinforcement.ts)接受 TeamEnum 或完整的 玩家/队伍 字符串，原样交给创建接口。拒绝空段、多段和已有单位名。创建结果可能为 nil。调用前仍要核实队伍、物体和路径点。
- [顶部按钮](../../../examples/gameplay/top-button.ts)按玩家和 1 至 6 的整数槽位过滤。相同组合在初始化时重新绑定会替换旧监听。unbindTopButton 只清理监听，隐藏按钮另用 TopButtonModule.set_button_visible。接管为共享状态，不要在某个按钮退出时关闭整个事件源。当前派发快照可能仍包含旧回调。多人输入同步见[接入清单](integration.md)。

## 离线模拟的边界

以下行为适用于内置新版 tools/mock.lua 的编译器。旧版或版本号相同的其他构建可能缺少接口。每次 run 使用新状态。测试专用的 mock 函数仅供临时驱动调用，不能放入部署脚本。

| 功能 | 模拟范围 | 仍需实机确认 |
|---|---|---|
| 区域 | guard 初始在 Goal 外。mockSetInside 按单位 ID 设置成员关系，NAMED_INSIDE_AREA 查询存活单位。未知区域和未实现条件会报错 | 碰撞边界、路径、死亡时序 |
| 顶部按钮 | 记录各玩家槽位、图片、文字、可见和启用状态。mockTopClick 对可操作槽位调用引擎回调，再由 EventSys 派发 | 实际显示、输入同步、组合键 |
| 选择对话框 | 记录当前窗口和最多七个选项。mockChoose 从 1 开始选取非空项，成功后关闭，重复选择无效 | 排版、语言、真实索引和关闭行为 |
| 经济与生成 | 玩家余额初始为零，按增量或设置操作更新。Entry 为预设路径点，记录生成单位和队伍路径 | 实际资源存在性、建造限制、阵营与地形 |
| 胜负 | 记录最后一个结算指令与累计次数，继续跑后续帧以检测重复结算 | 结算画面、多人胜负和游戏停止时机 |

裸跑 UI 示例不会自动点击，裸跑胜负示例会在第 900 帧超时。其他 ExecuteAction 可能仅打印参数，不能据此认定执行成功。行为测试从打包内容提取入口，在临时目录注入输入并断言结果，覆盖第 900 帧抵达优先、超时失败、重入不重复奖励和不支持条件的预期错误。

## Agent 双人经济验收

在源码仓库根目录运行。使用解压后的技能时，先切换到技能的 `references` 目录。仅对可信示例执行，指定宿主旁的 ra3ts.exe，确认同目录有配套 ra3vm.exe。以下命令在 0.2.6 实测，场景文件自带帧数。

```powershell
$config = Get-Content "$env:LOCALAPPDATA/RA3SuperWB/dev-tools.json" -Raw -Encoding UTF8 | ConvertFrom-Json
$ts = Join-Path (Split-Path $config.editor) 'tools/ra3/ra3ts.exe'
& $ts --version
& $ts agent validate examples/vm/rewards.ts --bundled-vm --scenario examples/vm/rewards.json --json
& $ts agent validate examples/vm/purchase.ts --bundled-vm --scenario examples/vm/purchase.json --json
& $ts agent validate examples/vm/purchase.ts --bundled-vm --scenario examples/vm/purchase-wrong.json --json
$LASTEXITCODE
```

1. [双人奖励](../../../examples/vm/rewards.ts)的[场景](../../../examples/vm/rewards.json)逐帧核对双方余额。第 1 帧零金额不占冷却，玩家 2 同帧第二次领取无效。第 2 帧仍为 100 和 50，第 3、4 帧分别到期，最终为 200 和 100。
2. [限时购买](../../../examples/vm/purchase.ts)的[场景](../../../examples/vm/purchase.json)覆盖余额不足、刚好够买、截止帧与超时。第 1 帧玩家 1 保留 99，玩家 2 扣至 0。第 2 帧玩家 1 补足后扣至 0。第 3 帧玩家 2 补足后仍保留 100。
3. [故意错误的预期](../../../examples/vm/purchase-wrong.json)假定超时仍能购买。要求退出 1，stderr JSON 的 simulation.events 中出现 VM_ASSERT，frame 为 3，message 为 /players/Player_2/money，expected 为 0，actual 为 100。工具缺失、编译失败或只有 unverified 都不能替代该反例。

前两次应各自退出 0，stdout JSON 中 simulation.status 和 simulation.assertions.status 均为 passed，requested 分别为 10 和 8。记录版本、命令、退出码、诊断和首个差异。无地图资源快照时保留 RES103 提示，实机资源和联网同步仍待核实。源码仓库可用 `python -B -X utf8 tools/test_skill_gameplay.py --compiler $ts` 从技能包内容自动复验三次结果及内置模拟案例。
